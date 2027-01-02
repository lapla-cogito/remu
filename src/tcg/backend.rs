//! Interpreter for translated blocks.

/// The value of a source operand: the content of a temporary, or a constant.
fn value(temps: &[u64], arg: crate::tcg::op::TcgArg) -> u64 {
    match arg {
        crate::tcg::op::TcgArg::Temp(t) => temps[t as usize],
        crate::tcg::op::TcgArg::Const(c) => c,
        crate::tcg::op::TcgArg::Label(_) => panic!("TCG label used as a value"),
    }
}

/// The index of the temporary that a destination operand names.
fn temp(arg: crate::tcg::op::TcgArg) -> usize {
    match arg {
        crate::tcg::op::TcgArg::Temp(t) => t as usize,
        _ => panic!("TCG operand {:?} is not a temporary", arg),
    }
}

/// An operand that is part of the operation itself rather than a run-time value: a register
/// or CSR number, a condition code, a helper number.
fn immediate(arg: crate::tcg::op::TcgArg) -> u64 {
    match arg {
        crate::tcg::op::TcgArg::Const(c) => c,
        _ => panic!("TCG operand {:?} is not a constant", arg),
    }
}

fn label(arg: crate::tcg::op::TcgArg) -> usize {
    match arg {
        crate::tcg::op::TcgArg::Label(l) => l as usize,
        _ => panic!("TCG operand {:?} is not a label", arg),
    }
}

/// `dst = f(src)`
fn unary(temps: &mut [u64], op: &crate::tcg::op::TcgOp, f: impl Fn(u64) -> u64) {
    temps[temp(op.args[0])] = f(value(temps, op.args[1]));
}

/// `dst = f(src1, src2)`
fn binary(temps: &mut [u64], op: &crate::tcg::op::TcgOp, f: impl Fn(u64, u64) -> u64) {
    temps[temp(op.args[0])] = f(value(temps, op.args[1]), value(temps, op.args[2]));
}

/// `dst = f(src1, src2, src3)`
fn ternary(temps: &mut [u64], op: &crate::tcg::op::TcgOp, f: impl Fn(u64, u64, u64) -> u64) {
    temps[temp(op.args[0])] = f(
        value(temps, op.args[1]),
        value(temps, op.args[2]),
        value(temps, op.args[3]),
    );
}

/// Evaluates the condition of `SetCondI64` and `BrCondI64`.
fn compare(condition: u64, a: u64, b: u64) -> bool {
    match condition {
        0 => a == b,
        1 => a != b,
        2 => (a as i64) < (b as i64),
        3 => a < b,
        4 => (a as i64) >= (b as i64),
        5 => a >= b,
        _ => panic!("unknown TCG condition {condition}"),
    }
}

/// The single-precision number in the low half of a floating-point register value.
fn single(bits: u64) -> f32 {
    f32::from_bits(bits as u32)
}

fn double(bits: u64) -> f64 {
    f64::from_bits(bits)
}

/// A single-precision bit pattern as it is kept in a 64-bit floating-point register.
fn boxed_bits(bits: u32) -> u64 {
    (bits as u64) | 0xffff_ffff_0000_0000
}

fn boxed(x: f32) -> u64 {
    boxed_bits(x.to_bits())
}

fn min<T: std::cmp::PartialOrd>(a: T, b: T, is_nan: impl Fn(&T) -> bool) -> T {
    if is_nan(&a) {
        b
    } else if is_nan(&b) || a < b {
        a
    } else {
        b
    }
}

fn max<T: std::cmp::PartialOrd>(a: T, b: T, is_nan: impl Fn(&T) -> bool) -> T {
    if is_nan(&a) {
        b
    } else if is_nan(&b) || a > b {
        a
    } else {
        b
    }
}

/// The result of fclass for a number given by its sign, the two special values of its
/// exponent, and its mantissa with the position of the quiet bit.
fn classify(
    negative: bool,
    exponent_zero: bool,
    exponent_ones: bool,
    mantissa: u64,
    quiet: u64,
) -> u64 {
    let class = match (exponent_zero, exponent_ones, mantissa != 0) {
        // not a number: signalling or quiet
        (_, true, true) => {
            return if mantissa & quiet != 0 {
                1 << 9
            } else {
                1 << 8
            };
        }
        (_, true, false) => 0, // infinity
        (true, _, true) => 2,  // subnormal
        (true, _, false) => 3, // zero
        _ => 1,                // normal
    };
    // Bits 0 to 3 are the negative classes from infinity to zero; bits 4 to 7 mirror them.
    if negative {
        1 << class
    } else {
        1 << (7 - class)
    }
}

fn classify_single(bits: u64) -> u64 {
    let bits = bits as u32;
    let exponent = (bits >> 23) & 0xff;
    classify(
        bits >> 31 != 0,
        exponent == 0,
        exponent == 0xff,
        (bits & 0x007f_ffff) as u64,
        1 << 22,
    )
}

fn classify_double(bits: u64) -> u64 {
    let exponent = (bits >> 52) & 0x7ff;
    classify(
        bits >> 63 != 0,
        exponent == 0,
        exponent == 0x7ff,
        bits & 0x000f_ffff_ffff_ffff,
        1 << 51,
    )
}

/// Executes one translated block.
///
/// Returns the address at which execution continues if the block determined one, and `None`
/// if it continues behind the block.
pub fn execute_tcg(
    ctx: &crate::tcg::context::TcgContext,
    cpu: &mut crate::cpu::Cpu,
    mem: &mut crate::memory::GuestMemory,
) -> anyhow::Result<Option<u64>> {
    let mut temps: Vec<u64> = vec![0u64; ctx.num_temps() as usize];
    let temps = temps.as_mut_slice();
    let mut next_pc: Option<u64> = None;
    // build label to op index map
    let mut label_pos: Vec<usize> = vec![usize::MAX; ctx.num_labels() as usize];
    for (i, op) in ctx.ops.iter().enumerate() {
        if let crate::tcg::op::TcgOpcode::SetLabel = op.opc {
            label_pos[label(op.args[0])] = i;
        }
    }
    let target = |arg: crate::tcg::op::TcgArg| {
        let position = label_pos[label(arg)];
        assert!(
            position != usize::MAX,
            "TCG branch to a label that is not set"
        );
        position
    };
    let mut i: usize = 0;
    while i < ctx.ops.len() {
        let op = &ctx.ops[i];
        i += 1;
        match op.opc {
            crate::tcg::op::TcgOpcode::MovI64 => unary(temps, op, |a| a),
            crate::tcg::op::TcgOpcode::AddI64 => binary(temps, op, u64::wrapping_add),
            crate::tcg::op::TcgOpcode::SubI64 => binary(temps, op, u64::wrapping_sub),
            crate::tcg::op::TcgOpcode::AndI64 => binary(temps, op, |a, b| a & b),
            crate::tcg::op::TcgOpcode::OrI64 => binary(temps, op, |a, b| a | b),
            crate::tcg::op::TcgOpcode::XorI64 => binary(temps, op, |a, b| a ^ b),
            crate::tcg::op::TcgOpcode::ShlI64 => binary(temps, op, |a, b| a << (b & 63)),
            crate::tcg::op::TcgOpcode::ShrI64 => binary(temps, op, |a, b| a >> (b & 63)),
            crate::tcg::op::TcgOpcode::SarI64 => {
                binary(temps, op, |a, b| ((a as i64) >> (b & 63)) as u64)
            }
            crate::tcg::op::TcgOpcode::MulI64 => binary(temps, op, u64::wrapping_mul),
            crate::tcg::op::TcgOpcode::MulhI64 => binary(temps, op, |a, b| {
                (((a as i64 as i128) * (b as i64 as i128)) >> 64) as u64
            }),
            crate::tcg::op::TcgOpcode::MulhsuI64 => binary(temps, op, |a, b| {
                (((a as i64 as i128) * (b as i128)) >> 64) as u64
            }),
            crate::tcg::op::TcgOpcode::MulhuI64 => {
                binary(temps, op, |a, b| (((a as u128) * (b as u128)) >> 64) as u64)
            }
            // Division by zero and signed overflow give the results RISC-V defines for them.
            crate::tcg::op::TcgOpcode::DivsI64 => binary(temps, op, |a, b| match b {
                0 => u64::MAX,
                _ => (a as i64).wrapping_div(b as i64) as u64,
            }),
            crate::tcg::op::TcgOpcode::DivuI64 => {
                binary(temps, op, |a, b| a.checked_div(b).unwrap_or(u64::MAX))
            }
            crate::tcg::op::TcgOpcode::RemsI64 => binary(temps, op, |a, b| match b {
                0 => a,
                _ => (a as i64).wrapping_rem(b as i64) as u64,
            }),
            crate::tcg::op::TcgOpcode::RemuI64 => {
                binary(temps, op, |a, b| a.checked_rem(b).unwrap_or(a))
            }
            crate::tcg::op::TcgOpcode::SetCondI64 => {
                let condition = immediate(op.args[3]);
                binary(temps, op, |a, b| compare(condition, a, b) as u64)
            }
            crate::tcg::op::TcgOpcode::GetGprI64 => {
                temps[temp(op.args[0])] = cpu.read_gpr(immediate(op.args[1]) as u8);
            }
            crate::tcg::op::TcgOpcode::SetGprI64 => {
                cpu.write_gpr(immediate(op.args[0]) as u8, value(temps, op.args[1]));
            }
            crate::tcg::op::TcgOpcode::GetFprI64 => {
                temps[temp(op.args[0])] = cpu.read_fpr(immediate(op.args[1]) as u8);
            }
            crate::tcg::op::TcgOpcode::SetFprI64 => {
                cpu.write_fpr(immediate(op.args[0]) as u8, value(temps, op.args[1]));
            }
            crate::tcg::op::TcgOpcode::GetCsr => {
                temps[temp(op.args[0])] = cpu.read_csr(immediate(op.args[1]) as u16);
            }
            crate::tcg::op::TcgOpcode::SetCsr => {
                cpu.write_csr(immediate(op.args[0]) as u16, value(temps, op.args[1]));
            }
            crate::tcg::op::TcgOpcode::Mret => {
                let mstatus = cpu.read_csr(0x300);
                let mpp = (mstatus >> 11) & 3;
                cpu.priv_mode = mpp;
                cpu.write_csr(0x300, mstatus & !(3u64 << 11));
                next_pc = Some(cpu.read_csr(0x341));
                break;
            }
            crate::tcg::op::TcgOpcode::QemuLd8Signed => {
                let addr = value(temps, op.args[1]);
                temps[temp(op.args[0])] = mem.read_u8(addr)? as i8 as u64;
            }
            crate::tcg::op::TcgOpcode::QemuLd8Unsigned => {
                let addr = value(temps, op.args[1]);
                temps[temp(op.args[0])] = mem.read_u8(addr)? as u64;
            }
            crate::tcg::op::TcgOpcode::QemuLd16Signed => {
                let addr = value(temps, op.args[1]);
                temps[temp(op.args[0])] = mem.read_u16(addr)? as i16 as u64;
            }
            crate::tcg::op::TcgOpcode::QemuLd16Unsigned => {
                let addr = value(temps, op.args[1]);
                temps[temp(op.args[0])] = mem.read_u16(addr)? as u64;
            }
            crate::tcg::op::TcgOpcode::QemuLd32Signed => {
                let addr = value(temps, op.args[1]);
                temps[temp(op.args[0])] = mem.read_u32(addr)? as i32 as u64;
            }
            crate::tcg::op::TcgOpcode::QemuLd32Unsigned => {
                let addr = value(temps, op.args[1]);
                temps[temp(op.args[0])] = mem.read_u32(addr)? as u64;
            }
            crate::tcg::op::TcgOpcode::QemuLd64 => {
                let addr = value(temps, op.args[1]);
                temps[temp(op.args[0])] = mem.read_u64(addr)?;
            }
            crate::tcg::op::TcgOpcode::QemuSt8 => {
                let (val, addr) = (value(temps, op.args[0]), value(temps, op.args[1]));
                cpu.clear_reservation_if_overlap(addr, 1);
                mem.write_u8(addr, val as u8)?;
            }
            crate::tcg::op::TcgOpcode::QemuSt16 => {
                let (val, addr) = (value(temps, op.args[0]), value(temps, op.args[1]));
                cpu.clear_reservation_if_overlap(addr, 2);
                mem.write_u16(addr, val as u16)?;
            }
            crate::tcg::op::TcgOpcode::QemuSt32 => {
                let (val, addr) = (value(temps, op.args[0]), value(temps, op.args[1]));
                cpu.clear_reservation_if_overlap(addr, 4);
                mem.write_u32(addr, val as u32)?;
            }
            crate::tcg::op::TcgOpcode::QemuSt64 => {
                let (val, addr) = (value(temps, op.args[0]), value(temps, op.args[1]));
                cpu.clear_reservation_if_overlap(addr, 8);
                mem.write_u64(addr, val)?;
            }
            crate::tcg::op::TcgOpcode::SetNextPcI64 => {
                next_pc = Some(value(temps, op.args[0]));
            }
            crate::tcg::op::TcgOpcode::SetLabel => {
                // marker, nothing
            }
            crate::tcg::op::TcgOpcode::Br => {
                i = target(op.args[0]);
            }
            crate::tcg::op::TcgOpcode::BrCondI64 => {
                let (a, b) = (value(temps, op.args[0]), value(temps, op.args[1]));
                if compare(immediate(op.args[2]), a, b) {
                    i = target(op.args[3]);
                }
            }
            crate::tcg::op::TcgOpcode::ExitTb => {
                break;
            }
            crate::tcg::op::TcgOpcode::Call => match immediate(op.args[0]) {
                // ecall; the second operand is the address of the instruction.
                0 => {
                    if cpu.read_csr(0x305) == 0 {
                        if let Some(code) = crate::syscall::handle_ecall(cpu, mem)? {
                            std::process::exit(code);
                        }
                    } else {
                        cpu.pc = immediate(op.args[1]);
                        let cause = 8u64 + cpu.priv_mode;
                        cpu.take_exception(cause, 0);
                        return Ok(Some(cpu.pc));
                    }
                }
                helper => panic!("unknown TCG helper {helper}"),
            },
            crate::tcg::op::TcgOpcode::LrW => {
                let addr = value(temps, op.args[1]);
                temps[temp(op.args[0])] = mem.read_u32(addr)? as i32 as u64;
                cpu.set_reservation(addr, 4);
            }
            crate::tcg::op::TcgOpcode::LrD => {
                let addr = value(temps, op.args[1]);
                temps[temp(op.args[0])] = mem.read_u64(addr)?;
                cpu.set_reservation(addr, 8);
            }
            crate::tcg::op::TcgOpcode::ScW => {
                let (addr, val) = (value(temps, op.args[1]), value(temps, op.args[2]));
                let failed = !cpu.check_and_clear_reservation(addr, 4);
                if !failed {
                    mem.write_u32(addr, val as u32)?;
                }
                temps[temp(op.args[0])] = failed as u64;
            }
            crate::tcg::op::TcgOpcode::ScD => {
                let (addr, val) = (value(temps, op.args[1]), value(temps, op.args[2]));
                let failed = !cpu.check_and_clear_reservation(addr, 8);
                if !failed {
                    mem.write_u64(addr, val)?;
                }
                temps[temp(op.args[0])] = failed as u64;
            }
            crate::tcg::op::TcgOpcode::FAddS => {
                binary(temps, op, |a, b| boxed(single(a) + single(b)))
            }
            crate::tcg::op::TcgOpcode::FAddD => {
                binary(temps, op, |a, b| (double(a) + double(b)).to_bits())
            }
            crate::tcg::op::TcgOpcode::FSubS => {
                binary(temps, op, |a, b| boxed(single(a) - single(b)))
            }
            crate::tcg::op::TcgOpcode::FSubD => {
                binary(temps, op, |a, b| (double(a) - double(b)).to_bits())
            }
            crate::tcg::op::TcgOpcode::FMulS => {
                binary(temps, op, |a, b| boxed(single(a) * single(b)))
            }
            crate::tcg::op::TcgOpcode::FMulD => {
                binary(temps, op, |a, b| (double(a) * double(b)).to_bits())
            }
            crate::tcg::op::TcgOpcode::FDivS => {
                binary(temps, op, |a, b| boxed(single(a) / single(b)))
            }
            crate::tcg::op::TcgOpcode::FDivD => {
                binary(temps, op, |a, b| (double(a) / double(b)).to_bits())
            }
            crate::tcg::op::TcgOpcode::FSqrtS => unary(temps, op, |a| boxed(single(a).sqrt())),
            crate::tcg::op::TcgOpcode::FSqrtD => unary(temps, op, |a| double(a).sqrt().to_bits()),
            crate::tcg::op::TcgOpcode::FMaddS => ternary(temps, op, |a, b, c| {
                boxed(single(a).mul_add(single(b), single(c)))
            }),
            crate::tcg::op::TcgOpcode::FMaddD => ternary(temps, op, |a, b, c| {
                double(a).mul_add(double(b), double(c)).to_bits()
            }),
            crate::tcg::op::TcgOpcode::FMsubS => ternary(temps, op, |a, b, c| {
                boxed(single(a).mul_add(single(b), -single(c)))
            }),
            crate::tcg::op::TcgOpcode::FMsubD => ternary(temps, op, |a, b, c| {
                double(a).mul_add(double(b), -double(c)).to_bits()
            }),
            crate::tcg::op::TcgOpcode::FNmaddS => ternary(temps, op, |a, b, c| {
                boxed((-single(a)).mul_add(single(b), -single(c)))
            }),
            crate::tcg::op::TcgOpcode::FNmaddD => ternary(temps, op, |a, b, c| {
                (-double(a)).mul_add(double(b), -double(c)).to_bits()
            }),
            crate::tcg::op::TcgOpcode::FNmsubS => ternary(temps, op, |a, b, c| {
                boxed((-single(a)).mul_add(single(b), single(c)))
            }),
            crate::tcg::op::TcgOpcode::FNmsubD => ternary(temps, op, |a, b, c| {
                (-double(a)).mul_add(double(b), double(c)).to_bits()
            }),
            crate::tcg::op::TcgOpcode::FCvtWS => unary(temps, op, |a| single(a) as i32 as u64),
            crate::tcg::op::TcgOpcode::FCvtWUS => unary(temps, op, |a| single(a) as u32 as u64),
            crate::tcg::op::TcgOpcode::FCvtLS => unary(temps, op, |a| single(a) as i64 as u64),
            crate::tcg::op::TcgOpcode::FCvtLUS => unary(temps, op, |a| single(a) as u64),
            crate::tcg::op::TcgOpcode::FCvtSW => unary(temps, op, |a| boxed(a as i32 as f32)),
            crate::tcg::op::TcgOpcode::FCvtSL => unary(temps, op, |a| boxed(a as i64 as f32)),
            crate::tcg::op::TcgOpcode::FCvtSWU => unary(temps, op, |a| boxed(a as u32 as f32)),
            crate::tcg::op::TcgOpcode::FCvtSLU => unary(temps, op, |a| boxed(a as f32)),
            crate::tcg::op::TcgOpcode::FCvtWD => unary(temps, op, |a| double(a) as i32 as u64),
            crate::tcg::op::TcgOpcode::FCvtWUD => unary(temps, op, |a| double(a) as u32 as u64),
            crate::tcg::op::TcgOpcode::FCvtLD => unary(temps, op, |a| double(a) as i64 as u64),
            crate::tcg::op::TcgOpcode::FCvtLUD => unary(temps, op, |a| double(a) as u64),
            crate::tcg::op::TcgOpcode::FCvtDW => unary(temps, op, |a| (a as i32 as f64).to_bits()),
            crate::tcg::op::TcgOpcode::FCvtDL => unary(temps, op, |a| (a as i64 as f64).to_bits()),
            crate::tcg::op::TcgOpcode::FCvtDWU => unary(temps, op, |a| (a as u32 as f64).to_bits()),
            crate::tcg::op::TcgOpcode::FCvtDLU => unary(temps, op, |a| (a as f64).to_bits()),
            crate::tcg::op::TcgOpcode::FCvtSD => unary(temps, op, |a| boxed(double(a) as f32)),
            crate::tcg::op::TcgOpcode::FCvtDS => unary(temps, op, |a| (single(a) as f64).to_bits()),
            crate::tcg::op::TcgOpcode::FMvXW => unary(temps, op, |a| a as u32 as i32 as u64),
            crate::tcg::op::TcgOpcode::FMvWX => unary(temps, op, |a| boxed_bits(a as u32)),
            crate::tcg::op::TcgOpcode::FSgnjS => binary(temps, op, |a, b| {
                boxed_bits((a as u32 & 0x7fff_ffff) | (b as u32 & 0x8000_0000))
            }),
            crate::tcg::op::TcgOpcode::FSgnjD => {
                binary(temps, op, |a, b| (a & !(1 << 63)) | (b & (1 << 63)))
            }
            crate::tcg::op::TcgOpcode::FSgnjnS => binary(temps, op, |a, b| {
                boxed_bits((a as u32 & 0x7fff_ffff) | (!(b as u32) & 0x8000_0000))
            }),
            crate::tcg::op::TcgOpcode::FSgnjnD => {
                binary(temps, op, |a, b| (a & !(1 << 63)) | (!b & (1 << 63)))
            }
            crate::tcg::op::TcgOpcode::FSgnjxS => binary(temps, op, |a, b| {
                boxed_bits(a as u32 ^ (b as u32 & 0x8000_0000))
            }),
            crate::tcg::op::TcgOpcode::FSgnjxD => binary(temps, op, |a, b| a ^ (b & (1 << 63))),
            crate::tcg::op::TcgOpcode::FMinS => binary(temps, op, |a, b| {
                boxed(min(single(a), single(b), |x| x.is_nan()))
            }),
            crate::tcg::op::TcgOpcode::FMinD => binary(temps, op, |a, b| {
                min(double(a), double(b), |x| x.is_nan()).to_bits()
            }),
            crate::tcg::op::TcgOpcode::FMaxS => binary(temps, op, |a, b| {
                boxed(max(single(a), single(b), |x| x.is_nan()))
            }),
            crate::tcg::op::TcgOpcode::FMaxD => binary(temps, op, |a, b| {
                max(double(a), double(b), |x| x.is_nan()).to_bits()
            }),
            crate::tcg::op::TcgOpcode::FeqS => {
                binary(temps, op, |a, b| (single(a) == single(b)) as u64)
            }
            crate::tcg::op::TcgOpcode::FeqD => {
                binary(temps, op, |a, b| (double(a) == double(b)) as u64)
            }
            crate::tcg::op::TcgOpcode::FltS => {
                binary(temps, op, |a, b| (single(a) < single(b)) as u64)
            }
            crate::tcg::op::TcgOpcode::FltD => {
                binary(temps, op, |a, b| (double(a) < double(b)) as u64)
            }
            crate::tcg::op::TcgOpcode::FleS => {
                binary(temps, op, |a, b| (single(a) <= single(b)) as u64)
            }
            crate::tcg::op::TcgOpcode::FleD => {
                binary(temps, op, |a, b| (double(a) <= double(b)) as u64)
            }
            crate::tcg::op::TcgOpcode::FClassS => unary(temps, op, classify_single),
            crate::tcg::op::TcgOpcode::FClassD => unary(temps, op, classify_double),
        }
    }
    Ok(next_pc)
}
