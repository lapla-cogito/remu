# Standard error is a different stream from standard output.
	.text
	.global _start
_start:
	li a0, 2
	la a1, err
	li a2, 4
	li a7, 64
	ecall
	li a0, 1
	la a1, out
	li a2, 4
	li a7, 64
	ecall
	li a0, 42
	li a7, 93
	ecall
err:
	.ascii "ERR\n"
out:
	.ascii "OUT\n"
