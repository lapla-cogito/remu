# One write of a large buffer with a newline near its start writes all of it.
	.text
	.global _start
_start:
	li a0, 1
	la a1, buffer
	li a2, 4096
	li a7, 64
	ecall
	li t0, 4096
	li t1, 42
	beq a0, t0, 1f
	li t1, 1			# short write
1:
	mv a0, t1
	li a7, 93
	ecall
	.data
buffer:
	.ascii "A\n"
	.fill 4094, 1, 'B'
