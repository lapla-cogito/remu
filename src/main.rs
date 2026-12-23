mod cpu;
mod decode;
mod elf_loader;
mod interp;
mod memory;
mod syscall;
mod tcg;

type TcgTbCache = hashbrown::HashMap<u64, (crate::tcg::context::TcgContext, u64)>;
type JitTbCache = hashbrown::HashMap<u64, (dynasmrt::ExecutableBuffer, u64)>;

#[derive(clap::Parser)]
#[command(version, about = "remu - RISC-V rv64gc emulator with TCG")]
struct Args {
    #[arg(long, default_value = "interp")]
    mode: String,
    #[arg(long)]
    trace: bool,
    elf: String,
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    guest_args: Vec<String>,
}

fn main() -> anyhow::Result<()> {
    env_logger::init();
    let args = <Args as clap::Parser>::parse();
    let mut cpu = crate::cpu::Cpu::new(0);
    let mut mem = crate::memory::GuestMemory::new();
    crate::elf_loader::load_elf(&args.elf, &mut cpu, &mut mem)?;
    if args.trace {
        println!("trace: entry {:#x}", cpu.pc);
    }
    let mut steps: u64 = 0;
    let mut tcg_cache: TcgTbCache = hashbrown::HashMap::new();
    let mut jit_cache: JitTbCache = hashbrown::HashMap::new();
    loop {
        if args.mode == "interp" {
            crate::interp::step(&mut cpu, &mut mem)?;
        } else if args.mode == "tcg-interp" {
            let block_start = cpu.pc;
            if args.trace {
                println!("trace: TB {:#x}", block_start);
            }
            let (ctx, end_pc) = if let Some(entry) = tcg_cache.get(&block_start) {
                (&entry.0, entry.1)
            } else {
                let translated =
                    crate::tcg::frontend::translate_block(block_start, &mem, 64, args.trace);
                tcg_cache.insert(block_start, translated);
                let entry = tcg_cache.get(&block_start).expect("just inserted");
                (&entry.0, entry.1)
            };
            let next_pc = crate::tcg::backend::execute_tcg(ctx, &mut cpu, &mut mem);
            cpu.pc = next_pc.unwrap_or(end_pc);
            if cpu.pc == block_start {
                return Ok(());
            }
        } else if args.mode == "jit" {
            let block_start = cpu.pc;
            if args.trace {
                println!("trace: TB {:#x}", block_start);
            }
            let buf = if let Some(entry) = jit_cache.get(&block_start) {
                &entry.0
            } else {
                let translated =
                    crate::tcg::frontend::translate_block(block_start, &mem, 64, args.trace);
                let b = crate::tcg::jit::compile(&translated.0, translated.1, args.trace)?;
                jit_cache.insert(block_start, (b, translated.1));
                let entry = jit_cache.get(&block_start).expect("just inserted");
                &entry.0
            };
            let f: extern "C" fn(*mut u64, *mut u64, *mut u8) -> u64 =
                unsafe { std::mem::transmute(buf.as_ptr()) };
            let gpr = cpu.gpr.as_mut_ptr();
            let fpr = cpu.fpr.as_mut_ptr();
            let mem_base = mem.mem_ptr();
            let next_pc = f(gpr, fpr, mem_base);
            cpu.pc = next_pc;
            if cpu.pc == block_start {
                return Ok(());
            }
        } else {
            anyhow::bail!("only interp, tcg-interp and jit modes supported");
        }
        steps += 1;
        if steps > 10_000_000 {
            anyhow::bail!("step limit");
        }
    }
}
