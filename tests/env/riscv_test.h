// Linux user-mode environment for riscv-tests (https://github.com/riscv-software-src/riscv-tests).
//
// The upstream environments (env/p, env/v, ...) target bare-metal machine mode and report
// results through HTIF. remu emulates the Linux syscall ABI instead, so this header maps the
// same macros onto plain syscalls:
//
//   pass: write(1, "PASS\n", 5); exit(0)
//   fail: exit(TESTNUM)             (TESTNUM is the number of the failing test case)
//
// The harness requires both the "PASS" line and exit status 0, so an emulator that stops
// early with status 0 is not mistaken for a passing test.

#ifndef REMU_RISCV_TEST_H
#define REMU_RISCV_TEST_H

#define RVTEST_RV64U
#define RVTEST_RV64UF

#define TESTNUM gp

#define RVTEST_CODE_BEGIN                                               \
        .text;                                                          \
        .globl _start;                                                  \
_start:

#define RVTEST_CODE_END                                                 \
        unimp

#define RVTEST_PASS                                                     \
        li a0, 1;                                                       \
        la a1, remu_pass_msg;                                           \
        li a2, 5;                                                       \
        li a7, 64;                                                      \
        ecall;                                                          \
        li a0, 0;                                                       \
        li a7, 93;                                                      \
        ecall

#define RVTEST_FAIL                                                     \
        mv a0, TESTNUM;                                                 \
        li a7, 93;                                                      \
        ecall

#define EXTRA_DATA

#define RVTEST_DATA_BEGIN                                               \
        EXTRA_DATA                                                      \
        .pushsection .rodata;                                           \
remu_pass_msg:                                                          \
        .ascii "PASS\n";                                                \
        .popsection;                                                    \
        .align 4; .global begin_signature; begin_signature:

#define RVTEST_DATA_END                                                 \
        .align 4; .global end_signature; end_signature:

#endif
