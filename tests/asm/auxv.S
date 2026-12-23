# AT_PHDR and AT_PHNUM in the auxiliary vector must describe the program headers as they are
# mapped in memory: walking them has to find a PT_LOAD entry.
	.text
	.global _start
_start:
	addi t0, sp, 8
1:
	ld t1, 0(t0)			# skip argv
	addi t0, t0, 8
	bnez t1, 1b
2:
	ld t1, 0(t0)			# skip envp
	addi t0, t0, 8
	bnez t1, 2b
	li s0, 0			# AT_PHDR
	li s1, 0			# AT_PHNUM
3:
	ld t1, 0(t0)
	ld t2, 8(t0)
	addi t0, t0, 16
	beqz t1, 5f			# AT_NULL
	li t3, 3
	bne t1, t3, 4f
	mv s0, t2
4:
	li t3, 5
	bne t1, t3, 3b
	mv s1, t2
	j 3b
5:
	li a0, 1
	beqz s0, 8f
6:
	beqz s1, 8f
	lw t1, 0(s0)			# p_type
	li t3, 1			# PT_LOAD
	beq t1, t3, 7f
	addi s0, s0, 56
	addi s1, s1, -1
	j 6b
7:
	li a0, 42
8:
	li a7, 93
	ecall
