# An invalid instruction must end the program with an error, not successfully.
	.text
	.global _start
_start:
	li a0, 0
	.word 0xffffffff
	li a7, 93
	ecall
