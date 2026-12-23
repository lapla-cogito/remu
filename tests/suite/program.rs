//! A guest program, how to build it, and how to judge a run of it.

/// Cross compiler driver used for both C and assembly sources.
const CC: &str = "riscv64-linux-gnu-gcc";

/// Reference emulator.
const QEMU: &str = "qemu-riscv64";

/// Flags every guest program is built with. Programs are freestanding static executables that
/// talk to the "kernel" directly.
const BASE_FLAGS: [&str; 3] = ["-static", "-nostdlib", "-nostartfiles"];

/// The `tests/` directory of the repository.
pub fn tests_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests")
}

/// Where the guest program comes from.
pub enum Source {
    /// A `.S` or `.c` file, relative to `tests/`.
    File(String),
    /// Assembly text produced by the suite itself.
    Assembly(String),
}

/// What a correct run of the program looks like.
pub enum Expect {
    /// Exits with `code` after writing exactly `stdout`.
    Exit { code: i32, stdout: Vec<u8> },
    /// Must not end successfully: any non-zero exit status or fatal signal is accepted, as
    /// long as exactly `stdout` was written before.
    Fault { stdout: Vec<u8> },
    /// Behaves exactly like under QEMU, which must exit with status 0 and print something.
    SameAsQemu,
}

/// Why a check did not pass.
pub enum Failure {
    /// The check could not be carried out (missing tool, build error, unusable reference).
    /// Never acceptable, not even for known failures.
    Setup(String),
    /// remu ran and behaved differently from what is expected.
    Mismatch(String),
}

/// Turns a mismatching run into a hint for the reader, given the expected stdout.
pub type Explain = fn(&[u8], &crate::exec::Outcome) -> Option<String>;

/// Validates a freshly built executable.
pub type CheckElf = fn(&std::path::Path) -> Result<(), String>;

pub struct Program {
    /// Unique `::`-separated name; also determines where build products go.
    pub name: String,
    pub source: Source,
    /// Compiler flags in addition to [`BASE_FLAGS`]. Relative paths refer to `tests/`.
    pub cflags: Vec<String>,
    /// Guest command line arguments (`argv[1..]`).
    pub args: Vec<String>,
    pub expect: Expect,
    /// Whether qemu-user can run the program. If so, QEMU is checked against `expect` too.
    pub qemu: bool,
    /// Extra validation of the built executable.
    pub check_elf: Option<CheckElf>,
    pub explain: Option<Explain>,
    elf: std::sync::OnceLock<Result<std::path::PathBuf, String>>,
    reference: std::sync::OnceLock<Result<crate::exec::Outcome, String>>,
}

impl Program {
    pub fn new(name: String, source: Source, cflags: &[&str], expect: Expect) -> Self {
        Program {
            name,
            source,
            cflags: cflags.iter().map(|flag| flag.to_string()).collect(),
            args: Vec::new(),
            expect,
            qemu: true,
            check_elf: None,
            explain: None,
            elf: std::sync::OnceLock::new(),
            reference: std::sync::OnceLock::new(),
        }
    }

    /// The built executable. The build happens once, on first use.
    fn elf(&self) -> Result<&std::path::Path, String> {
        match self.elf.get_or_init(|| self.build()) {
            Ok(path) => Ok(path),
            Err(message) => Err(message.clone()),
        }
    }

    fn build(&self) -> Result<std::path::PathBuf, String> {
        let elf = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("suite")
            .join(self.name.replace("::", "/"));
        let dir = elf.parent().expect("program names have several components");
        std::fs::create_dir_all(dir)
            .map_err(|e| std::format!("cannot create {}: {e}", dir.display()))?;
        let source = match &self.source {
            Source::File(path) => tests_dir().join(path),
            Source::Assembly(text) => {
                let path = elf.with_extension("S");
                std::fs::write(&path, text)
                    .map_err(|e| std::format!("cannot write {}: {e}", path.display()))?;
                path
            }
        };
        let mut compiler = std::process::Command::new(CC);
        compiler
            .current_dir(tests_dir())
            .args(BASE_FLAGS)
            .args(&self.cflags)
            .arg("-o")
            .arg(&elf)
            .arg(&source);
        let outcome = crate::exec::run(&mut compiler)?;
        if outcome.status.is_failure() {
            return Err(std::format!(
                "{CC} failed for {} ({}):\n{}",
                source.display(),
                outcome.status,
                String::from_utf8_lossy(&outcome.stderr)
            ));
        }
        if let Some(check) = self.check_elf {
            check(&elf)?;
        }
        Ok(elf)
    }

    /// The run under QEMU. Happens once, on first use.
    fn reference(&self) -> Result<&crate::exec::Outcome, String> {
        let reference = self.reference.get_or_init(|| {
            let elf = self.elf()?;
            crate::exec::run(std::process::Command::new(QEMU).arg(elf).args(&self.args))
        });
        match reference {
            Ok(outcome) => Ok(outcome),
            Err(message) => Err(message.clone()),
        }
    }

    /// Checks that QEMU agrees with `expect`, i.e. that the program is a valid test.
    pub fn check_qemu(&self) -> Result<(), String> {
        let outcome = self.reference()?;
        self.judge(outcome, QEMU)
    }

    /// Checks one of remu's execution modes.
    pub fn check_mode(&self, mode: &str) -> Result<(), Failure> {
        let elf = self.elf().map_err(Failure::Setup)?;
        if let Expect::SameAsQemu = self.expect {
            let reference = self.reference().map_err(Failure::Setup)?;
            self.judge(reference, QEMU).map_err(|message| {
                Failure::Setup(std::format!("the reference run is unusable\n{message}"))
            })?;
        }
        let outcome = crate::exec::run(
            std::process::Command::new(env!("CARGO_BIN_EXE_remu"))
                .args(["--mode", mode])
                .arg(elf)
                .args(&self.args),
        )
        .map_err(Failure::Setup)?;
        self.judge(&outcome, "remu").map_err(Failure::Mismatch)
    }

    /// Compares `outcome` with what is expected; `who` names the emulator in the message.
    fn judge(&self, outcome: &crate::exec::Outcome, who: &str) -> Result<(), String> {
        let mut problems: Vec<String> = Vec::new();
        let stdout: &[u8] = match &self.expect {
            Expect::Exit { code, stdout } => {
                let want = crate::exec::Status::Exited(*code);
                if outcome.status != want {
                    problems.push(std::format!(
                        "status: expected {want}, got {}",
                        outcome.status
                    ));
                }
                stdout
            }
            Expect::Fault { stdout } => {
                let faulted =
                    outcome.status.is_failure() && outcome.status != crate::exec::Status::TimedOut;
                if !faulted {
                    problems.push(std::format!(
                        "status: expected a failure, got {}",
                        outcome.status
                    ));
                }
                stdout
            }
            Expect::SameAsQemu if who == QEMU => {
                if outcome.status.is_failure() {
                    problems.push(std::format!(
                        "status: expected exit status 0, got {}",
                        outcome.status
                    ));
                }
                if outcome.stdout.is_empty() {
                    problems.push("stdout: expected some output, got none".to_string());
                }
                &outcome.stdout
            }
            Expect::SameAsQemu => {
                let reference = self.reference()?;
                if outcome.status != reference.status {
                    problems.push(std::format!(
                        "status: expected {}, got {}",
                        reference.status,
                        outcome.status
                    ));
                }
                &reference.stdout
            }
        };
        if outcome.stdout != stdout {
            problems.push(std::format!(
                "stdout: expected {}, got {}",
                quote(stdout),
                quote(&outcome.stdout)
            ));
        }
        if problems.is_empty() {
            return Ok(());
        }
        if let Some(explain) = self.explain
            && let Some(hint) = explain(stdout, outcome)
        {
            problems.push(hint);
        }
        if !outcome.stderr.is_empty() {
            problems.push(std::format!("stderr: {}", quote(&outcome.stderr)));
        }
        if let Some(Ok(elf)) = self.elf.get() {
            problems.push(std::format!("program: {}", elf.display()));
        }
        Err(std::format!("{who} misbehaves\n{}", problems.join("\n")))
    }
}

/// Renders process output for a failure message: escaped, quoted and of bounded length.
/// Binary output, such as a register dump, is only summarised.
fn quote(bytes: &[u8]) -> String {
    const LIMIT: usize = 240;
    let is_text = |byte: &u8| byte.is_ascii_graphic() || byte.is_ascii_whitespace();
    if !bytes.iter().all(is_text) {
        return std::format!("<{} bytes of binary data>", bytes.len());
    }
    let shown = &bytes[..bytes.len().min(LIMIT)];
    let mut text = std::format!("\"{}\"", shown.escape_ascii());
    if bytes.len() > LIMIT {
        text.push_str(&std::format!("... ({} bytes in total)", bytes.len()));
    }
    text
}
