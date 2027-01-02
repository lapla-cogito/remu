# A trap taken by ecall records the address of the ecall, so that the handler can return to
# the instruction behind it. Runs in machine mode only.
	.text
	.global _start
_start:
	la t0, handler
	csrw mtvec, t0
	li s0, 0			# number of traps taken
	li a0, 2
	ecall				# not the first instruction of its block
	addi a0, a0, 20			# the handler returns here
	csrw mtvec, zero		# from here on ecall is a system call again
	li a7, 93
	ecall
handler:
	addi s0, s0, 1
	li t1, 1
	bne s0, t1, fail		# must be entered exactly once
	addi a0, a0, 20
	csrr t0, mepc
	addi t0, t0, 4
	csrw mepc, t0
	mret
fail:
	csrw mtvec, zero
	li a0, 1
	li a7, 93
	ecall
