# Prints argv[2] followed by a newline and exits with argc.
	.text
	.global _start
_start:
	ld s0, 0(sp)			# argc
	li a0, 1
	li t0, 3
	blt s0, t0, 3f			# fewer arguments than expected
	ld s1, 24(sp)			# argv[2]
	li a2, 0
1:
	add t0, s1, a2
	lbu t1, 0(t0)
	beqz t1, 2f
	addi a2, a2, 1
	j 1b
2:
	li a0, 1
	mv a1, s1
	li a7, 64
	ecall
	li a0, 1
	la a1, newline
	li a2, 1
	li a7, 64
	ecall
	mv a0, s0
3:
	li a7, 93
	ecall
newline:
	.ascii "\n"
