# An AMO whose old value is discarded (rd = x0) must still update memory.
	.text
	.global _start
_start:
	la t0, words
	li t1, 32
	amoadd.w zero, t1, (t0)		# 32
	li t1, 8
	amoadd.d zero, t1, (t0)		# 40
	li t1, 2
	amoor.w zero, t1, (t0)		# 42
	addi t2, t0, 8
	li t1, 7
	amoswap.w zero, t1, (t2)	# 7
	lw a0, 0(t0)
	lw t1, 0(t2)
	addi t1, t1, -7
	add a0, a0, t1			# 42
	li a7, 93
	ecall
	.data
	.balign 8
words:
	.quad 0
	.quad 0
