#[derive(Debug)]
pub enum Instr {
    Addi {
        rd: u8,
        rs1: u8,
        imm: i64,
    },
    Addiw {
        rd: u8,
        rs1: u8,
        imm: i64,
    },
    Slliw {
        rd: u8,
        rs1: u8,
        shamt: u32,
    },
    Srliw {
        rd: u8,
        rs1: u8,
        shamt: u32,
    },
    Sraiw {
        rd: u8,
        rs1: u8,
        shamt: u32,
    },
    Add {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Sub {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    And {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Or {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Xor {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Andi {
        rd: u8,
        rs1: u8,
        imm: i64,
    },
    Ori {
        rd: u8,
        rs1: u8,
        imm: i64,
    },
    Xori {
        rd: u8,
        rs1: u8,
        imm: i64,
    },
    Slti {
        rd: u8,
        rs1: u8,
        imm: i64,
    },
    Sltiu {
        rd: u8,
        rs1: u8,
        imm: i64,
    },
    Sll {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Srl {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Sra {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Slt {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Sltu {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Mul {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Mulh {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Mulhsu {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Mulhu {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Div {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Divu {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Rem {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Remu {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Addw {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Subw {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Sllw {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Srlw {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Sraw {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Mulw {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Divw {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Divuw {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Remw {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Remuw {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    Slli {
        rd: u8,
        rs1: u8,
        shamt: u32,
    },
    Srli {
        rd: u8,
        rs1: u8,
        shamt: u32,
    },
    Srai {
        rd: u8,
        rs1: u8,
        shamt: u32,
    },
    Auipc {
        rd: u8,
        imm: i64,
    },
    Lui {
        rd: u8,
        imm: i64,
    },
    Jal {
        rd: u8,
        imm: i64,
    },
    Jalr {
        rd: u8,
        rs1: u8,
        imm: i64,
    },
    Beq {
        rs1: u8,
        rs2: u8,
        imm: i64,
    },
    Bne {
        rs1: u8,
        rs2: u8,
        imm: i64,
    },
    Blt {
        rs1: u8,
        rs2: u8,
        imm: i64,
    },
    Bge {
        rs1: u8,
        rs2: u8,
        imm: i64,
    },
    Bltu {
        rs1: u8,
        rs2: u8,
        imm: i64,
    },
    Bgeu {
        rs1: u8,
        rs2: u8,
        imm: i64,
    },
    Lb {
        rd: u8,
        rs1: u8,
        imm: i64,
    },
    Lh {
        rd: u8,
        rs1: u8,
        imm: i64,
    },
    Lw {
        rd: u8,
        rs1: u8,
        imm: i64,
    },
    Ld {
        rd: u8,
        rs1: u8,
        imm: i64,
    },
    Lbu {
        rd: u8,
        rs1: u8,
        imm: i64,
    },
    Lhu {
        rd: u8,
        rs1: u8,
        imm: i64,
    },
    Lwu {
        rd: u8,
        rs1: u8,
        imm: i64,
    },
    Sb {
        rs1: u8,
        rs2: u8,
        imm: i64,
    },
    Sh {
        rs1: u8,
        rs2: u8,
        imm: i64,
    },
    Sw {
        rs1: u8,
        rs2: u8,
        imm: i64,
    },
    Sd {
        rs1: u8,
        rs2: u8,
        imm: i64,
    },
    Flw {
        rd: u8,
        rs1: u8,
        imm: i64,
    },
    Fld {
        rd: u8,
        rs1: u8,
        imm: i64,
    },
    Fsw {
        rs1: u8,
        rs2: u8,
        imm: i64,
    },
    Fsd {
        rs1: u8,
        rs2: u8,
        imm: i64,
    },
    FAddS {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _rm: u8,
    },
    FAddD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _rm: u8,
    },
    FSubS {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _rm: u8,
    },
    FSubD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _rm: u8,
    },
    FMulS {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _rm: u8,
    },
    FMulD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _rm: u8,
    },
    FDivS {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _rm: u8,
    },
    FDivD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _rm: u8,
    },
    FSqrtS {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FSqrtD {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FMaddS {
        rd: u8,
        rs1: u8,
        rs2: u8,
        rs3: u8,
        _rm: u8,
    },
    FMaddD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        rs3: u8,
        _rm: u8,
    },
    FMsubS {
        rd: u8,
        rs1: u8,
        rs2: u8,
        rs3: u8,
        _rm: u8,
    },
    FMsubD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        rs3: u8,
        _rm: u8,
    },
    FNmaddS {
        rd: u8,
        rs1: u8,
        rs2: u8,
        rs3: u8,
        _rm: u8,
    },
    FNmaddD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        rs3: u8,
        _rm: u8,
    },
    FNmsubS {
        rd: u8,
        rs1: u8,
        rs2: u8,
        rs3: u8,
        _rm: u8,
    },
    FNmsubD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        rs3: u8,
        _rm: u8,
    },
    FcvtWS {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FcvtWUS {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FcvtSW {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FcvtSWU {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FcvtWD {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FcvtWUD {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FcvtSD {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FcvtDS {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FcvtDW {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FcvtDWU {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FcvtLS {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FcvtLUS {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FcvtSL {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FcvtSLU {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FcvtLD {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FcvtLUD {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FcvtDL {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FcvtDLU {
        rd: u8,
        rs1: u8,
        _rm: u8,
    },
    FmvXW {
        rd: u8,
        rs1: u8,
    },
    FmvWX {
        rd: u8,
        rs1: u8,
    },
    FmvXD {
        rd: u8,
        rs1: u8,
    },
    FmvDX {
        rd: u8,
        rs1: u8,
    },
    FsgnjS {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    FsgnjD {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    FsgnjnS {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    FsgnjnD {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    FsgnjxS {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    FsgnjxD {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    FminS {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    FminD {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    FmaxS {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    FmaxD {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    FeqS {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    FeqD {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    FltS {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    FltD {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    FleS {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    FleD {
        rd: u8,
        rs1: u8,
        rs2: u8,
    },
    FclassS {
        rd: u8,
        rs1: u8,
    },
    FclassD {
        rd: u8,
        rs1: u8,
    },
    LrW {
        rd: u8,
        rs1: u8,
        _aq: bool,
        _rl: bool,
    },
    LrD {
        rd: u8,
        rs1: u8,
        _aq: bool,
        _rl: bool,
    },
    ScW {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    ScD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoSwapW {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoSwapD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoAddW {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoAddD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoXorW {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoXorD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoAndW {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoAndD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoOrW {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoOrD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoMinW {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoMinD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoMaxW {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoMaxD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoMinuW {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoMinuD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoMaxuW {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    AmoMaxuD {
        rd: u8,
        rs1: u8,
        rs2: u8,
        _aq: bool,
        _rl: bool,
    },
    CsrRW {
        rd: u8,
        rs1: u8,
        csr: u16,
    },
    CsrRS {
        rd: u8,
        rs1: u8,
        csr: u16,
    },
    CsrRC {
        rd: u8,
        rs1: u8,
        csr: u16,
    },
    CsrRWI {
        rd: u8,
        zimm: u8,
        csr: u16,
    },
    CsrRSI {
        rd: u8,
        zimm: u8,
        csr: u16,
    },
    CsrRCI {
        rd: u8,
        zimm: u8,
        csr: u16,
    },
    Mret,
    Fence,
    FenceI,
    Ecall,
    Unknown(u32),
}

fn sign_extend(val: u64, bits: u32) -> u64 {
    let shift = 64 - bits;
    ((val << shift) as i64 >> shift) as u64
}

/// Whether `rm` may appear in the rounding mode field of a floating-point instruction: modes
/// 5 and 6 are reserved, and 7 selects the dynamic rounding mode held in `frm`.
fn valid_rounding_mode(rm: u8) -> bool {
    rm <= 4 || rm == 7
}

pub fn fetch_decode(mem: &crate::memory::GuestMemory, pc: u64) -> anyhow::Result<(u32, Instr)> {
    let low = mem.read_u16(pc)? as u32;
    if (low & 3) != 3 {
        let instr = decode_compressed(low as u16);
        Ok((2, instr))
    } else {
        let high = mem.read_u16(pc + 2)? as u32;
        let raw = low | (high << 16);
        let instr = decode(raw);
        Ok((4, instr))
    }
}

pub fn decode(raw: u32) -> Instr {
    let opcode = raw & 0x7f;
    let rd = ((raw >> 7) & 0x1f) as u8;
    let rs1 = ((raw >> 15) & 0x1f) as u8;
    let rs2 = ((raw >> 20) & 0x1f) as u8;
    let funct3 = (raw >> 12) & 7;
    let funct7 = (raw >> 25) & 0x7f;
    match opcode {
        0x13 => {
            let imm12 = (raw >> 20) & 0xfff;
            let imm = sign_extend(imm12 as u64, 12) as i64;
            match funct3 {
                0 => Instr::Addi { rd, rs1, imm },
                1 => {
                    let shamt = (raw >> 20) & 0x3f;
                    match raw >> 26 {
                        0x00 => Instr::Slli { rd, rs1, shamt },
                        _ => Instr::Unknown(raw),
                    }
                }
                2 => Instr::Slti { rd, rs1, imm },
                3 => Instr::Sltiu { rd, rs1, imm },
                4 => Instr::Xori { rd, rs1, imm },
                5 => {
                    let shamt = (raw >> 20) & 0x3f;
                    match raw >> 26 {
                        0x00 => Instr::Srli { rd, rs1, shamt },
                        0x10 => Instr::Srai { rd, rs1, shamt },
                        _ => Instr::Unknown(raw),
                    }
                }
                6 => Instr::Ori { rd, rs1, imm },
                7 => Instr::Andi { rd, rs1, imm },
                _ => Instr::Unknown(raw),
            }
        }
        0x1b => {
            let imm12 = (raw >> 20) & 0xfff;
            let imm = sign_extend(imm12 as u64, 12) as i64;
            match funct3 {
                0 => Instr::Addiw { rd, rs1, imm },
                1 => {
                    let shamt = (raw >> 20) & 0x1f;
                    match funct7 {
                        0x00 => Instr::Slliw { rd, rs1, shamt },
                        _ => Instr::Unknown(raw),
                    }
                }
                5 => {
                    let shamt = (raw >> 20) & 0x1f;
                    match funct7 {
                        0x00 => Instr::Srliw { rd, rs1, shamt },
                        0x20 => Instr::Sraiw { rd, rs1, shamt },
                        _ => Instr::Unknown(raw),
                    }
                }
                _ => Instr::Unknown(raw),
            }
        }
        0x17 => {
            let imm20 = raw & 0xfffff000;
            let imm = sign_extend(imm20 as u64, 32) as i64;
            Instr::Auipc { rd, imm }
        }
        0x33 => match (funct3, funct7) {
            (0, 0) => Instr::Add { rd, rs1, rs2 },
            (0, 0x20) => Instr::Sub { rd, rs1, rs2 },
            (1, 0) => Instr::Sll { rd, rs1, rs2 },
            (2, 0) => Instr::Slt { rd, rs1, rs2 },
            (3, 0) => Instr::Sltu { rd, rs1, rs2 },
            (4, 0) => Instr::Xor { rd, rs1, rs2 },
            (5, 0) => Instr::Srl { rd, rs1, rs2 },
            (5, 0x20) => Instr::Sra { rd, rs1, rs2 },
            (6, 0) => Instr::Or { rd, rs1, rs2 },
            (7, 0) => Instr::And { rd, rs1, rs2 },
            (0, 1) => Instr::Mul { rd, rs1, rs2 },
            (1, 1) => Instr::Mulh { rd, rs1, rs2 },
            (2, 1) => Instr::Mulhsu { rd, rs1, rs2 },
            (3, 1) => Instr::Mulhu { rd, rs1, rs2 },
            (4, 1) => Instr::Div { rd, rs1, rs2 },
            (5, 1) => Instr::Divu { rd, rs1, rs2 },
            (6, 1) => Instr::Rem { rd, rs1, rs2 },
            (7, 1) => Instr::Remu { rd, rs1, rs2 },
            _ => Instr::Unknown(raw),
        },
        0x3b => match (funct3, funct7) {
            (0, 0) => Instr::Addw { rd, rs1, rs2 },
            (0, 0x20) => Instr::Subw { rd, rs1, rs2 },
            (1, 0) => Instr::Sllw { rd, rs1, rs2 },
            (5, 0) => Instr::Srlw { rd, rs1, rs2 },
            (5, 0x20) => Instr::Sraw { rd, rs1, rs2 },
            (0, 1) => Instr::Mulw { rd, rs1, rs2 },
            (4, 1) => Instr::Divw { rd, rs1, rs2 },
            (5, 1) => Instr::Divuw { rd, rs1, rs2 },
            (6, 1) => Instr::Remw { rd, rs1, rs2 },
            (7, 1) => Instr::Remuw { rd, rs1, rs2 },
            _ => Instr::Unknown(raw),
        },
        0x37 => {
            let imm20 = raw & 0xfffff000;
            let imm = sign_extend(imm20 as u64, 32) as i64;
            Instr::Lui { rd, imm }
        }
        0x63 => {
            let imm12 = ((raw >> 31) & 1) << 12
                | ((raw >> 7) & 1) << 11
                | ((raw >> 25) & 0x3f) << 5
                | ((raw >> 8) & 0xf) << 1;
            let imm = sign_extend(imm12 as u64, 13) as i64;
            match funct3 {
                0 => Instr::Beq { rs1, rs2, imm },
                1 => Instr::Bne { rs1, rs2, imm },
                4 => Instr::Blt { rs1, rs2, imm },
                5 => Instr::Bge { rs1, rs2, imm },
                6 => Instr::Bltu { rs1, rs2, imm },
                7 => Instr::Bgeu { rs1, rs2, imm },
                _ => Instr::Unknown(raw),
            }
        }
        0x67 => {
            let imm12 = (raw >> 20) & 0xfff;
            let imm = sign_extend(imm12 as u64, 12) as i64;
            match funct3 {
                0 => Instr::Jalr { rd, rs1, imm },
                _ => Instr::Unknown(raw),
            }
        }
        0x6f => {
            let imm20 = ((raw >> 31) & 1) << 20
                | ((raw >> 21) & 0x3ff) << 1
                | ((raw >> 20) & 1) << 11
                | ((raw >> 12) & 0xff) << 12;
            let imm = sign_extend(imm20 as u64, 21) as i64;
            Instr::Jal { rd, imm }
        }
        0x03 => {
            let imm12 = (raw >> 20) & 0xfff;
            let imm = sign_extend(imm12 as u64, 12) as i64;
            match funct3 {
                0 => Instr::Lb { rd, rs1, imm },
                1 => Instr::Lh { rd, rs1, imm },
                2 => Instr::Lw { rd, rs1, imm },
                3 => Instr::Ld { rd, rs1, imm },
                4 => Instr::Lbu { rd, rs1, imm },
                5 => Instr::Lhu { rd, rs1, imm },
                6 => Instr::Lwu { rd, rs1, imm },
                _ => Instr::Unknown(raw),
            }
        }
        0x23 => {
            let imm12 = ((raw >> 25) & 0x7f) << 5 | ((raw >> 7) & 0x1f);
            let imm = sign_extend(imm12 as u64, 12) as i64;
            match funct3 {
                0 => Instr::Sb { rs1, rs2, imm },
                1 => Instr::Sh { rs1, rs2, imm },
                2 => Instr::Sw { rs1, rs2, imm },
                3 => Instr::Sd { rs1, rs2, imm },
                _ => Instr::Unknown(raw),
            }
        }
        0x0f => {
            // MISC-MEM: FENCE and FENCE.I. Their remaining fields are reserved for
            // finer-grained fences and have to be ignored.
            match funct3 {
                0 => Instr::Fence,
                1 => Instr::FenceI,
                _ => Instr::Unknown(raw),
            }
        }
        0x2f => {
            let funct7 = (raw >> 25) & 0x7f;
            let aq = (funct7 & 2) != 0;
            let rl = (funct7 & 1) != 0;
            let funct5 = (funct7 >> 2) & 0x1f;
            match (funct5, funct3) {
                (0x02, 2) if rs2 == 0 => Instr::LrW {
                    rd,
                    rs1,
                    _aq: aq,
                    _rl: rl,
                },
                (0x02, 3) if rs2 == 0 => Instr::LrD {
                    rd,
                    rs1,
                    _aq: aq,
                    _rl: rl,
                },
                (0x03, 2) => Instr::ScW {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x03, 3) => Instr::ScD {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x00, 2) => Instr::AmoAddW {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x00, 3) => Instr::AmoAddD {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x01, 2) => Instr::AmoSwapW {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x01, 3) => Instr::AmoSwapD {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x04, 2) => Instr::AmoXorW {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x04, 3) => Instr::AmoXorD {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x08, 2) => Instr::AmoOrW {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x08, 3) => Instr::AmoOrD {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x0c, 2) => Instr::AmoAndW {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x0c, 3) => Instr::AmoAndD {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x10, 2) => Instr::AmoMinW {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x10, 3) => Instr::AmoMinD {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x14, 2) => Instr::AmoMaxW {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x14, 3) => Instr::AmoMaxD {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x18, 2) => Instr::AmoMinuW {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x18, 3) => Instr::AmoMinuD {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x1c, 2) => Instr::AmoMaxuW {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                (0x1c, 3) => Instr::AmoMaxuD {
                    rd,
                    rs1,
                    rs2,
                    _aq: aq,
                    _rl: rl,
                },
                _ => Instr::Unknown(raw),
            }
        }
        0x07 => {
            let imm12 = (raw >> 20) & 0xfff;
            let imm = sign_extend(imm12 as u64, 12) as i64;
            match funct3 {
                2 => Instr::Flw { rd, rs1, imm },
                3 => Instr::Fld { rd, rs1, imm },
                _ => Instr::Unknown(raw),
            }
        }
        0x27 => {
            let imm12 = ((raw >> 25) & 0x7f) << 5 | ((raw >> 7) & 0x1f);
            let imm = sign_extend(imm12 as u64, 12) as i64;
            match funct3 {
                2 => Instr::Fsw { rs1, rs2, imm },
                3 => Instr::Fsd { rs1, rs2, imm },
                _ => Instr::Unknown(raw),
            }
        }
        0x43 | 0x47 | 0x4b | 0x4f => {
            let rs3 = ((raw >> 27) & 0x1f) as u8;
            let rm = funct3 as u8;
            // Bits 26:25 select the format: 0 is single and 1 is double precision. Half and
            // quad precision are not implemented.
            let format = (raw >> 25) & 3;
            if !valid_rounding_mode(rm) {
                return Instr::Unknown(raw);
            }
            match (opcode, format) {
                (0x43, 0) => Instr::FMaddS {
                    rd,
                    rs1,
                    rs2,
                    rs3,
                    _rm: rm,
                },
                (0x43, 1) => Instr::FMaddD {
                    rd,
                    rs1,
                    rs2,
                    rs3,
                    _rm: rm,
                },
                (0x47, 0) => Instr::FMsubS {
                    rd,
                    rs1,
                    rs2,
                    rs3,
                    _rm: rm,
                },
                (0x47, 1) => Instr::FMsubD {
                    rd,
                    rs1,
                    rs2,
                    rs3,
                    _rm: rm,
                },
                (0x4b, 0) => Instr::FNmsubS {
                    rd,
                    rs1,
                    rs2,
                    rs3,
                    _rm: rm,
                },
                (0x4b, 1) => Instr::FNmsubD {
                    rd,
                    rs1,
                    rs2,
                    rs3,
                    _rm: rm,
                },
                (0x4f, 0) => Instr::FNmaddS {
                    rd,
                    rs1,
                    rs2,
                    rs3,
                    _rm: rm,
                },
                (0x4f, 1) => Instr::FNmaddD {
                    rd,
                    rs1,
                    rs2,
                    rs3,
                    _rm: rm,
                },
                _ => Instr::Unknown(raw),
            }
        }
        0x53 => {
            let rm = funct3 as u8;
            // For most operations funct3 is a rounding mode; for the others it selects the
            // operation, and rs2 does so for the unary ones.
            let rounds = valid_rounding_mode(rm);
            match funct7 {
                0x00 if rounds => Instr::FAddS {
                    rd,
                    rs1,
                    rs2,
                    _rm: rm,
                },
                0x01 if rounds => Instr::FAddD {
                    rd,
                    rs1,
                    rs2,
                    _rm: rm,
                },
                0x04 if rounds => Instr::FSubS {
                    rd,
                    rs1,
                    rs2,
                    _rm: rm,
                },
                0x05 if rounds => Instr::FSubD {
                    rd,
                    rs1,
                    rs2,
                    _rm: rm,
                },
                0x08 if rounds => Instr::FMulS {
                    rd,
                    rs1,
                    rs2,
                    _rm: rm,
                },
                0x09 if rounds => Instr::FMulD {
                    rd,
                    rs1,
                    rs2,
                    _rm: rm,
                },
                0x0c if rounds => Instr::FDivS {
                    rd,
                    rs1,
                    rs2,
                    _rm: rm,
                },
                0x0d if rounds => Instr::FDivD {
                    rd,
                    rs1,
                    rs2,
                    _rm: rm,
                },
                0x2c if rounds && rs2 == 0 => Instr::FSqrtS { rd, rs1, _rm: rm },
                0x2d if rounds && rs2 == 0 => Instr::FSqrtD { rd, rs1, _rm: rm },
                0x10 => match rm {
                    0 => Instr::FsgnjS { rd, rs1, rs2 },
                    1 => Instr::FsgnjnS { rd, rs1, rs2 },
                    2 => Instr::FsgnjxS { rd, rs1, rs2 },
                    _ => Instr::Unknown(raw),
                },
                0x11 => match rm {
                    0 => Instr::FsgnjD { rd, rs1, rs2 },
                    1 => Instr::FsgnjnD { rd, rs1, rs2 },
                    2 => Instr::FsgnjxD { rd, rs1, rs2 },
                    _ => Instr::Unknown(raw),
                },
                0x14 => match rm {
                    0 => Instr::FminS { rd, rs1, rs2 },
                    1 => Instr::FmaxS { rd, rs1, rs2 },
                    _ => Instr::Unknown(raw),
                },
                0x15 => match rm {
                    0 => Instr::FminD { rd, rs1, rs2 },
                    1 => Instr::FmaxD { rd, rs1, rs2 },
                    _ => Instr::Unknown(raw),
                },
                0x20 if rounds && rs2 == 1 => Instr::FcvtSD { rd, rs1, _rm: rm },
                0x21 if rounds && rs2 == 0 => Instr::FcvtDS { rd, rs1, _rm: rm },
                0x50 => match rm {
                    0 => Instr::FleS { rd, rs1, rs2 },
                    1 => Instr::FltS { rd, rs1, rs2 },
                    2 => Instr::FeqS { rd, rs1, rs2 },
                    _ => Instr::Unknown(raw),
                },
                0x51 => match rm {
                    0 => Instr::FleD { rd, rs1, rs2 },
                    1 => Instr::FltD { rd, rs1, rs2 },
                    2 => Instr::FeqD { rd, rs1, rs2 },
                    _ => Instr::Unknown(raw),
                },
                0x60 if rounds => match rs2 {
                    0 => Instr::FcvtWS { rd, rs1, _rm: rm },
                    1 => Instr::FcvtWUS { rd, rs1, _rm: rm },
                    2 => Instr::FcvtLS { rd, rs1, _rm: rm },
                    3 => Instr::FcvtLUS { rd, rs1, _rm: rm },
                    _ => Instr::Unknown(raw),
                },
                0x61 if rounds => match rs2 {
                    0 => Instr::FcvtWD { rd, rs1, _rm: rm },
                    1 => Instr::FcvtWUD { rd, rs1, _rm: rm },
                    2 => Instr::FcvtLD { rd, rs1, _rm: rm },
                    3 => Instr::FcvtLUD { rd, rs1, _rm: rm },
                    _ => Instr::Unknown(raw),
                },
                0x68 if rounds => match rs2 {
                    0 => Instr::FcvtSW { rd, rs1, _rm: rm },
                    1 => Instr::FcvtSWU { rd, rs1, _rm: rm },
                    2 => Instr::FcvtSL { rd, rs1, _rm: rm },
                    3 => Instr::FcvtSLU { rd, rs1, _rm: rm },
                    _ => Instr::Unknown(raw),
                },
                0x69 if rounds => match rs2 {
                    0 => Instr::FcvtDW { rd, rs1, _rm: rm },
                    1 => Instr::FcvtDWU { rd, rs1, _rm: rm },
                    2 => Instr::FcvtDL { rd, rs1, _rm: rm },
                    3 => Instr::FcvtDLU { rd, rs1, _rm: rm },
                    _ => Instr::Unknown(raw),
                },
                0x70 if rs2 == 0 => match rm {
                    0 => Instr::FmvXW { rd, rs1 },
                    1 => Instr::FclassS { rd, rs1 },
                    _ => Instr::Unknown(raw),
                },
                0x71 if rs2 == 0 => match rm {
                    0 => Instr::FmvXD { rd, rs1 },
                    1 => Instr::FclassD { rd, rs1 },
                    _ => Instr::Unknown(raw),
                },
                0x78 if rs2 == 0 && rm == 0 => Instr::FmvWX { rd, rs1 },
                0x79 if rs2 == 0 && rm == 0 => Instr::FmvDX { rd, rs1 },
                _ => Instr::Unknown(raw),
            }
        }
        0x73 => {
            let funct3 = (raw >> 12) & 7;
            let rd = ((raw >> 7) & 0x1f) as u8;
            let rs1 = ((raw >> 15) & 0x1f) as u8;
            let csr = (raw >> 20) as u16;
            match funct3 {
                0 => {
                    if raw == 0x00000073 {
                        Instr::Ecall
                    } else if raw == 0x30200073 {
                        Instr::Mret
                    } else {
                        Instr::Unknown(raw)
                    }
                }
                1 => Instr::CsrRW { rd, rs1, csr },
                2 => Instr::CsrRS { rd, rs1, csr },
                3 => Instr::CsrRC { rd, rs1, csr },
                5 => {
                    let zimm = rs1;
                    Instr::CsrRWI { rd, zimm, csr }
                }
                6 => {
                    let zimm = rs1;
                    Instr::CsrRSI { rd, zimm, csr }
                }
                7 => {
                    let zimm = rs1;
                    Instr::CsrRCI { rd, zimm, csr }
                }
                _ => Instr::Unknown(raw),
            }
        }
        _ => Instr::Unknown(raw),
    }
}

/// Extracts the bits `raw[high:low]`.
fn bits(raw: u16, high: u32, low: u32) -> u64 {
    ((raw as u64) >> low) & ((1 << (high - low + 1)) - 1)
}

/// Decodes a 16-bit instruction of the C extension (RV64, with F and D) into the base
/// instruction it expands to.
///
/// The scrambled immediates are spelled out as in the instruction listings of the
/// specification: "offset[5:3] at 12:10" becomes `bits(raw, 12, 10) << 3`.
///
/// Encodings defined as HINTs expand to an instruction without effect, typically one that
/// writes to x0. Reserved encodings are `Unknown`.
pub fn decode_compressed(raw: u16) -> Instr {
    let unknown = || Instr::Unknown(raw as u32);
    // Register fields: the five-bit ones can name any register, the three-bit ones select
    // among x8..x15 (or f8..f15).
    let r_high = bits(raw, 11, 7) as u8;
    let r_low = bits(raw, 6, 2) as u8;
    let c_high = 8 + bits(raw, 9, 7) as u8;
    let c_low = 8 + bits(raw, 4, 2) as u8;
    // The six-bit immediate shared by most of quadrant 1, as a number and as a shift amount.
    let imm6 = bits(raw, 12, 12) << 5 | bits(raw, 6, 2);
    let imm = sign_extend(imm6, 6) as i64;
    let shamt = imm6 as u32;
    // Offsets of the register-relative and the stack-pointer-relative loads and stores, for
    // 4-byte and for 8-byte accesses.
    let offset_w = (bits(raw, 12, 10) << 3 | bits(raw, 6, 6) << 2 | bits(raw, 5, 5) << 6) as i64;
    let offset_d = (bits(raw, 12, 10) << 3 | bits(raw, 6, 5) << 6) as i64;
    let load_sp_w = (bits(raw, 12, 12) << 5 | bits(raw, 6, 4) << 2 | bits(raw, 3, 2) << 6) as i64;
    let load_sp_d = (bits(raw, 12, 12) << 5 | bits(raw, 6, 5) << 3 | bits(raw, 4, 2) << 6) as i64;
    let store_sp_w = (bits(raw, 12, 9) << 2 | bits(raw, 8, 7) << 6) as i64;
    let store_sp_d = (bits(raw, 12, 10) << 3 | bits(raw, 9, 7) << 6) as i64;
    let branch_offset = sign_extend(
        bits(raw, 12, 12) << 8
            | bits(raw, 11, 10) << 3
            | bits(raw, 6, 5) << 6
            | bits(raw, 4, 3) << 1
            | bits(raw, 2, 2) << 5,
        9,
    ) as i64;

    // Quadrant (the low two bits) and funct3 (the high three bits) select the instruction.
    match (raw & 3, raw >> 13) {
        (0, 0) => {
            // c.addi4spn; a zero immediate is reserved, which covers the all-zero instruction.
            let nzuimm = bits(raw, 12, 11) << 4
                | bits(raw, 10, 7) << 6
                | bits(raw, 6, 6) << 2
                | bits(raw, 5, 5) << 3;
            match nzuimm {
                0 => unknown(),
                _ => Instr::Addi {
                    rd: c_low,
                    rs1: 2,
                    imm: nzuimm as i64,
                },
            }
        }
        // c.fld
        (0, 1) => Instr::Fld {
            rd: c_low,
            rs1: c_high,
            imm: offset_d,
        },
        // c.lw
        (0, 2) => Instr::Lw {
            rd: c_low,
            rs1: c_high,
            imm: offset_w,
        },
        // c.ld
        (0, 3) => Instr::Ld {
            rd: c_low,
            rs1: c_high,
            imm: offset_d,
        },
        // c.fsd
        (0, 5) => Instr::Fsd {
            rs1: c_high,
            rs2: c_low,
            imm: offset_d,
        },
        // c.sw
        (0, 6) => Instr::Sw {
            rs1: c_high,
            rs2: c_low,
            imm: offset_w,
        },
        // c.sd
        (0, 7) => Instr::Sd {
            rs1: c_high,
            rs2: c_low,
            imm: offset_d,
        },

        // c.addi, including c.nop
        (1, 0) => Instr::Addi {
            rd: r_high,
            rs1: r_high,
            imm,
        },
        // c.addiw
        (1, 1) => match r_high {
            0 => unknown(),
            rd => Instr::Addiw { rd, rs1: rd, imm },
        },
        // c.li
        (1, 2) => Instr::Addi {
            rd: r_high,
            rs1: 0,
            imm,
        },
        (1, 3) if r_high == 2 => {
            // c.addi16sp
            let nzimm = sign_extend(
                bits(raw, 12, 12) << 9
                    | bits(raw, 6, 6) << 4
                    | bits(raw, 5, 5) << 6
                    | bits(raw, 4, 3) << 7
                    | bits(raw, 2, 2) << 5,
                10,
            ) as i64;
            match nzimm {
                0 => unknown(),
                _ => Instr::Addi {
                    rd: 2,
                    rs1: 2,
                    imm: nzimm,
                },
            }
        }
        // c.lui
        (1, 3) => match imm {
            0 => unknown(),
            _ => Instr::Lui {
                rd: r_high,
                imm: imm << 12,
            },
        },
        (1, 4) => {
            let (rd, rs2) = (c_high, c_low);
            match (bits(raw, 11, 10), bits(raw, 12, 12), bits(raw, 6, 5)) {
                (0, _, _) => Instr::Srli { rd, rs1: rd, shamt },
                (1, _, _) => Instr::Srai { rd, rs1: rd, shamt },
                (2, _, _) => Instr::Andi { rd, rs1: rd, imm },
                (_, 0, 0) => Instr::Sub { rd, rs1: rd, rs2 },
                (_, 0, 1) => Instr::Xor { rd, rs1: rd, rs2 },
                (_, 0, 2) => Instr::Or { rd, rs1: rd, rs2 },
                (_, 0, _) => Instr::And { rd, rs1: rd, rs2 },
                (_, _, 0) => Instr::Subw { rd, rs1: rd, rs2 },
                (_, _, 1) => Instr::Addw { rd, rs1: rd, rs2 },
                _ => unknown(),
            }
        }
        // c.j
        (1, 5) => Instr::Jal {
            rd: 0,
            imm: sign_extend(
                bits(raw, 12, 12) << 11
                    | bits(raw, 11, 11) << 4
                    | bits(raw, 10, 9) << 8
                    | bits(raw, 8, 8) << 10
                    | bits(raw, 7, 7) << 6
                    | bits(raw, 6, 6) << 7
                    | bits(raw, 5, 3) << 1
                    | bits(raw, 2, 2) << 5,
                12,
            ) as i64,
        },
        // c.beqz
        (1, 6) => Instr::Beq {
            rs1: c_high,
            rs2: 0,
            imm: branch_offset,
        },
        // c.bnez
        (1, 7) => Instr::Bne {
            rs1: c_high,
            rs2: 0,
            imm: branch_offset,
        },

        // c.slli
        (2, 0) => Instr::Slli {
            rd: r_high,
            rs1: r_high,
            shamt,
        },
        // c.fldsp
        (2, 1) => Instr::Fld {
            rd: r_high,
            rs1: 2,
            imm: load_sp_d,
        },
        // c.lwsp
        (2, 2) => match r_high {
            0 => unknown(),
            rd => Instr::Lw {
                rd,
                rs1: 2,
                imm: load_sp_w,
            },
        },
        // c.ldsp
        (2, 3) => match r_high {
            0 => unknown(),
            rd => Instr::Ld {
                rd,
                rs1: 2,
                imm: load_sp_d,
            },
        },
        (2, 4) => match (bits(raw, 12, 12), r_high, r_low) {
            // c.jr without a register is reserved; c.ebreak is not implemented.
            (_, 0, 0) => unknown(),
            // c.jr
            (0, rs1, 0) => Instr::Jalr { rd: 0, rs1, imm: 0 },
            // c.mv
            (0, rd, rs2) => Instr::Add { rd, rs1: 0, rs2 },
            // c.jalr
            (_, rs1, 0) => Instr::Jalr { rd: 1, rs1, imm: 0 },
            // c.add
            (_, rd, rs2) => Instr::Add { rd, rs1: rd, rs2 },
        },
        // c.fsdsp
        (2, 5) => Instr::Fsd {
            rs1: 2,
            rs2: r_low,
            imm: store_sp_d,
        },
        // c.swsp
        (2, 6) => Instr::Sw {
            rs1: 2,
            rs2: r_low,
            imm: store_sp_w,
        },
        // c.sdsp
        (2, 7) => Instr::Sd {
            rs1: 2,
            rs2: r_low,
            imm: store_sp_d,
        },

        // (0, 4) is reserved, and quadrant 3 holds the 32-bit instructions.
        _ => unknown(),
    }
}

#[cfg(test)]
mod tests {
    //! The encodings in these tests were produced by the GNU assembler. Expected results are
    //! given in the `Debug` notation of [`Instr`](crate::decode::Instr).

    fn decode(raw: u32) -> crate::decode::Instr {
        if raw & 3 == 3 {
            crate::decode::decode(raw)
        } else {
            crate::decode::decode_compressed(raw as u16)
        }
    }

    fn assert_decodes(cases: &[(u32, &str)]) {
        for (raw, want) in cases {
            assert_eq!(
                std::format!("{:?}", decode(*raw)),
                *want,
                "decoding {raw:#x}"
            );
        }
    }

    fn assert_unknown(encodings: &[u32]) {
        for raw in encodings {
            let instr = decode(*raw);
            assert!(
                matches!(instr, crate::decode::Instr::Unknown(_)),
                "decoding {raw:#x} gave {instr:?}"
            );
        }
    }

    #[test]
    fn immediate_shifts() {
        assert_decodes(&[
            // Shift amounts of 32 and more set the lowest bit of funct7.
            (0x03c5d513, "Srli { rd: 10, rs1: 11, shamt: 60 }"),
            (0x43c5d513, "Srai { rd: 10, rs1: 11, shamt: 60 }"),
            (0x03f59513, "Slli { rd: 10, rs1: 11, shamt: 63 }"),
            (0x01f5d513, "Srli { rd: 10, rs1: 11, shamt: 31 }"),
            (0x4015d513, "Srai { rd: 10, rs1: 11, shamt: 1 }"),
            (0x01f5951b, "Slliw { rd: 10, rs1: 11, shamt: 31 }"),
            (0x01f5d51b, "Srliw { rd: 10, rs1: 11, shamt: 31 }"),
            (0x41f5d51b, "Sraiw { rd: 10, rs1: 11, shamt: 31 }"),
        ]);
        assert_unknown(&[
            0x04051513, // slli with a bit set above the shift amount
            0x48055513, // srli/srai with another funct6 (bexti of Zbs)
            0x0205951b, // slliw by 32
            0x2015d51b, // srliw/sraiw with another funct7
        ]);
    }

    #[test]
    fn word_arithmetic() {
        assert_decodes(&[
            (0x00c5853b, "Addw { rd: 10, rs1: 11, rs2: 12 }"),
            (0x40c5853b, "Subw { rd: 10, rs1: 11, rs2: 12 }"),
            (0x00c5953b, "Sllw { rd: 10, rs1: 11, rs2: 12 }"),
            (0x00c5d53b, "Srlw { rd: 10, rs1: 11, rs2: 12 }"),
            (0x40c5d53b, "Sraw { rd: 10, rs1: 11, rs2: 12 }"),
        ]);
    }

    #[test]
    fn jumps_and_fences() {
        assert_decodes(&[
            (0x008500e7, "Jalr { rd: 1, rs1: 10, imm: 8 }"),
            (0x0ff0000f, "Fence"),  // fence iorw, iorw
            (0x0000100f, "FenceI"), // fence.i
            (0xe023030f, "Fence"),  // fence with reserved fields set
            (0xffff970f, "FenceI"), // fence.i with reserved fields set
        ]);
        assert_unknown(&[0x000510e7]); // jalr with a non-zero funct3
    }

    #[test]
    fn floating_point() {
        assert_decodes(&[
            (0xe0058553, "FmvXW { rd: 10, rs1: 11 }"),
            (0xe2058553, "FmvXD { rd: 10, rs1: 11 }"),
            (0xf0058553, "FmvWX { rd: 10, rs1: 11 }"),
            (0xf2058553, "FmvDX { rd: 10, rs1: 11 }"),
            (0xe0059553, "FclassS { rd: 10, rs1: 11 }"),
            (0xe2059553, "FclassD { rd: 10, rs1: 11 }"),
            (0x4015f553, "FcvtSD { rd: 10, rs1: 11, _rm: 7 }"),
            (0x42058553, "FcvtDS { rd: 10, rs1: 11, _rm: 0 }"),
            (0x5a05f553, "FSqrtD { rd: 10, rs1: 11, _rm: 7 }"),
            // Exact conversions still carry a rounding mode field.
            (0xd205b553, "FcvtDW { rd: 10, rs1: 11, _rm: 3 }"),
            (
                0x6ac5f543,
                "FMaddD { rd: 10, rs1: 11, rs2: 12, rs3: 13, _rm: 7 }",
            ),
        ]);
        assert_unknown(&[
            0x0020d053, // fadd.s with the reserved rounding mode 5
            0x0020e053, // fadd.s with the reserved rounding mode 6
            0x5a15f553, // fsqrt.d with a non-zero rs2
            0x4025f553, // fcvt.s.? from an unimplemented format
            0xe0158553, // fmv.x.w with a non-zero rs2
            0x6ec5f543, // fmadd.q
        ]);
    }

    #[test]
    fn compressed_loads_and_stores() {
        assert_decodes(&[
            (0x3ce0, "Fld { rd: 8, rs1: 9, imm: 248 }"),
            (0x5ce0, "Lw { rd: 8, rs1: 9, imm: 124 }"),
            (0x7ce0, "Ld { rd: 8, rs1: 9, imm: 248 }"),
            (0xbce0, "Fsd { rs1: 9, rs2: 8, imm: 248 }"),
            (0xdce0, "Sw { rs1: 9, rs2: 8, imm: 124 }"),
            (0xfce0, "Sd { rs1: 9, rs2: 8, imm: 248 }"),
            // Relative to the stack pointer.
            (0x357e, "Fld { rd: 10, rs1: 2, imm: 504 }"),
            (0x557e, "Lw { rd: 10, rs1: 2, imm: 252 }"),
            (0x757e, "Ld { rd: 10, rs1: 2, imm: 504 }"),
            (0x60e2, "Ld { rd: 1, rs1: 2, imm: 24 }"),
            (0xbfaa, "Fsd { rs1: 2, rs2: 10, imm: 504 }"),
            (0xdfaa, "Sw { rs1: 2, rs2: 10, imm: 252 }"),
            (0xca22, "Sw { rs1: 2, rs2: 8, imm: 20 }"),
            (0xffaa, "Sd { rs1: 2, rs2: 10, imm: 504 }"),
        ]);
    }

    #[test]
    fn compressed_arithmetic() {
        assert_decodes(&[
            // c.addi4spn, c.addi16sp
            (0x1fe8, "Addi { rd: 10, rs1: 2, imm: 1020 }"),
            (0x005c, "Addi { rd: 15, rs1: 2, imm: 4 }"),
            (0x7101, "Addi { rd: 2, rs1: 2, imm: -512 }"),
            (0x617d, "Addi { rd: 2, rs1: 2, imm: 496 }"),
            // c.nop, c.addi, c.addiw, c.li, c.lui
            (0x0001, "Addi { rd: 0, rs1: 0, imm: 0 }"),
            (0x1501, "Addi { rd: 10, rs1: 10, imm: -32 }"),
            (0x257d, "Addiw { rd: 10, rs1: 10, imm: 31 }"),
            (0x557d, "Addi { rd: 10, rs1: 0, imm: -1 }"),
            (0x7505, "Lui { rd: 10, imm: -126976 }"),
            (0x657d, "Lui { rd: 10, imm: 126976 }"),
            // c.srli, c.srai and c.slli with six-bit shift amounts; c.andi
            (0x9071, "Srli { rd: 8, rs1: 8, shamt: 60 }"),
            (0x9405, "Srai { rd: 8, rs1: 8, shamt: 33 }"),
            (0x1592, "Slli { rd: 11, rs1: 11, shamt: 36 }"),
            (0x0506, "Slli { rd: 10, rs1: 10, shamt: 1 }"),
            (0x983d, "Andi { rd: 8, rs1: 8, imm: -17 }"),
            (0x8c05, "Sub { rd: 8, rs1: 8, rs2: 9 }"),
            (0x8c25, "Xor { rd: 8, rs1: 8, rs2: 9 }"),
            (0x8c45, "Or { rd: 8, rs1: 8, rs2: 9 }"),
            (0x8c65, "And { rd: 8, rs1: 8, rs2: 9 }"),
            (0x9c05, "Subw { rd: 8, rs1: 8, rs2: 9 }"),
            (0x9c25, "Addw { rd: 8, rs1: 8, rs2: 9 }"),
            // c.mv, c.add
            (0x852e, "Add { rd: 10, rs1: 0, rs2: 11 }"),
            (0x952e, "Add { rd: 10, rs1: 10, rs2: 11 }"),
        ]);
    }

    #[test]
    fn compressed_control_flow() {
        assert_decodes(&[
            (0xaffd, "Jal { rd: 0, imm: 2046 }"),
            (0xb019, "Jal { rd: 0, imm: -2042 }"),
            (0xb709, "Jal { rd: 0, imm: -254 }"),
            (0xcc75, "Beq { rs1: 8, rs2: 0, imm: 252 }"),
            (0xfff5, "Bne { rs1: 15, rs2: 0, imm: -4 }"),
            // c.jr, c.jalr
            (0x8502, "Jalr { rd: 0, rs1: 10, imm: 0 }"),
            (0x9502, "Jalr { rd: 1, rs1: 10, imm: 0 }"),
        ]);
    }

    /// HINT encodings must execute as instructions without any effect.
    #[test]
    fn compressed_hints() {
        assert_decodes(&[
            (0x4015, "Addi { rd: 0, rs1: 0, imm: 5 }"), // c.li x0, 5
            (0x802a, "Add { rd: 0, rs1: 0, rs2: 10 }"), // c.mv x0, x10
            (0x0502, "Slli { rd: 10, rs1: 10, shamt: 0 }"), // c.slli x10, 0
        ]);
    }

    #[test]
    fn compressed_reserved_encodings() {
        assert_unknown(&[
            0x0000, // defined to be illegal
            0x2001, // c.addiw without a destination
            0x6101, // c.addi16sp with a zero immediate
            0x6501, // c.lui with a zero immediate
            0x4002, // c.lwsp without a destination
            0x6002, // c.ldsp without a destination
            0x8002, // c.jr without a register
            0x8000, // reserved funct3 of quadrant 0
            0x9c41, // reserved operations next to c.subw and c.addw
            0x9c61, 0x9002, // c.ebreak, which is not implemented
        ]);
    }
}
