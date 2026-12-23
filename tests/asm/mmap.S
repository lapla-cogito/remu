# Two anonymous mappings are distinct pieces of memory.
	.text
	.global _start
_start:
	jal map
	mv s0, a0
	jal map
	mv s1, a0
	li a0, 1
	beq s0, s1, 1f
	li t0, 11
	sd t0, 0(s0)
	li t0, 31
	sd t0, 0(s1)
	ld t0, 0(s0)
	ld t1, 0(s1)
	add a0, t0, t1			# 42
1:
	li a7, 93
	ecall
map:
	li a0, 0
	li a1, 4096
	li a2, 3			# PROT_READ | PROT_WRITE
	li a3, 0x22			# MAP_PRIVATE | MAP_ANONYMOUS
	li a4, -1
	li a5, 0
	li a7, 222
	ecall
	ret
