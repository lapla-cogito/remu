//! Running child processes with a time limit.

/// Longest time any single compiler, QEMU or remu invocation may take.
const TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);

/// Output beyond this many bytes per stream is read and thrown away.
const OUTPUT_LIMIT: u64 = 1 << 20;

/// How a child process ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Exited(i32),
    Signaled(i32),
    TimedOut,
}

impl Status {
    /// True for anything but a normal exit with status 0.
    pub fn is_failure(&self) -> bool {
        *self != Status::Exited(0)
    }
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Status::Exited(code) => write!(f, "exit status {code}"),
            Status::Signaled(signal) => {
                let name = match *signal {
                    libc_signal::SIGILL => " (SIGILL)",
                    libc_signal::SIGABRT => " (SIGABRT)",
                    libc_signal::SIGBUS => " (SIGBUS)",
                    libc_signal::SIGFPE => " (SIGFPE)",
                    libc_signal::SIGKILL => " (SIGKILL)",
                    libc_signal::SIGSEGV => " (SIGSEGV)",
                    _ => "",
                };
                write!(f, "killed by signal {signal}{name}")
            }
            Status::TimedOut => write!(f, "no exit within {}s", TIMEOUT.as_secs()),
        }
    }
}

/// Signal numbers on Linux, for diagnostics only.
mod libc_signal {
    pub const SIGILL: i32 = 4;
    pub const SIGABRT: i32 = 6;
    pub const SIGBUS: i32 = 7;
    pub const SIGFPE: i32 = 8;
    pub const SIGKILL: i32 = 9;
    pub const SIGSEGV: i32 = 11;
}

/// Everything observable about a finished child process.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub status: Status,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// Runs `command` to completion, killing it after [`TIMEOUT`].
///
/// Fails only if the process cannot be started; every way the process itself can end is
/// reported through [`Outcome::status`].
pub fn run(command: &mut std::process::Command) -> Result<Outcome, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let mut child = command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| std::format!("cannot run `{program}`: {e}"))?;
    let stdout = drain(child.stdout.take().expect("stdout is piped"));
    let stderr = drain(child.stderr.take().expect("stderr is piped"));
    let deadline = std::time::Instant::now() + TIMEOUT;
    let status = loop {
        let exited = child
            .try_wait()
            .map_err(|e| std::format!("cannot wait for `{program}`: {e}"))?;
        if let Some(status) = exited {
            break match std::os::unix::process::ExitStatusExt::signal(&status) {
                Some(signal) => Status::Signaled(signal),
                None => Status::Exited(status.code().unwrap_or(-1)),
            };
        }
        if std::time::Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            break Status::TimedOut;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    };
    Ok(Outcome {
        status,
        stdout: stdout.join().unwrap_or_default(),
        stderr: stderr.join().unwrap_or_default(),
    })
}

/// Reads a pipe to its end on a separate thread so that the child never blocks on a full pipe.
fn drain<R>(mut pipe: R) -> std::thread::JoinHandle<Vec<u8>>
where
    R: std::io::Read + std::marker::Send + 'static,
{
    std::thread::spawn(move || {
        let mut kept = Vec::new();
        let mut head = std::io::Read::take(&mut pipe, OUTPUT_LIMIT);
        let _ = std::io::Read::read_to_end(&mut head, &mut kept);
        let _ = std::io::copy(&mut pipe, &mut std::io::sink());
        kept
    })
}
