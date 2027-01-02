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
	# With rd = rs1 the old CSR value and the register are exchanged or combined.
	li t1, 5
	csrw mscratch, t1
	li t1, 9
	csrrw t1, mscratch, t1		# t1 = 5, mscratch = 9
	addi t1, t1, -5
	add a0, a0, t1
	li t1, 6
	csrrs t1, mscratch, t1		# t1 = 9, mscratch = 15
	addi t1, t1, -9
	add a0, a0, t1
	li t1, 5
	csrrc t1, mscratch, t1		# t1 = 15, mscratch = 10
	addi t1, t1, -15
	add a0, a0, t1
	csrr t1, mscratch
	addi t1, t1, -10
	add a0, a0, t1			# still 42
	li a7, 93
	ecall
