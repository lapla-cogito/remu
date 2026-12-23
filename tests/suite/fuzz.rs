//! Randomised differential tests.

/// Programs per instruction class.
const SEEDS: u64 = 16;

/// Random steps per program. Small enough that a diverging register points at the culprit.
const STEPS: usize = 40;

const CFLAGS: [&str; 3] = ["-march=rv64gc", "-mabi=lp64d", "-mno-relax"];

// Layout of the state block, which `tp` points to for the whole run. Everything is addressed
// in 8-byte words. The scratch memory that the random loads and stores touch follows the
// register save areas; `gp` and `sp` both point to its start.
const FP_WORD: usize = 32;
const FCSR_WORD: usize = 64;
const SCRATCH_WORD: usize = 128;
const SCRATCH_WORDS: usize = 256;
const TOTAL_WORDS: usize = SCRATCH_WORD + SCRATCH_WORDS;

/// Registers the random code may overwrite: everything but x0 and the three pointers above.
const FREE: [u8; 28] = [
    1, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28,
    29, 30, 31,
];

/// The registers reachable from the three-bit fields of compressed instructions.
const COMPACT: [u8; 8] = [8, 9, 10, 11, 12, 13, 14, 15];

#[derive(Clone, Copy, PartialEq)]
enum Class {
    /// RV64IMAC.
    Integer,
    /// The same plus F and D, with the floating-point state included in the dump.
    Float,
}

pub fn all() -> Vec<crate::program::Program> {
    let mut programs = Vec::new();
    for (class, label) in [(Class::Integer, "int"), (Class::Float, "fp")] {
        for seed in 0..SEEDS {
            let salt = if class == Class::Float { 1 << 32 } else { 0 };
            let mut program = crate::program::Program::new(
                std::format!("fuzz::{label}::{seed:02}"),
                crate::program::Source::Assembly(Generator::new(class, seed + salt).program()),
                &CFLAGS,
                crate::program::Expect::SameAsQemu,
            );
            program.explain = Some(explain);
            programs.push(program);
        }
    }
    programs
}

/// Names the first few places where a state dump differs from the reference.
fn explain(want: &[u8], outcome: &crate::exec::Outcome) -> Option<String> {
    let got = &outcome.stdout;
    if want.len() != TOTAL_WORDS * 8 || got.len() != want.len() {
        return None;
    }
    let word = |dump: &[u8], index: usize| {
        u64::from_le_bytes(dump[index * 8..index * 8 + 8].try_into().expect("8 bytes"))
    };
    let mut lines = Vec::new();
    let mut differing = 0;
    for index in 0..TOTAL_WORDS {
        let (want, got) = (word(want, index), word(got, index));
        if want == got {
            continue;
        }
        differing += 1;
        if lines.len() == 8 {
            continue;
        }
        let place = match index {
            _ if index < FP_WORD => std::format!("x{index}"),
            _ if index < FCSR_WORD => std::format!("f{}", index - FP_WORD),
            FCSR_WORD => "fcsr".to_string(),
            _ if index < SCRATCH_WORD => std::format!("state word {index}"),
            _ => std::format!("scratch+{:#x}", (index - SCRATCH_WORD) * 8),
        };
        lines.push(std::format!(
            "  {place}: expected {want:#018x}, got {got:#018x}"
        ));
    }
    Some(std::format!(
        "final state differs in {differing} of {TOTAL_WORDS} words:\n{}",
        lines.join("\n")
    ))
}

/// SplitMix64.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform in `0..n`.
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    /// Uniform in `low..=high`.
    fn range(&mut self, low: i64, high: i64) -> i64 {
        low + self.below((high - low + 1) as u64) as i64
    }

    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len() as u64) as usize]
    }

    /// Like [`Rng::pick`] for values that cannot be copied.
    fn take<T, const N: usize>(&mut self, items: [T; N]) -> T {
        let index = self.below(N as u64) as usize;
        items.into_iter().nth(index).expect("index is in range")
    }
}

struct Generator {
    class: Class,
    rng: Rng,
    text: String,
    labels: u32,
}

impl Generator {
    fn new(class: Class, seed: u64) -> Self {
        Generator {
            class,
            rng: Rng(seed),
            text: String::new(),
            labels: 0,
        }
    }

    fn emit(&mut self, line: String) {
        self.text.push('\t');
        self.text.push_str(&line);
        self.text.push('\n');
    }

    /// Emits a compressed instruction. Outside of these the assembler is kept from
    /// compressing anything, so every other mnemonic stands for its 32-bit encoding.
    fn emit_compressed(&mut self, line: String) {
        self.emit(".option push".to_string());
        self.emit(".option rvc".to_string());
        self.emit(line);
        self.emit(".option pop".to_string());
    }

    fn program(mut self) -> String {
        self.text
            .push_str("\t.option norvc\n\t.text\n\t.globl _start\n_start:\n");
        // Only addi, loads, stores and ecall are used outside the random part, so that a
        // divergence can be blamed on the random part.
        self.emit("la tp, state".to_string());
        self.emit(std::format!("addi gp, tp, {}", SCRATCH_WORD * 8));
        self.emit(std::format!("addi sp, tp, {}", SCRATCH_WORD * 8));
        if self.class == Class::Float {
            for f in 0..32 {
                self.emit(std::format!("fld f{f}, {}(tp)", (FP_WORD + f) * 8));
            }
        }
        for x in FREE {
            self.emit(std::format!("ld x{x}, {}(tp)", x as usize * 8));
        }

        for _ in 0..STEPS {
            self.step();
        }

        for x in 1..32 {
            self.emit(std::format!("sd x{x}, {}(tp)", x * 8));
        }
        if self.class == Class::Float {
            for f in 0..32 {
                self.emit(std::format!("fsd f{f}, {}(tp)", (FP_WORD + f) * 8));
            }
            self.emit("frcsr t0".to_string());
            self.emit(std::format!("sd t0, {}(tp)", FCSR_WORD * 8));
        }
        let total = TOTAL_WORDS * 8;
        self.emit("addi a0, zero, 1".to_string());
        self.emit("addi a1, tp, 0".to_string());
        self.emit("addi a2, zero, 2047".to_string());
        self.emit(std::format!("addi a2, a2, {}", total - 2047));
        self.emit("addi a7, zero, 64".to_string());
        self.emit("ecall".to_string());
        self.emit("addi a0, zero, 0".to_string());
        self.emit("addi a7, zero, 93".to_string());
        self.emit("ecall".to_string());

        self.text.push_str("\t.data\n\t.balign 16\nstate:\n");
        for word in 0..TOTAL_WORDS {
            let value = match word {
                _ if word < FP_WORD => {
                    if FREE.contains(&(word as u8)) {
                        self.integer_value()
                    } else {
                        0
                    }
                }
                _ if word < FCSR_WORD => self.float_value(),
                _ if word < SCRATCH_WORD => 0,
                _ if self.rng.chance(25) => self.float_value(),
                _ => self.integer_value(),
            };
            self.text.push_str(&std::format!("\t.quad {value:#018x}\n"));
        }
        self.text
    }

    /// An initial register or memory value, biased towards the edges of the 32- and 64-bit
    /// ranges where sign extension and overflow go wrong.
    fn integer_value(&mut self) -> u64 {
        const EDGES: [u64; 12] = [
            0,
            1,
            2,
            u64::MAX,
            0x7fff_ffff,
            0x8000_0000,
            0xffff_ffff,
            0xffff_ffff_8000_0000,
            0x1_0000_0000,
            0x7fff_ffff_ffff_ffff,
            0x8000_0000_0000_0000,
            0x8000_0000_0000_0001,
        ];
        match self.rng.below(10) {
            0..=2 => self.rng.pick(&EDGES),
            3 => self.rng.below(64),
            4 => self.rng.next() as u32 as i32 as i64 as u64,
            5 => self.rng.next() as u32 as u64,
            _ => self.rng.next(),
        }
    }

    /// An initial floating-point register value: doubles, properly NaN-boxed singles and a few
    /// improperly boxed ones, all biased towards special values.
    fn float_value(&mut self) -> u64 {
        const DOUBLES: [f64; 22] = [
            0.0,
            -0.0,
            1.0,
            -1.0,
            1.5,
            2.5,
            -2.5,
            0.1,
            3.0,
            1e300,
            1e-300,
            f64::MAX,
            f64::MIN_POSITIVE,
            f64::INFINITY,
            f64::NEG_INFINITY,
            2147483647.5,
            -2147483648.5,
            4294967295.5,
            9223372036854775808.0,
            -9223372036854775808.0,
            18446744073709551616.0,
            16777217.0,
        ];
        const DOUBLE_BITS: [u64; 5] = [
            0x7ff8_0000_0000_0000, // quiet NaN
            0x7ff0_0000_0000_0001, // signalling NaN
            0xfff8_0000_0000_1234, // negative quiet NaN with a payload
            0x0000_0000_0000_0001, // smallest subnormal
            0x000f_ffff_ffff_ffff, // largest subnormal
        ];
        const SINGLE_BITS: [u32; 5] = [
            0x7fc0_0000, // quiet NaN
            0x7f80_0001, // signalling NaN
            0xffc0_1234, // negative quiet NaN with a payload
            0x0000_0001, // smallest subnormal
            0x007f_ffff, // largest subnormal
        ];
        let boxed = |single: u32| 0xffff_ffff_0000_0000 | single as u64;
        match self.rng.below(12) {
            0..=2 => self.rng.pick(&DOUBLES).to_bits(),
            3 => self.rng.pick(&DOUBLE_BITS),
            4 => self.rng.next(),
            5..=7 => boxed((self.rng.pick(&DOUBLES) as f32).to_bits()),
            8 => boxed(self.rng.pick(&SINGLE_BITS)),
            9 => boxed(self.rng.next() as u32),
            10 => (self.rng.range(-1000, 1000) as f64 / 8.0).to_bits(),
            // Not NaN-boxed: reads as a single must see the canonical NaN.
            _ => self.rng.next() & 0x7fff_ffff_ffff_ffff,
        }
    }

    fn label(&mut self) -> String {
        self.labels += 1;
        std::format!(".Lskip{}", self.labels)
    }

    /// A register to write to.
    fn dst(&mut self) -> u8 {
        if self.rng.chance(4) {
            0
        } else {
            self.rng.pick(&FREE)
        }
    }

    /// A register to read from.
    fn src(&mut self) -> u8 {
        if self.rng.chance(8) {
            0
        } else {
            self.rng.pick(&FREE)
        }
    }

    fn imm12(&mut self) -> i64 {
        const EDGES: [i64; 10] = [-2048, -1025, -33, -32, -1, 0, 1, 31, 32, 2047];
        if self.rng.chance(30) {
            self.rng.pick(&EDGES)
        } else {
            self.rng.range(-2048, 2047)
        }
    }

    fn imm6(&mut self) -> i64 {
        self.rng.range(-32, 31)
    }

    fn step(&mut self) {
        let float = self.class == Class::Float && self.rng.chance(55);
        if float {
            return self.float_step();
        }
        match self.rng.below(100) {
            0..=69 => self.plain_step(),
            70..=77 => {
                // A forward conditional branch over a few instructions.
                let op = self.rng.pick(&["beq", "bne", "blt", "bge", "bltu", "bgeu"]);
                let (a, b, label) = (self.src(), self.src(), self.label());
                self.emit(std::format!("{op} x{a}, x{b}, {label}"));
                self.skipped(label);
            }
            78..=81 => {
                let (rs, label) = (self.rng.pick(&COMPACT), self.label());
                let op = self.rng.pick(&["c.beqz", "c.bnez"]);
                self.emit_compressed(std::format!("{op} x{rs}, {label}"));
                self.skipped(label);
            }
            82..=84 => {
                let (rd, label) = (self.dst(), self.label());
                self.emit(std::format!("jal x{rd}, {label}"));
                self.skipped(label);
            }
            85..=86 => {
                let label = self.label();
                self.emit_compressed(std::format!("c.j {label}"));
                self.skipped(label);
            }
            87..=93 => self.atomic_step(),
            _ => self.load_reserved_step(),
        }
    }

    /// The instructions a branch jumps over, followed by its target label.
    fn skipped(&mut self, label: String) {
        for _ in 0..self.rng.range(1, 3) {
            self.plain_step();
        }
        self.text.push_str(&std::format!("{label}:\n"));
    }

    /// One straight-line integer instruction.
    fn plain_step(&mut self) {
        let (rd, rs1, rs2) = (self.dst(), self.src(), self.src());
        match self.rng.below(100) {
            0..=24 => {
                let op = self.rng.pick(&[
                    "add", "sub", "sll", "slt", "sltu", "xor", "srl", "sra", "or", "and", "addw",
                    "subw", "sllw", "srlw", "sraw", "mul", "mulh", "mulhsu", "mulhu", "div",
                    "divu", "rem", "remu", "mulw", "divw", "divuw", "remw", "remuw",
                ]);
                self.emit(std::format!("{op} x{rd}, x{rs1}, x{rs2}"));
            }
            25..=39 => {
                let op = self
                    .rng
                    .pick(&["addi", "slti", "sltiu", "xori", "ori", "andi", "addiw"]);
                let imm = self.imm12();
                self.emit(std::format!("{op} x{rd}, x{rs1}, {imm}"));
            }
            40..=47 => {
                let op = self.rng.pick(&["slli", "srli", "srai"]);
                let shamt = self.rng.range(0, 63);
                self.emit(std::format!("{op} x{rd}, x{rs1}, {shamt}"));
            }
            48..=52 => {
                let op = self.rng.pick(&["slliw", "srliw", "sraiw"]);
                let shamt = self.rng.range(0, 31);
                self.emit(std::format!("{op} x{rd}, x{rs1}, {shamt}"));
            }
            53..=56 => {
                let op = self.rng.pick(&["lui", "auipc"]);
                let imm = self.rng.range(0, 0xfffff);
                self.emit(std::format!("{op} x{rd}, {imm:#x}"));
            }
            57..=64 => {
                let op = self
                    .rng
                    .pick(&["lb", "lbu", "lh", "lhu", "lw", "lwu", "ld"]);
                let offset = self.rng.range(0, 2040);
                self.emit(std::format!("{op} x{rd}, {offset}(gp)"));
            }
            65..=72 => {
                let op = self.rng.pick(&["sb", "sh", "sw", "sd"]);
                let offset = self.rng.range(0, 2040);
                self.emit(std::format!("{op} x{rs2}, {offset}(gp)"));
            }
            _ => self.compressed_step(),
        }
    }

    /// One straight-line compressed integer instruction.
    fn compressed_step(&mut self) {
        let rd = self.rng.pick(&FREE);
        let rs = self.rng.pick(&FREE);
        let (rdc, rsc) = (self.rng.pick(&COMPACT), self.rng.pick(&COMPACT));
        let line = match self.rng.below(22) {
            0 => {
                let imm = self.imm6();
                let imm = if imm == 0 { 1 } else { imm };
                std::format!("c.addi x{rd}, {imm}")
            }
            1 => std::format!("c.addiw x{rd}, {}", self.imm6()),
            2 => std::format!("c.li x{rd}, {}", self.imm6()),
            3 => {
                let imm = if self.rng.chance(50) {
                    self.rng.range(1, 31)
                } else {
                    self.rng.range(0xfffe0, 0xfffff)
                };
                std::format!("c.lui x{rd}, {imm:#x}")
            }
            4 => std::format!("c.slli x{rd}, {}", self.rng.range(1, 63)),
            5 => std::format!("c.srli x{rdc}, {}", self.rng.range(1, 63)),
            6 => std::format!("c.srai x{rdc}, {}", self.rng.range(1, 63)),
            7 => std::format!("c.andi x{rdc}, {}", self.imm6()),
            8 => {
                let op = self
                    .rng
                    .pick(&["c.sub", "c.xor", "c.or", "c.and", "c.subw", "c.addw"]);
                std::format!("{op} x{rdc}, x{rsc}")
            }
            9 => std::format!("c.mv x{rd}, x{rs}"),
            10 => std::format!("c.add x{rd}, x{rs}"),
            11 => std::format!("c.addi4spn x{rdc}, sp, {}", self.rng.range(1, 255) * 4),
            12 => std::format!("c.lwsp x{rd}, {}(sp)", self.rng.range(0, 63) * 4),
            13 => std::format!("c.ldsp x{rd}, {}(sp)", self.rng.range(0, 63) * 8),
            14 => std::format!("c.swsp x{}, {}(sp)", self.src(), self.rng.range(0, 63) * 4),
            15 => std::format!("c.sdsp x{}, {}(sp)", self.src(), self.rng.range(0, 63) * 8),
            16 => "c.nop".to_string(),
            17 if self.class == Class::Float => {
                let f = self.rng.below(32);
                let offset = self.rng.range(0, 63) * 8;
                let op = self.rng.pick(&["c.fldsp", "c.fsdsp"]);
                std::format!("{op} f{f}, {offset}(sp)")
            }
            _ => {
                // Register-relative forms: point a compact register into the scratch memory.
                let base = rdc;
                let address = self.rng.range(0, 128) * 8;
                self.emit(std::format!("addi x{base}, gp, {address}"));
                let narrow = self.rng.range(0, 31) * 4;
                let wide = self.rng.range(0, 31) * 8;
                let f = self.rng.pick(&COMPACT);
                let forms = if self.class == Class::Float { 6 } else { 4 };
                match self.rng.below(forms) {
                    0 => std::format!("c.lw x{rsc}, {narrow}(x{base})"),
                    1 => std::format!("c.ld x{rsc}, {wide}(x{base})"),
                    2 => std::format!("c.sw x{rsc}, {narrow}(x{base})"),
                    3 => std::format!("c.sd x{rsc}, {wide}(x{base})"),
                    4 => std::format!("c.fld f{f}, {wide}(x{base})"),
                    _ => std::format!("c.fsd f{f}, {wide}(x{base})"),
                }
            }
        };
        self.emit_compressed(line);
    }

    /// Points a register at a random doubleword of the scratch memory and returns it.
    fn scratch_pointer(&mut self) -> u8 {
        let base = self.rng.pick(&FREE);
        let address = self.rng.range(0, 255) * 8;
        self.emit(std::format!("addi x{base}, gp, {address}"));
        base
    }

    fn atomic_step(&mut self) {
        let base = self.scratch_pointer();
        let op = self.rng.pick(&[
            "amoswap", "amoadd", "amoxor", "amoand", "amoor", "amomin", "amomax", "amominu",
            "amomaxu",
        ]);
        let width = self.rng.pick(&["w", "d"]);
        let (rd, rs2) = (self.dst(), self.src());
        self.emit(std::format!("{op}.{width} x{rd}, x{rs2}, (x{base})"));
    }

    fn load_reserved_step(&mut self) {
        let base = self.scratch_pointer();
        let width = self.rng.pick(&["w", "d"]);
        let rs2 = self.src();
        let status = self.dst();
        if self.rng.chance(75) {
            // The loaded value must not replace the address before the store uses it.
            let loaded = loop {
                let candidate = self.dst();
                if candidate != base {
                    break candidate;
                }
            };
            self.emit(std::format!("lr.{width} x{loaded}, (x{base})"));
        }
        // Without the load there is no reservation and the store must fail.
        self.emit(std::format!("sc.{width} x{status}, x{rs2}, (x{base})"));
    }

    fn float_step(&mut self) {
        let (fd, fa, fb, fc) = (
            self.rng.below(32),
            self.rng.below(32),
            self.rng.below(32),
            self.rng.below(32),
        );
        let (rd, rs) = (self.dst(), self.src());
        let width = self.rng.pick(&["s", "d"]);
        let rm = self.rng.pick(&["rne", "rtz", "rdn", "rup", "rmm", "dyn"]);
        let line = match self.rng.below(100) {
            0..=19 => {
                let op = self.rng.pick(&["fadd", "fsub", "fmul", "fdiv"]);
                std::format!("{op}.{width} f{fd}, f{fa}, f{fb}, {rm}")
            }
            20..=23 => std::format!("fsqrt.{width} f{fd}, f{fa}, {rm}"),
            24..=33 => {
                let op = self.rng.pick(&["fmadd", "fmsub", "fnmadd", "fnmsub"]);
                std::format!("{op}.{width} f{fd}, f{fa}, f{fb}, f{fc}, {rm}")
            }
            34..=41 => {
                let op = self
                    .rng
                    .pick(&["fsgnj", "fsgnjn", "fsgnjx", "fmin", "fmax"]);
                std::format!("{op}.{width} f{fd}, f{fa}, f{fb}")
            }
            42..=49 => {
                let op = self.rng.pick(&["feq", "flt", "fle"]);
                std::format!("{op}.{width} x{rd}, f{fa}, f{fb}")
            }
            50..=53 => std::format!("fclass.{width} x{rd}, f{fa}"),
            54..=63 => {
                let to = self.rng.pick(&["w", "wu", "l", "lu"]);
                std::format!("fcvt.{to}.{width} x{rd}, f{fa}, {rm}")
            }
            64..=71 => {
                let from = self.rng.pick(&["w", "wu", "l", "lu"]);
                // Conversions from 32-bit integers to double are exact and take no rounding
                // mode operand.
                if width == "d" && from.starts_with('w') {
                    std::format!("fcvt.d.{from} f{fd}, x{rs}")
                } else {
                    std::format!("fcvt.{width}.{from} f{fd}, x{rs}, {rm}")
                }
            }
            72..=75 => {
                if width == "s" {
                    std::format!("fcvt.s.d f{fd}, f{fa}, {rm}")
                } else {
                    std::format!("fcvt.d.s f{fd}, f{fa}")
                }
            }
            76..=82 => self.rng.take([
                std::format!("fmv.x.w x{rd}, f{fa}"),
                std::format!("fmv.x.d x{rd}, f{fa}"),
                std::format!("fmv.w.x f{fd}, x{rs}"),
                std::format!("fmv.d.x f{fd}, x{rs}"),
            ]),
            83..=92 => {
                let offset = self.rng.range(0, 2040);
                self.rng.take([
                    std::format!("flw f{fd}, {offset}(gp)"),
                    std::format!("fld f{fd}, {offset}(gp)"),
                    std::format!("fsw f{fa}, {offset}(gp)"),
                    std::format!("fsd f{fa}, {offset}(gp)"),
                ])
            }
            _ => {
                // Only valid rounding modes: a reserved one would make later instructions trap.
                let mode = self.rng.range(0, 4);
                let flags = self.rng.range(0, 31);
                self.rng.take([
                    std::format!("fsrmi {mode}"),
                    std::format!("fsflagsi {flags}"),
                    std::format!("frflags x{rd}"),
                    std::format!("frrm x{rd}"),
                    std::format!("frcsr x{rd}"),
                ])
            }
        };
        self.emit(line);
    }
}
