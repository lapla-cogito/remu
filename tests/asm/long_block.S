# A long run of instructions without any branch: more than fits in one translation block.
	.text
	.global _start
_start:
	li a0, 0
	.rept 70
	addi a0, a0, 1
	.endr
	j 1f
1:
	li a7, 93
	ecall
