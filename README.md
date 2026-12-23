# remu

RISC-V rv64gc emulator in Rust with a QEMU-style Tiny Code Generator (TCG).

## Features

- rv64gc (I+M+A+F+D+C)
- Static ELF loading (`PT_LOAD`, `__global_pointer$`, minimal stack/auxv)
- Execution modes:
  - `interp`: straightforward interpreter
  - `tcg-interp`: translate blocks to TCG IR and interpret
  - `jit`: translate to TCG then compile to native code
- Basic syscalls for simple programs and limited glibc-static C (write, brk, fstat, writev, mmap, etc.)
- TB caching, optional tracing (`--trace`)

## Usage

```sh
remu [OPTIONS] <ELF>
```

- `--mode <interp|tcg-interp|jit>`: select execution mode (default: `interp`)
- `--trace`: emit in_asm / op / out_asm style logs

The `<ELF>` must be a static rv64gc Linux binary.

Example:

```sh
remu --mode jit /path/to/bin
```

## Testing

```sh
git submodule update --init
cargo test
```

You need the RISC-V GNU toolchain and QEMU user emulation (`riscv64-linux-gnu-gcc`, `qemu-riscv64`).

The suite in `tests/suite/` compiles guest programs on the fly, runs each one under all three modes and compares exit status and stdout with the expected result:

- `programs::*`: hand-written programs under `tests/asm/` and `tests/c/`
- `riscv_tests::*`: the official [riscv-tests](https://github.com/riscv-software-src/riscv-tests) ISA tests (`rv64ui`, `rv64um`, `rv64ua`, `rv64uf`, `rv64ud`, `rv64uc`), built against the Linux user-mode environment in `tests/env/`
- `fuzz::*`: random instruction sequences whose final register and memory state must match QEMU's

Every program gives one test per mode, such as `riscv_tests::rv64ui::add::jit`, plus a `::qemu` test that checks the program itself against `qemu-riscv64`. To run a subset, pass a substring of the test name:

```sh
cargo test --test suite -- rv64ui::add
```

Known failures are listed in `tests/xfail.txt`. They are still run and must fail, so fixing a bug makes the suite ask for the entry to be removed. After changing the emulator, regenerate the list and review the diff (removed lines are fixes, added lines are regressions):

```sh
REMU_BLESS=1 cargo test --test suite
```
