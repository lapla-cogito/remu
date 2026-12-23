# Executes 16.5 million instructions in 11 million basic blocks before exiting.
	.text
	.global _start
_start:
	li a0, 0
	li a1, 5500000
1:
	addi a0, a0, 1
	j 2f
2:
	bne a0, a1, 1b
	li a0, 42
	li a7, 93
	ecall
