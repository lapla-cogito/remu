//! The official RISC-V ISA tests (`tests/riscv-tests`, a git submodule), built against the
//! Linux user-mode environment in `tests/env/riscv_test.h`.

/// User-level test suites that together cover rv64gc.
const SUITES: [&str; 6] = ["rv64ui", "rv64um", "rv64ua", "rv64uf", "rv64ud", "rv64uc"];

/// Same flags as the upstream Makefile, except that
/// - the tests use `gp` as a scratch register, so the linker must not relax against it, and
/// - several tests modify or execute their own data, so everything is linked into one
///   writable and executable segment, as the upstream linker script does.
const CFLAGS: [&str; 9] = [
    "-march=rv64g",
    "-mabi=lp64d",
    "-mcmodel=medany",
    "-fvisibility=hidden",
    "-mno-relax",
    "-Wl,--omagic",
    "-Wl,--no-warn-rwx-segments",
    "-Ienv",
    "-Iriscv-tests/isa/macros/scalar",
];

pub fn all() -> Result<Vec<crate::program::Program>, String> {
    let mut programs = Vec::new();
    for suite in SUITES {
        let dir = crate::program::tests_dir()
            .join("riscv-tests/isa")
            .join(suite);
        let entries = std::fs::read_dir(&dir).map_err(|e| {
            std::format!(
                "cannot read {}: {e}\n\
                 The riscv-tests submodule is probably not checked out. Run:\n\
                 \n    git submodule update --init\n",
                dir.display()
            )
        })?;
        let mut tests: Vec<String> = entries
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "S"))
            .filter_map(|path| Some(path.file_stem()?.to_str()?.to_string()))
            .collect();
        tests.sort();
        for test in tests {
            let mut program = crate::program::Program::new(
                std::format!("riscv_tests::{suite}::{test}"),
                crate::program::Source::File(std::format!("riscv-tests/isa/{suite}/{test}.S")),
                &CFLAGS,
                crate::program::Expect::Exit {
                    code: 0,
                    stdout: b"PASS\n".to_vec(),
                },
            );
            program.explain = Some(explain);
            programs.push(program);
        }
    }
    Ok(programs)
}

/// A failing ISA test exits with the number of the test case that failed. Status 1 is not
/// used by the tests (cases are numbered from 2) but is what remu itself exits with on error.
fn explain(_stdout: &[u8], outcome: &crate::exec::Outcome) -> Option<String> {
    match outcome.status {
        crate::exec::Status::Exited(case) if case >= 2 => Some(std::format!(
            "hint: the program reports that its test case #{case} failed"
        )),
        _ => None,
    }
}
