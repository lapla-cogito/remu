# A loop whose body is a single block that branches back to its own first instruction.
	.text
	.global _start
_start:
	li a0, 0
	li a1, 10
1:
	addi a0, a0, 1
	bne a0, a1, 1b
	addi a0, a0, 32
	li a7, 93
	ecall
