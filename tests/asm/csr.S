# Reads and writes of a plain machine-mode CSR. Runs in machine mode only.
	.text
	.global _start
_start:
	li t0, 35
	csrw mscratch, t0
	csrr a0, mscratch		# 35
	csrwi mscratch, 0		# a zero immediate is still written
	csrr t1, mscratch		# 0
	add a0, a0, t1
	li t0, 0xf0
	csrw mscratch, t0
	csrsi mscratch, 5		# 0xf5
	csrci mscratch, 0x10		# 0xe5
	csrrs t1, mscratch, zero	# reads without writing
	addi t1, t1, -0xde		# 7
	add a0, a0, t1			# 42
	li a7, 93
	ecall
