# The psABI requires sp to be 16-byte aligned at process entry.
	.text
	.global _start
_start:
	andi a0, sp, 15
	addi a0, a0, 42
	li a7, 93
	ecall
