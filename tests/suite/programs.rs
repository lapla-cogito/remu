//! Hand-written guest programs under `tests/asm` and `tests/c`.

const ASM_FLAGS: [&str; 2] = ["-march=rv64gc", "-mabi=lp64d"];

const C_FLAGS: [&str; 5] = [
    "-march=rv64gc",
    "-mabi=lp64d",
    "-O1",
    "-fomit-frame-pointer",
    "-Ic",
];

const PIE_FLAGS: [&str; 2] = ["-fpie", "-pie"];

/// Optimised, self-contained C the way a compiler normally emits it. Without a C runtime
/// nothing initialises `gp`, so the linker must not relax against it.
const C_O2_FLAGS: [&str; 10] = [
    "-march=rv64gc",
    "-mabi=lp64d",
    "-O2",
    "-ffreestanding",
    "-fno-builtin",
    "-fno-stack-protector",
    "-fno-tree-loop-distribute-patterns",
    "-fno-math-errno",
    "-mno-relax",
    "-Ic",
];

fn exits(code: i32, stdout: &[u8]) -> crate::program::Expect {
    crate::program::Expect::Exit {
        code,
        stdout: stdout.to_vec(),
    }
}

fn asm(name: &str, expect: crate::program::Expect) -> crate::program::Program {
    crate::program::Program::new(
        std::format!("programs::asm::{name}"),
        crate::program::Source::File(std::format!("asm/{name}.S")),
        &ASM_FLAGS,
        expect,
    )
}

/// An assembly program that needs machine mode, which qemu-user does not provide.
fn asm_machine_mode(name: &str, expect: crate::program::Expect) -> crate::program::Program {
    let mut program = asm(name, expect);
    program.qemu = false;
    program
}

fn c(
    name: &str,
    file: &str,
    flags: &[&[&str]],
    expect: crate::program::Expect,
) -> crate::program::Program {
    crate::program::Program::new(
        std::format!("programs::c::{name}"),
        crate::program::Source::File(std::format!("c/{file}.c")),
        &flags.concat(),
        expect,
    )
}

pub fn all() -> Vec<crate::program::Program> {
    let mut programs = std::vec![
        asm("hello", exits(42, b"Hello RV64\n")),
        asm("hello_c", exits(42, b"Hello RV64\n")),
        asm("mem", exits(42, b"MEMTEST\n")),
        asm("arith", exits(42, b"OK\n")),
        asm("fp", exits(42, b"")),
        asm("atomic", exits(42, b"")),
        asm_machine_mode("mret", exits(42, b"")),
        asm_machine_mode("trap_ecall", exits(42, b"")),
        asm_machine_mode("trap_return", exits(42, b"")),
        // Translation block shapes.
        asm("loop_self", exits(42, b"")),
        asm("long_block", exits(70, b"")),
        asm("long_run", exits(42, b"")),
        asm(
            "illegal",
            crate::program::Expect::Fault { stdout: Vec::new() },
        ),
        // Instruction corner cases the ISA tests do not reach.
        asm("amo_rd_zero", exits(42, b"")),
        asm_machine_mode("csr", exits(42, b"")),
        // Process start-up state and system calls.
        asm("stack_align", exits(42, b"")),
        asm("auxv", exits(42, b"")),
        asm("stderr", exits(42, b"OUT\n")),
        asm(
            "write_large",
            exits(42, &[b"A\n".as_slice(), &[b'B'; 4094]].concat())
        ),
        asm("mmap", exits(42, b"")),
        c("hello", "hello", &[&C_FLAGS], exits(42, b"Hello RV64\n")),
        c("arith", "arith", &[&C_FLAGS], exits(42, b"OK\n")),
        c("fp", "fp", &[&C_FLAGS], exits(42, b"")),
        c(
            "syscall",
            "syscall",
            &[&C_FLAGS],
            exits(
                42,
                b"FSTAT\nWVOK\nWV\nIOCTL\nUN\nBRKUSE\nRLINK\nGRND\nPRL\nMORE\nSYSOK\n",
            ),
        ),
        c(
            "hello_pie",
            "hello",
            &[&C_FLAGS, &PIE_FLAGS],
            exits(42, b"Hello RV64\n"),
        ),
        c(
            "compute",
            "compute",
            &[&C_O2_FLAGS],
            crate::program::Expect::SameAsQemu,
        ),
    ];

    let mut argv = asm("argv", exits(3, b"two\n"));
    argv.args = std::vec!["one".to_string(), "two".to_string()];
    programs.push(argv);

    let mut pie_tls = c(
        "pie_tls",
        "pie_tls",
        &[&C_FLAGS, &PIE_FLAGS, &["-Wl,--no-dynamic-linker"]],
        exits(42, b"PIETLSOK\n"),
    );
    pie_tls.check_elf = Some(has_tls_and_relocations);
    programs.push(pie_tls);

    programs
}

/// `pie_tls` is only a meaningful test of the loader if the executable really carries a TLS
/// segment and a relocation section.
fn has_tls_and_relocations(elf: &std::path::Path) -> Result<(), String> {
    let readelf = |flag: &str| -> Result<String, String> {
        let outcome = crate::exec::run(std::process::Command::new("readelf").arg(flag).arg(elf))?;
        Ok(String::from_utf8_lossy(&outcome.stdout).into_owned())
    };
    let segments = readelf("-l")?;
    if !segments.contains("TLS") {
        return Err(std::format!(
            "expected a PT_TLS segment in {}:\n{segments}",
            elf.display()
        ));
    }
    let relocations = readelf("-r")?;
    if !relocations.to_lowercase().contains("relocation") {
        return Err(std::format!(
            "expected a relocation section in {}",
            elf.display()
        ));
    }
    Ok(())
}
