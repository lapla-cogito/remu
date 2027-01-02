/// A translated run of guest instructions.
pub struct Block {
    pub ctx: crate::tcg::context::TcgContext,
    /// Address of the instruction behind the block, where execution continues unless the
    /// block itself determines another target.
    pub end_pc: u64,
    /// The block ends with fence.i: once it has run, earlier translations may be stale.
    pub flush: bool,
}

/// Emits `sign_extend(src[31:0])` and returns the temporary holding it.
fn sign_extend_word(
    ctx: &mut crate::tcg::context::TcgContext,
    src: crate::tcg::op::TcgArg,
) -> crate::tcg::op::TcgArg {
    let thigh = ctx.new_temp();
    ctx.gen_shl_i64(thigh, src, ctx.new_const(32));
    let tword = ctx.new_temp();
    ctx.gen_sar_i64(tword, thigh, ctx.new_const(32));
    tword
}

/// Emits `zero_extend(src[31:0])` and returns the temporary holding it.
fn zero_extend_word(
    ctx: &mut crate::tcg::context::TcgContext,
    src: crate::tcg::op::TcgArg,
) -> crate::tcg::op::TcgArg {
    let tword = ctx.new_temp();
    ctx.gen_and_i64(tword, src, ctx.new_const(0xffff_ffff));
    tword
}

/// What an AMO instruction combines the value in memory and rs2 into.
enum Amo {
    Swap,
    Add,
    Xor,
    And,
    Or,
    Min,
    Max,
    Minu,
    Maxu,
}

/// Emits an AMO instruction: rd receives the value at the address in rs1, and that value is
/// replaced by its combination with rs2. `word` selects a 32-bit memory operand instead of a
/// 64-bit one.
fn gen_amo(
    ctx: &mut crate::tcg::context::TcgContext,
    op: Amo,
    word: bool,
    rd: u8,
    rs1: u8,
    rs2: u8,
) {
    let taddr = ctx.new_temp();
    ctx.gen_get_gpr_i64(taddr, rs1);
    let tsrc = ctx.new_temp();
    ctx.gen_get_gpr_i64(tsrc, rs2);
    // A word is sign-extended when it is read, and only the low half is written back.
    let told = ctx.new_temp();
    if word {
        ctx.gen_qemu_ld32_signed(told, taddr);
    } else {
        ctx.gen_qemu_ld64(told, taddr);
    }
    let tnew = ctx.new_temp();
    match op {
        Amo::Swap => ctx.gen_mov_i64(tnew, tsrc),
        Amo::Add => ctx.gen_add_i64(tnew, told, tsrc),
        Amo::Xor => ctx.gen_xor_i64(tnew, told, tsrc),
        Amo::And => ctx.gen_and_i64(tnew, told, tsrc),
        Amo::Or => ctx.gen_or_i64(tnew, told, tsrc),
        Amo::Min | Amo::Max | Amo::Minu | Amo::Maxu => {
            let unsigned = matches!(op, Amo::Minu | Amo::Maxu);
            // Bring both operands into a form that a 64-bit comparison orders correctly.
            let (told_cmp, tsrc_cmp) = match (word, unsigned) {
                (false, _) => (told, tsrc),
                (true, false) => (told, sign_extend_word(ctx, tsrc)),
                (true, true) => (zero_extend_word(ctx, told), zero_extend_word(ctx, tsrc)),
            };
            // Keep the old value unless rs2 is the smaller, respectively larger, one.
            ctx.gen_mov_i64(tnew, told);
            let keep = ctx.new_label();
            let greater_or_equal = if unsigned { 5 } else { 4 };
            if matches!(op, Amo::Min | Amo::Minu) {
                ctx.gen_brcond_i64(tsrc_cmp, told_cmp, greater_or_equal, keep);
            } else {
                ctx.gen_brcond_i64(told_cmp, tsrc_cmp, greater_or_equal, keep);
            }
            ctx.gen_mov_i64(tnew, tsrc);
            ctx.gen_set_label(keep);
        }
    }
    if word {
        ctx.gen_qemu_st32(tnew, taddr);
    } else {
        ctx.gen_qemu_st64(tnew, taddr);
    }
    ctx.gen_set_gpr_i64(rd, told);
}

/// Translates the instructions starting at `start_pc` up to and including the first one that
/// changes the control flow, but at most `max_insns` of them.
///
/// Fails if the instruction at `start_pc` itself cannot be translated. A later one only ends
/// the block, so that the failure is reported when execution actually reaches it.
pub fn translate_block(
    start_pc: u64,
    mem: &crate::memory::GuestMemory,
    max_insns: u32,
    trace: bool,
) -> anyhow::Result<Block> {
    let mut ctx = crate::tcg::context::TcgContext::new();
    let mut pc = start_pc;
    let mut count: u32 = 0;
    let mut flush = false;
    loop {
        if count >= max_insns {
            break;
        }
        let (ilen, instr) = crate::decode::fetch_decode(mem, pc)?;
        if trace {
            println!("in_asm: {:#x}: {:?}", pc, instr);
        }
        count += 1;
        let after_pc = pc.wrapping_add(ilen as u64);
        match instr {
            crate::decode::Instr::Addi { rd, rs1, imm } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_const(imm as u64);
                    let t3 = ctx.new_temp();
                    ctx.gen_add_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Addiw { rd, rs1, imm } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_const(imm as u64);
                    let t3 = ctx.new_temp();
                    ctx.gen_add_i64(t3, t1, t2);
                    // sign extend 32->64 for *w
                    let t4 = ctx.new_temp();
                    ctx.gen_shl_i64(t4, t3, ctx.new_const(32));
                    let t5 = ctx.new_temp();
                    ctx.gen_sar_i64(t5, t4, ctx.new_const(32));
                    ctx.gen_set_gpr_i64(rd, t5);
                }
            }
            crate::decode::Instr::Slliw { rd, rs1, shamt } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_const(shamt as u64);
                    let t3 = ctx.new_temp();
                    ctx.gen_shl_i64(t3, t1, t2);
                    let t4 = ctx.new_temp();
                    ctx.gen_shl_i64(t4, t3, ctx.new_const(32));
                    let t5 = ctx.new_temp();
                    ctx.gen_sar_i64(t5, t4, ctx.new_const(32));
                    ctx.gen_set_gpr_i64(rd, t5);
                }
            }
            crate::decode::Instr::Srliw { rd, rs1, shamt } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let tword = zero_extend_word(&mut ctx, t1);
                    let t2 = ctx.new_temp();
                    ctx.gen_shr_i64(t2, tword, ctx.new_const(shamt as u64));
                    let t3 = sign_extend_word(&mut ctx, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Sraiw { rd, rs1, shamt } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let tword = sign_extend_word(&mut ctx, t1);
                    let t2 = ctx.new_temp();
                    ctx.gen_sar_i64(t2, tword, ctx.new_const(shamt as u64));
                    ctx.gen_set_gpr_i64(rd, t2);
                }
            }
            crate::decode::Instr::Addw { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_add_i64(t3, t1, t2);
                    // sign extend 32->64 for *w
                    let t4 = ctx.new_temp();
                    ctx.gen_shl_i64(t4, t3, ctx.new_const(32));
                    let t5 = ctx.new_temp();
                    ctx.gen_sar_i64(t5, t4, ctx.new_const(32));
                    ctx.gen_set_gpr_i64(rd, t5);
                }
            }
            crate::decode::Instr::Subw { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_sub_i64(t3, t1, t2);
                    let t4 = ctx.new_temp();
                    ctx.gen_shl_i64(t4, t3, ctx.new_const(32));
                    let t5 = ctx.new_temp();
                    ctx.gen_sar_i64(t5, t4, ctx.new_const(32));
                    ctx.gen_set_gpr_i64(rd, t5);
                }
            }
            crate::decode::Instr::Sllw { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    // only the low five bits of rs2 give the shift amount
                    let tsh = ctx.new_temp();
                    ctx.gen_and_i64(tsh, t2, ctx.new_const(0x1f));
                    let t3 = ctx.new_temp();
                    ctx.gen_shl_i64(t3, t1, tsh);
                    let t4 = ctx.new_temp();
                    ctx.gen_shl_i64(t4, t3, ctx.new_const(32));
                    let t5 = ctx.new_temp();
                    ctx.gen_sar_i64(t5, t4, ctx.new_const(32));
                    ctx.gen_set_gpr_i64(rd, t5);
                }
            }
            crate::decode::Instr::Srlw { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    // the value shifted is the zero-extended low word of rs1
                    let tlow = ctx.new_temp();
                    ctx.gen_and_i64(tlow, t1, ctx.new_const(0xffff_ffff));
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let tsh = ctx.new_temp();
                    ctx.gen_and_i64(tsh, t2, ctx.new_const(0x1f));
                    let t3 = ctx.new_temp();
                    ctx.gen_shr_i64(t3, tlow, tsh);
                    let t4 = ctx.new_temp();
                    ctx.gen_shl_i64(t4, t3, ctx.new_const(32));
                    let t5 = ctx.new_temp();
                    ctx.gen_sar_i64(t5, t4, ctx.new_const(32));
                    ctx.gen_set_gpr_i64(rd, t5);
                }
            }
            crate::decode::Instr::Sraw { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    // the value shifted is the sign-extended low word of rs1
                    let tup = ctx.new_temp();
                    ctx.gen_shl_i64(tup, t1, ctx.new_const(32));
                    let tlow = ctx.new_temp();
                    ctx.gen_sar_i64(tlow, tup, ctx.new_const(32));
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let tsh = ctx.new_temp();
                    ctx.gen_and_i64(tsh, t2, ctx.new_const(0x1f));
                    let t3 = ctx.new_temp();
                    ctx.gen_sar_i64(t3, tlow, tsh);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Mulw { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_mul_i64(t3, t1, t2);
                    let t4 = ctx.new_temp();
                    ctx.gen_shl_i64(t4, t3, ctx.new_const(32));
                    let t5 = ctx.new_temp();
                    ctx.gen_sar_i64(t5, t4, ctx.new_const(32));
                    ctx.gen_set_gpr_i64(rd, t5);
                }
            }
            crate::decode::Instr::Divw { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let ta = sign_extend_word(&mut ctx, t1);
                    let tb = sign_extend_word(&mut ctx, t2);
                    let t3 = ctx.new_temp();
                    ctx.gen_divs_i64(t3, ta, tb);
                    let t4 = sign_extend_word(&mut ctx, t3);
                    ctx.gen_set_gpr_i64(rd, t4);
                }
            }
            crate::decode::Instr::Divuw { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let ta = zero_extend_word(&mut ctx, t1);
                    let tb = zero_extend_word(&mut ctx, t2);
                    let t3 = ctx.new_temp();
                    ctx.gen_divu_i64(t3, ta, tb);
                    let t4 = sign_extend_word(&mut ctx, t3);
                    ctx.gen_set_gpr_i64(rd, t4);
                }
            }
            crate::decode::Instr::Remw { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let ta = sign_extend_word(&mut ctx, t1);
                    let tb = sign_extend_word(&mut ctx, t2);
                    let t3 = ctx.new_temp();
                    ctx.gen_rems_i64(t3, ta, tb);
                    let t4 = sign_extend_word(&mut ctx, t3);
                    ctx.gen_set_gpr_i64(rd, t4);
                }
            }
            crate::decode::Instr::Remuw { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let ta = zero_extend_word(&mut ctx, t1);
                    let tb = zero_extend_word(&mut ctx, t2);
                    let t3 = ctx.new_temp();
                    ctx.gen_remu_i64(t3, ta, tb);
                    let t4 = sign_extend_word(&mut ctx, t3);
                    ctx.gen_set_gpr_i64(rd, t4);
                }
            }
            crate::decode::Instr::Add { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_add_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Sub { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_sub_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::And { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_and_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Andi { rd, rs1, imm } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_const(imm as u64);
                    let t3 = ctx.new_temp();
                    ctx.gen_and_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Ori { rd, rs1, imm } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_const(imm as u64);
                    let t3 = ctx.new_temp();
                    ctx.gen_or_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Xori { rd, rs1, imm } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_const(imm as u64);
                    let t3 = ctx.new_temp();
                    ctx.gen_xor_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Slti { rd, rs1, imm } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_const(imm as u64);
                    let t3 = ctx.new_temp();
                    ctx.gen_set_cond_i64(t3, t1, t2, 2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Sltiu { rd, rs1, imm } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_const(imm as u64);
                    let t3 = ctx.new_temp();
                    ctx.gen_set_cond_i64(t3, t1, t2, 3);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Or { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_or_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Xor { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_xor_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Mul { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_mul_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Mulh { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_mulh_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Mulhsu { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_mulhsu_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Mulhu { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_mulhu_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Div { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_divs_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Divu { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_divu_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Rem { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_rems_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Remu { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_remu_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Sll { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_shl_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Srl { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_shr_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Sra { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_sar_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Slt { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_set_cond_i64(t3, t1, t2, 2); // 2: signed lt
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Sltu { rd, rs1, rs2 } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t2, rs2);
                    let t3 = ctx.new_temp();
                    ctx.gen_set_cond_i64(t3, t1, t2, 3); // 3: unsigned lt
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Slli { rd, rs1, shamt } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_const(shamt as u64);
                    let t3 = ctx.new_temp();
                    ctx.gen_shl_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Srli { rd, rs1, shamt } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_const(shamt as u64);
                    let t3 = ctx.new_temp();
                    ctx.gen_shr_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Srai { rd, rs1, shamt } => {
                if rd != 0 {
                    let t1 = ctx.new_temp();
                    ctx.gen_get_gpr_i64(t1, rs1);
                    let t2 = ctx.new_const(shamt as u64);
                    let t3 = ctx.new_temp();
                    ctx.gen_sar_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Auipc { rd, imm } => {
                if rd != 0 {
                    let t1 = ctx.new_const(pc);
                    let t2 = ctx.new_const(imm as u64);
                    let t3 = ctx.new_temp();
                    ctx.gen_add_i64(t3, t1, t2);
                    ctx.gen_set_gpr_i64(rd, t3);
                }
            }
            crate::decode::Instr::Lui { rd, imm } => {
                if rd != 0 {
                    let tconst = ctx.new_const(imm as u64);
                    let t = ctx.new_temp();
                    ctx.gen_mov_i64(t, tconst);
                    ctx.gen_set_gpr_i64(rd, t);
                }
            }
            crate::decode::Instr::Lb { rd, rs1, imm } => {
                if rd != 0 {
                    let taddr = ctx.new_temp();
                    let trs = ctx.new_temp();
                    ctx.gen_get_gpr_i64(trs, rs1);
                    let timm = ctx.new_const(imm as u64);
                    ctx.gen_add_i64(taddr, trs, timm);
                    let td = ctx.new_temp();
                    ctx.gen_qemu_ld8_signed(td, taddr);
                    ctx.gen_set_gpr_i64(rd, td);
                }
            }
            crate::decode::Instr::Lh { rd, rs1, imm } => {
                if rd != 0 {
                    let taddr = ctx.new_temp();
                    let trs = ctx.new_temp();
                    ctx.gen_get_gpr_i64(trs, rs1);
                    let timm = ctx.new_const(imm as u64);
                    ctx.gen_add_i64(taddr, trs, timm);
                    let td = ctx.new_temp();
                    ctx.gen_qemu_ld16_signed(td, taddr);
                    ctx.gen_set_gpr_i64(rd, td);
                }
            }
            crate::decode::Instr::Lw { rd, rs1, imm } => {
                if rd != 0 {
                    let taddr = ctx.new_temp();
                    let trs = ctx.new_temp();
                    ctx.gen_get_gpr_i64(trs, rs1);
                    let timm = ctx.new_const(imm as u64);
                    ctx.gen_add_i64(taddr, trs, timm);
                    let td = ctx.new_temp();
                    ctx.gen_qemu_ld32_signed(td, taddr);
                    ctx.gen_set_gpr_i64(rd, td);
                }
            }
            crate::decode::Instr::Ld { rd, rs1, imm } => {
                if rd != 0 {
                    let taddr = ctx.new_temp();
                    let trs = ctx.new_temp();
                    ctx.gen_get_gpr_i64(trs, rs1);
                    let timm = ctx.new_const(imm as u64);
                    ctx.gen_add_i64(taddr, trs, timm);
                    let td = ctx.new_temp();
                    ctx.gen_qemu_ld64(td, taddr);
                    ctx.gen_set_gpr_i64(rd, td);
                }
            }
            crate::decode::Instr::Lbu { rd, rs1, imm } => {
                if rd != 0 {
                    let taddr = ctx.new_temp();
                    let trs = ctx.new_temp();
                    ctx.gen_get_gpr_i64(trs, rs1);
                    let timm = ctx.new_const(imm as u64);
                    ctx.gen_add_i64(taddr, trs, timm);
                    let td = ctx.new_temp();
                    ctx.gen_qemu_ld8_unsigned(td, taddr);
                    ctx.gen_set_gpr_i64(rd, td);
                }
            }
            crate::decode::Instr::Lhu { rd, rs1, imm } => {
                if rd != 0 {
                    let taddr = ctx.new_temp();
                    let trs = ctx.new_temp();
                    ctx.gen_get_gpr_i64(trs, rs1);
                    let timm = ctx.new_const(imm as u64);
                    ctx.gen_add_i64(taddr, trs, timm);
                    let td = ctx.new_temp();
                    ctx.gen_qemu_ld16_unsigned(td, taddr);
                    ctx.gen_set_gpr_i64(rd, td);
                }
            }
            crate::decode::Instr::Lwu { rd, rs1, imm } => {
                if rd != 0 {
                    let taddr = ctx.new_temp();
                    let trs = ctx.new_temp();
                    ctx.gen_get_gpr_i64(trs, rs1);
                    let timm = ctx.new_const(imm as u64);
                    ctx.gen_add_i64(taddr, trs, timm);
                    let td = ctx.new_temp();
                    ctx.gen_qemu_ld32_unsigned(td, taddr);
                    ctx.gen_set_gpr_i64(rd, td);
                }
            }
            crate::decode::Instr::Sb { rs1, rs2, imm } => {
                let taddr = ctx.new_temp();
                let trs1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(trs1, rs1);
                let timm = ctx.new_const(imm as u64);
                ctx.gen_add_i64(taddr, trs1, timm);
                let trs2 = ctx.new_temp();
                ctx.gen_get_gpr_i64(trs2, rs2);
                ctx.gen_qemu_st8(trs2, taddr);
            }
            crate::decode::Instr::Sh { rs1, rs2, imm } => {
                let taddr = ctx.new_temp();
                let trs1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(trs1, rs1);
                let timm = ctx.new_const(imm as u64);
                ctx.gen_add_i64(taddr, trs1, timm);
                let trs2 = ctx.new_temp();
                ctx.gen_get_gpr_i64(trs2, rs2);
                ctx.gen_qemu_st16(trs2, taddr);
            }
            crate::decode::Instr::Sw { rs1, rs2, imm } => {
                let taddr = ctx.new_temp();
                let trs1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(trs1, rs1);
                let timm = ctx.new_const(imm as u64);
                ctx.gen_add_i64(taddr, trs1, timm);
                let trs2 = ctx.new_temp();
                ctx.gen_get_gpr_i64(trs2, rs2);
                ctx.gen_qemu_st32(trs2, taddr);
            }
            crate::decode::Instr::Sd { rs1, rs2, imm } => {
                let taddr = ctx.new_temp();
                let trs1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(trs1, rs1);
                let timm = ctx.new_const(imm as u64);
                ctx.gen_add_i64(taddr, trs1, timm);
                let trs2 = ctx.new_temp();
                ctx.gen_get_gpr_i64(trs2, rs2);
                ctx.gen_qemu_st64(trs2, taddr);
            }
            crate::decode::Instr::Jal { rd, imm } => {
                if rd != 0 {
                    let tlink = ctx.new_const(after_pc);
                    ctx.gen_set_gpr_i64(rd, tlink);
                }
                let l = ctx.new_label();
                ctx.gen_br(l);
                ctx.gen_set_label(l);
                let ttarget = ctx.new_const(pc.wrapping_add(imm as u64));
                ctx.gen_set_next_pc(ttarget);
                ctx.gen_exit_tb();
                break;
            }
            crate::decode::Instr::Jalr { rd, rs1, imm } => {
                let trs = ctx.new_temp();
                ctx.gen_get_gpr_i64(trs, rs1);
                if rd != 0 {
                    let tlink = ctx.new_const(after_pc);
                    ctx.gen_set_gpr_i64(rd, tlink);
                }
                let timm = ctx.new_const(imm as u64);
                let ttarget = ctx.new_temp();
                ctx.gen_add_i64(ttarget, trs, timm);
                let tmasked = ctx.new_temp();
                ctx.gen_and_i64(tmasked, ttarget, ctx.new_const(!1u64));
                ctx.gen_set_next_pc(tmasked);
                ctx.gen_exit_tb();
                break;
            }
            crate::decode::Instr::Ecall => {
                ctx.gen_call(0, pc);
                pc = after_pc;
                break;
            }
            crate::decode::Instr::Beq { rs1, rs2, imm } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t2, rs2);
                let l = ctx.new_label();
                ctx.gen_brcond_i64(t1, t2, 0, l);
                let t_fall = ctx.new_const(after_pc);
                ctx.gen_set_next_pc(t_fall);
                ctx.gen_exit_tb();
                ctx.gen_set_label(l);
                let t_taken = ctx.new_const(pc.wrapping_add(imm as u64));
                ctx.gen_set_next_pc(t_taken);
                ctx.gen_exit_tb();
                break;
            }
            crate::decode::Instr::Bne { rs1, rs2, imm } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t2, rs2);
                let l = ctx.new_label();
                ctx.gen_brcond_i64(t1, t2, 1, l);
                let t_fall = ctx.new_const(after_pc);
                ctx.gen_set_next_pc(t_fall);
                ctx.gen_exit_tb();
                ctx.gen_set_label(l);
                let t_taken = ctx.new_const(pc.wrapping_add(imm as u64));
                ctx.gen_set_next_pc(t_taken);
                ctx.gen_exit_tb();
                break;
            }
            crate::decode::Instr::Blt { rs1, rs2, imm } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t2, rs2);
                let l = ctx.new_label();
                ctx.gen_brcond_i64(t1, t2, 2, l);
                let t_fall = ctx.new_const(after_pc);
                ctx.gen_set_next_pc(t_fall);
                ctx.gen_exit_tb();
                ctx.gen_set_label(l);
                let t_taken = ctx.new_const(pc.wrapping_add(imm as u64));
                ctx.gen_set_next_pc(t_taken);
                ctx.gen_exit_tb();
                break;
            }
            crate::decode::Instr::Bge { rs1, rs2, imm } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t2, rs2);
                let l = ctx.new_label();
                ctx.gen_brcond_i64(t1, t2, 4, l);
                let t_fall = ctx.new_const(after_pc);
                ctx.gen_set_next_pc(t_fall);
                ctx.gen_exit_tb();
                ctx.gen_set_label(l);
                let t_taken = ctx.new_const(pc.wrapping_add(imm as u64));
                ctx.gen_set_next_pc(t_taken);
                ctx.gen_exit_tb();
                break;
            }
            crate::decode::Instr::Bltu { rs1, rs2, imm } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t2, rs2);
                let l = ctx.new_label();
                ctx.gen_brcond_i64(t1, t2, 3, l);
                let t_fall = ctx.new_const(after_pc);
                ctx.gen_set_next_pc(t_fall);
                ctx.gen_exit_tb();
                ctx.gen_set_label(l);
                let t_taken = ctx.new_const(pc.wrapping_add(imm as u64));
                ctx.gen_set_next_pc(t_taken);
                ctx.gen_exit_tb();
                break;
            }
            crate::decode::Instr::Bgeu { rs1, rs2, imm } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t2, rs2);
                let l = ctx.new_label();
                ctx.gen_brcond_i64(t1, t2, 5, l);
                let t_fall = ctx.new_const(after_pc);
                ctx.gen_set_next_pc(t_fall);
                ctx.gen_exit_tb();
                ctx.gen_set_label(l);
                let t_taken = ctx.new_const(pc.wrapping_add(imm as u64));
                ctx.gen_set_next_pc(t_taken);
                ctx.gen_exit_tb();
                break;
            }
            crate::decode::Instr::Flw { rd, rs1, imm } => {
                let taddr = ctx.new_temp();
                let trs = ctx.new_temp();
                ctx.gen_get_gpr_i64(trs, rs1);
                let timm = ctx.new_const(imm as u64);
                ctx.gen_add_i64(taddr, trs, timm);
                let td = ctx.new_temp();
                ctx.gen_qemu_ld32_unsigned(td, taddr);
                let tboxed = ctx.new_temp();
                ctx.gen_or_i64(tboxed, td, ctx.new_const(0xffff_ffff_0000_0000));
                ctx.gen_set_fpr_i64(rd, tboxed);
            }
            crate::decode::Instr::Fld { rd, rs1, imm } => {
                let taddr = ctx.new_temp();
                let trs = ctx.new_temp();
                ctx.gen_get_gpr_i64(trs, rs1);
                let timm = ctx.new_const(imm as u64);
                ctx.gen_add_i64(taddr, trs, timm);
                let td = ctx.new_temp();
                ctx.gen_qemu_ld64(td, taddr);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::Fsw { rs1, rs2, imm } => {
                let taddr = ctx.new_temp();
                let trs1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(trs1, rs1);
                let timm = ctx.new_const(imm as u64);
                ctx.gen_add_i64(taddr, trs1, timm);
                let tv = ctx.new_temp();
                ctx.gen_get_fpr_i64(tv, rs2);
                ctx.gen_qemu_st32(tv, taddr);
            }
            crate::decode::Instr::Fsd { rs1, rs2, imm } => {
                let taddr = ctx.new_temp();
                let trs1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(trs1, rs1);
                let timm = ctx.new_const(imm as u64);
                ctx.gen_add_i64(taddr, trs1, timm);
                let tv = ctx.new_temp();
                ctx.gen_get_fpr_i64(tv, rs2);
                ctx.gen_qemu_st64(tv, taddr);
            }
            crate::decode::Instr::FAddS {
                rd,
                rs1,
                rs2,
                _rm: _,
            } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fadd_s(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FAddD {
                rd,
                rs1,
                rs2,
                _rm: _,
            } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fadd_d(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FSubS {
                rd,
                rs1,
                rs2,
                _rm: _,
            } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fsub_s(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FSubD {
                rd,
                rs1,
                rs2,
                _rm: _,
            } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fsub_d(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FMulS {
                rd,
                rs1,
                rs2,
                _rm: _,
            } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fmul_s(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FMulD {
                rd,
                rs1,
                rs2,
                _rm: _,
            } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fmul_d(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FDivS {
                rd,
                rs1,
                rs2,
                _rm: _,
            } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fdiv_s(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FDivD {
                rd,
                rs1,
                rs2,
                _rm: _,
            } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fdiv_d(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FSqrtS { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fsqrt_s(td, t1);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FSqrtD { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fsqrt_d(td, t1);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FMaddS {
                rd,
                rs1,
                rs2,
                rs3,
                _rm: _,
            } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let t3 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t3, rs3);
                let td = ctx.new_temp();
                ctx.gen_fmadd_s(td, t1, t2, t3);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FMaddD {
                rd,
                rs1,
                rs2,
                rs3,
                _rm: _,
            } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let t3 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t3, rs3);
                let td = ctx.new_temp();
                ctx.gen_fmadd_d(td, t1, t2, t3);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FMsubS {
                rd,
                rs1,
                rs2,
                rs3,
                _rm: _,
            } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let t3 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t3, rs3);
                let td = ctx.new_temp();
                ctx.gen_fmsub_s(td, t1, t2, t3);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FMsubD {
                rd,
                rs1,
                rs2,
                rs3,
                _rm: _,
            } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let t3 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t3, rs3);
                let td = ctx.new_temp();
                ctx.gen_fmsub_d(td, t1, t2, t3);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FNmaddS {
                rd,
                rs1,
                rs2,
                rs3,
                _rm: _,
            } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let t3 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t3, rs3);
                let td = ctx.new_temp();
                ctx.gen_fnmadd_s(td, t1, t2, t3);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FNmaddD {
                rd,
                rs1,
                rs2,
                rs3,
                _rm: _,
            } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let t3 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t3, rs3);
                let td = ctx.new_temp();
                ctx.gen_fnmadd_d(td, t1, t2, t3);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FNmsubS {
                rd,
                rs1,
                rs2,
                rs3,
                _rm: _,
            } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let t3 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t3, rs3);
                let td = ctx.new_temp();
                ctx.gen_fnmsub_s(td, t1, t2, t3);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FNmsubD {
                rd,
                rs1,
                rs2,
                rs3,
                _rm: _,
            } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let t3 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t3, rs3);
                let td = ctx.new_temp();
                ctx.gen_fnmsub_d(td, t1, t2, t3);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtWS { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_ws(td, t1);
                ctx.gen_set_gpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtWUS { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_wus(td, t1);
                ctx.gen_set_gpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtLS { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_ls(td, t1);
                ctx.gen_set_gpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtLUS { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_lus(td, t1);
                ctx.gen_set_gpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtSW { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_sw(td, t1);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtSL { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_sl(td, t1);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtSWU { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_swu(td, t1);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtSLU { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_slu(td, t1);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtWD { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_wd(td, t1);
                ctx.gen_set_gpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtWUD { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_wud(td, t1);
                ctx.gen_set_gpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtLD { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_ld(td, t1);
                ctx.gen_set_gpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtLUD { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_lud(td, t1);
                ctx.gen_set_gpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtDW { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_dw(td, t1);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtDL { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_dl(td, t1);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtDWU { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_dwu(td, t1);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtDLU { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_dlu(td, t1);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtSD { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_sd(td, t1);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FcvtDS { rd, rs1, _rm: _ } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fcvt_ds(td, t1);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FmvXW { rd, rs1 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fmv_xw(td, t1);
                ctx.gen_set_gpr_i64(rd, td);
            }
            crate::decode::Instr::FmvWX { rd, rs1 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fmv_wx(td, t1);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FmvXD { rd, rs1 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                ctx.gen_set_gpr_i64(rd, t1);
            }
            crate::decode::Instr::FmvDX { rd, rs1 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_gpr_i64(t1, rs1);
                ctx.gen_set_fpr_i64(rd, t1);
            }
            crate::decode::Instr::FsgnjS { rd, rs1, rs2 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fsgnj_s(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FsgnjD { rd, rs1, rs2 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fsgnj_d(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FsgnjnS { rd, rs1, rs2 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fsgnjn_s(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FsgnjnD { rd, rs1, rs2 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fsgnjn_d(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FsgnjxS { rd, rs1, rs2 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fsgnjx_s(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FsgnjxD { rd, rs1, rs2 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fsgnjx_d(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FminS { rd, rs1, rs2 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fmin_s(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FminD { rd, rs1, rs2 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fmin_d(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FmaxS { rd, rs1, rs2 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fmax_s(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FmaxD { rd, rs1, rs2 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fmax_d(td, t1, t2);
                ctx.gen_set_fpr_i64(rd, td);
            }
            crate::decode::Instr::FeqS { rd, rs1, rs2 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_feq_s(td, t1, t2);
                ctx.gen_set_gpr_i64(rd, td);
            }
            crate::decode::Instr::FeqD { rd, rs1, rs2 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_feq_d(td, t1, t2);
                ctx.gen_set_gpr_i64(rd, td);
            }
            crate::decode::Instr::FltS { rd, rs1, rs2 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_flt_s(td, t1, t2);
                ctx.gen_set_gpr_i64(rd, td);
            }
            crate::decode::Instr::FltD { rd, rs1, rs2 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_flt_d(td, t1, t2);
                ctx.gen_set_gpr_i64(rd, td);
            }
            crate::decode::Instr::FleS { rd, rs1, rs2 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fle_s(td, t1, t2);
                ctx.gen_set_gpr_i64(rd, td);
            }
            crate::decode::Instr::FleD { rd, rs1, rs2 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let t2 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t2, rs2);
                let td = ctx.new_temp();
                ctx.gen_fle_d(td, t1, t2);
                ctx.gen_set_gpr_i64(rd, td);
            }
            crate::decode::Instr::FclassS { rd, rs1 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fclass_s(td, t1);
                ctx.gen_set_gpr_i64(rd, td);
            }
            crate::decode::Instr::FclassD { rd, rs1 } => {
                let t1 = ctx.new_temp();
                ctx.gen_get_fpr_i64(t1, rs1);
                let td = ctx.new_temp();
                ctx.gen_fclass_d(td, t1);
                ctx.gen_set_gpr_i64(rd, td);
            }
            crate::decode::Instr::LrW { rd, rs1, .. } => {
                let taddr = ctx.new_temp();
                ctx.gen_get_gpr_i64(taddr, rs1);
                let tval = ctx.new_temp();
                ctx.gen_lr_w(tval, taddr);
                ctx.gen_set_gpr_i64(rd, tval);
            }
            crate::decode::Instr::LrD { rd, rs1, .. } => {
                let taddr = ctx.new_temp();
                ctx.gen_get_gpr_i64(taddr, rs1);
                let tval = ctx.new_temp();
                ctx.gen_lr_d(tval, taddr);
                ctx.gen_set_gpr_i64(rd, tval);
            }
            crate::decode::Instr::ScW { rd, rs1, rs2, .. } => {
                let taddr = ctx.new_temp();
                ctx.gen_get_gpr_i64(taddr, rs1);
                let tval = ctx.new_temp();
                ctx.gen_get_gpr_i64(tval, rs2);
                let tfail = ctx.new_temp();
                ctx.gen_sc_w(tfail, taddr, tval);
                ctx.gen_set_gpr_i64(rd, tfail);
            }
            crate::decode::Instr::ScD { rd, rs1, rs2, .. } => {
                let taddr = ctx.new_temp();
                ctx.gen_get_gpr_i64(taddr, rs1);
                let tval = ctx.new_temp();
                ctx.gen_get_gpr_i64(tval, rs2);
                let tfail = ctx.new_temp();
                ctx.gen_sc_d(tfail, taddr, tval);
                ctx.gen_set_gpr_i64(rd, tfail);
            }
            crate::decode::Instr::AmoSwapW { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::Swap, true, rd, rs1, rs2);
            }
            crate::decode::Instr::AmoSwapD { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::Swap, false, rd, rs1, rs2);
            }
            crate::decode::Instr::AmoAddW { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::Add, true, rd, rs1, rs2);
            }
            crate::decode::Instr::AmoAddD { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::Add, false, rd, rs1, rs2);
            }
            crate::decode::Instr::AmoXorW { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::Xor, true, rd, rs1, rs2);
            }
            crate::decode::Instr::AmoXorD { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::Xor, false, rd, rs1, rs2);
            }
            crate::decode::Instr::AmoAndW { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::And, true, rd, rs1, rs2);
            }
            crate::decode::Instr::AmoAndD { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::And, false, rd, rs1, rs2);
            }
            crate::decode::Instr::AmoOrW { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::Or, true, rd, rs1, rs2);
            }
            crate::decode::Instr::AmoOrD { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::Or, false, rd, rs1, rs2);
            }
            crate::decode::Instr::AmoMinW { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::Min, true, rd, rs1, rs2);
            }
            crate::decode::Instr::AmoMinD { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::Min, false, rd, rs1, rs2);
            }
            crate::decode::Instr::AmoMaxW { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::Max, true, rd, rs1, rs2);
            }
            crate::decode::Instr::AmoMaxD { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::Max, false, rd, rs1, rs2);
            }
            crate::decode::Instr::AmoMinuW { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::Minu, true, rd, rs1, rs2);
            }
            crate::decode::Instr::AmoMinuD { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::Minu, false, rd, rs1, rs2);
            }
            crate::decode::Instr::AmoMaxuW { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::Maxu, true, rd, rs1, rs2);
            }
            crate::decode::Instr::AmoMaxuD { rd, rs1, rs2, .. } => {
                gen_amo(&mut ctx, Amo::Maxu, false, rd, rs1, rs2);
            }
            crate::decode::Instr::CsrRW { rd, rs1, csr } => {
                let tval = ctx.new_temp();
                ctx.gen_get_gpr_i64(tval, rs1);
                let told = ctx.new_temp();
                ctx.gen_get_csr(told, csr);
                ctx.gen_set_csr(csr, tval);
                ctx.gen_set_gpr_i64(rd, told);
            }
            crate::decode::Instr::CsrRS { rd, rs1, csr } => {
                let tval = ctx.new_temp();
                ctx.gen_get_gpr_i64(tval, rs1);
                let told = ctx.new_temp();
                ctx.gen_get_csr(told, csr);
                if rs1 != 0 {
                    let tres = ctx.new_temp();
                    ctx.gen_or_i64(tres, told, tval);
                    ctx.gen_set_csr(csr, tres);
                }
                ctx.gen_set_gpr_i64(rd, told);
            }
            crate::decode::Instr::CsrRC { rd, rs1, csr } => {
                let tval = ctx.new_temp();
                ctx.gen_get_gpr_i64(tval, rs1);
                let told = ctx.new_temp();
                ctx.gen_get_csr(told, csr);
                if rs1 != 0 {
                    let tnot = ctx.new_temp();
                    ctx.gen_xor_i64(tnot, tval, ctx.new_const(u64::MAX));
                    let tres = ctx.new_temp();
                    ctx.gen_and_i64(tres, told, tnot);
                    ctx.gen_set_csr(csr, tres);
                }
                ctx.gen_set_gpr_i64(rd, told);
            }
            crate::decode::Instr::CsrRWI { rd, zimm, csr } => {
                let told = ctx.new_temp();
                ctx.gen_get_csr(told, csr);
                ctx.gen_set_gpr_i64(rd, told);
                // Unlike csrrsi and csrrci, csrrwi writes even a zero immediate.
                ctx.gen_set_csr(csr, ctx.new_const(zimm as u64));
            }
            crate::decode::Instr::CsrRSI { rd, zimm, csr } => {
                let told = ctx.new_temp();
                ctx.gen_get_csr(told, csr);
                ctx.gen_set_gpr_i64(rd, told);
                if zimm != 0 {
                    let tval = ctx.new_const(zimm as u64);
                    let tres = ctx.new_temp();
                    ctx.gen_or_i64(tres, told, tval);
                    ctx.gen_set_csr(csr, tres);
                }
            }
            crate::decode::Instr::CsrRCI { rd, zimm, csr } => {
                let told = ctx.new_temp();
                ctx.gen_get_csr(told, csr);
                ctx.gen_set_gpr_i64(rd, told);
                if zimm != 0 {
                    let tval = ctx.new_const(zimm as u64);
                    let tnot = ctx.new_temp();
                    ctx.gen_xor_i64(tnot, tval, ctx.new_const(u64::MAX));
                    let tres = ctx.new_temp();
                    ctx.gen_and_i64(tres, told, tnot);
                    ctx.gen_set_csr(csr, tres);
                }
            }
            crate::decode::Instr::Mret => {
                ctx.gen_mret();
                // Mret changes pc to mepc at runtime; do not continue sequentially.
                break;
            }
            crate::decode::Instr::Fence => {
                // nop; fallthrough to the common pc = after_pc below
            }
            crate::decode::Instr::FenceI => {
                // The code behind this instruction may just have been written. End the block
                // so that it is translated afresh, like everything else.
                flush = true;
                pc = after_pc;
                break;
            }
            crate::decode::Instr::Unknown(raw) => {
                if pc == start_pc {
                    anyhow::bail!("unknown instruction {:#x} at pc {:#x}", raw, pc);
                }
                break;
            }
        }
        pc = after_pc;
    }
    if trace {
        println!("--- TCG ops for {:#x} ---", start_pc);
        for (i, op) in ctx.ops.iter().enumerate() {
            println!("op[{}]: {:?}", i, op);
        }
    }
    Ok(Block {
        ctx,
        end_pc: pc,
        flush,
    })
}
