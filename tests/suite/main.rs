//! End-to-end tests: guest programs are cross-compiled and run under every execution mode of
//! remu, and each run is compared with what the program is known to do.
//!
//! Three families of programs are covered:
//!
//! - `programs::*`: the hand-written programs in `tests/asm` and `tests/c`,
//! - `riscv_tests::*`: the official RISC-V ISA tests from the `tests/riscv-tests` submodule,
//! - `fuzz::*`: random instruction sequences whose final state must match QEMU's.
//!
//! Every program yields one test per execution mode (`<program>::interp`, `::tcg-interp`,
//! `::jit`) and, where qemu-user can run it, a `<program>::qemu` test that validates the
//! program itself against the reference emulator.
//!
//! Tests listed in `tests/xfail.txt` are known failures. They are run like all others but
//! must fail; see that file for how it is maintained.
//!
//! Requires `riscv64-linux-gnu-gcc` and `qemu-riscv64`.

mod exec;
mod fuzz;
mod program;
mod programs;
mod riscv_tests;
mod xfail;

/// The execution modes of remu, as accepted by `--mode`.
const MODES: [&str; 3] = ["interp", "tcg-interp", "jit"];

/// Whether each mode test that ran to completion matched expectations, by test name.
type Results = std::sync::Arc<std::sync::Mutex<std::collections::BTreeMap<String, bool>>>;

fn main() -> std::process::ExitCode {
    let arguments = libtest_mimic::Arguments::from_args();
    // In bless mode nothing counts as a failure; the known-failure list is rewritten to
    // describe the current behaviour instead.
    let bless = std::env::var_os("REMU_BLESS").is_some();
    let known = match crate::xfail::load() {
        Ok(known) => known,
        Err(message) => {
            eprintln!("{message}");
            return std::process::ExitCode::FAILURE;
        }
    };

    let mut trials: Vec<libtest_mimic::Trial> = Vec::new();
    let mut programs = crate::programs::all();
    match crate::riscv_tests::all() {
        Ok(found) => programs.extend(found),
        Err(message) => trials.push(libtest_mimic::Trial::test(
            "riscv_tests::available",
            move || Err(message.into()),
        )),
    }
    programs.extend(crate::fuzz::all());

    let results = Results::default();
    let mut names = std::collections::BTreeSet::new();
    for program in programs {
        let program = std::sync::Arc::new(program);
        if program.qemu {
            let program = program.clone();
            trials.push(libtest_mimic::Trial::test(
                std::format!("{}::qemu", program.name),
                move || program.check_qemu().map_err(libtest_mimic::Failed::from),
            ));
        }
        for mode in MODES {
            let name = std::format!("{}::{mode}", program.name);
            let expected_to_fail = known.contains(&name);
            let (program, results, key) = (program.clone(), results.clone(), name.clone());
            let trial = libtest_mimic::Trial::test(name.clone(), move || {
                let result = program.check_mode(mode);
                if let Ok(()) | Err(crate::program::Failure::Mismatch(_)) = result {
                    let mut results = results.lock().expect("no test panics while recording");
                    results.insert(key, result.is_ok());
                }
                verdict(result, expected_to_fail, bless)
            });
            trials.push(if expected_to_fail {
                trial.with_kind("xfail")
            } else {
                trial
            });
            names.insert(name);
        }
    }

    let stale: Vec<String> = known.difference(&names).cloned().collect();
    trials.push(libtest_mimic::Trial::test(
        "xfail::entries_name_existing_tests",
        move || {
            if stale.is_empty() || bless {
                return Ok(());
            }
            Err(std::format!(
                "{} lists tests that do not exist:\n{}",
                crate::xfail::path().display(),
                stale.join("\n")
            )
            .into())
        },
    ));

    let conclusion = libtest_mimic::run(&arguments, trials);
    if bless && !arguments.list {
        let results = results.lock().expect("all tests have finished");
        // Tests that did not run (filtered out, or impossible to set up) keep their entry.
        let mut updated: std::collections::BTreeSet<String> = known
            .intersection(&names)
            .filter(|name| !results.contains_key(*name))
            .cloned()
            .collect();
        updated.extend(
            results
                .iter()
                .filter(|(_, passed)| !**passed)
                .map(|(name, _)| name.clone()),
        );
        if let Err(message) = crate::xfail::save(&updated) {
            eprintln!("{message}");
            return std::process::ExitCode::FAILURE;
        }
        eprintln!(
            "{}: {} known failures (was {}): {} added, {} removed",
            crate::xfail::path().display(),
            updated.len(),
            known.len(),
            updated.difference(&known).count(),
            known.difference(&updated).count(),
        );
    }
    conclusion.exit_code()
}

/// Decides whether a mode test passes, taking the known-failure list into account.
fn verdict(
    result: Result<(), crate::program::Failure>,
    expected_to_fail: bool,
    bless: bool,
) -> Result<(), libtest_mimic::Failed> {
    match result {
        Err(crate::program::Failure::Setup(message)) => Err(message.into()),
        _ if bless => Ok(()),
        Ok(()) if expected_to_fail => Err(std::format!(
            "this test passes now, but {} still lists it as a known failure.\n\
             Remove the entry, or regenerate the list with REMU_BLESS=1.",
            crate::xfail::path().display()
        )
        .into()),
        Ok(()) => Ok(()),
        Err(crate::program::Failure::Mismatch(_)) if expected_to_fail => Ok(()),
        Err(crate::program::Failure::Mismatch(message)) => Err(message.into()),
    }
}
