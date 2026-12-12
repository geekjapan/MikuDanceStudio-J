//! Measures the host CPU's scalar SSE reciprocal estimates. Build on x86-64 with
//! `rustc --edition 2021 -O tools/oracle/rcp_table.rs`. The frozen Intel tables
//! used by the renderer are deliberately independent of this measurement.
use std::arch::x86_64::{__cpuid, _mm_cvtss_f32, _mm_rcp_ss, _mm_rsqrt_ss, _mm_set_ss};
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::process::ExitCode;
use std::thread;

#[allow(dead_code)] // Two-argument math functions also use this digest format.
#[path = "../../rust/crates/mds-crtmath/src/digest.rs"]
mod math_digest;
use math_digest::{block_digest, Func, BLOCK_COUNT, BLOCK_SIZE};
const BLOCKS: usize = BLOCK_COUNT as usize;
const USAGE: &str = "usage: rcp_table digest [--threads n]\n       rcp_table table [--threads n]\n       rcp_table dump <rcpss|rsqrtss> <first> <count> <file>";

#[derive(Clone, Copy)]
enum Instruction {
    Rcp,
    Rsqrt,
}

const INSTRUCTIONS: [Instruction; 2] = [Instruction::Rcp, Instruction::Rsqrt];

impl Instruction {
    fn name(self) -> &'static str {
        match self {
            Self::Rcp => "rcpss",
            Self::Rsqrt => "rsqrtss",
        }
    }

    fn measure(self, bits: u32) -> u32 {
        // SAFETY: SSE is available on every x86-64 CPU.
        unsafe {
            let x = _mm_set_ss(f32::from_bits(bits));
            let y = match self {
                Self::Rcp => _mm_rcp_ss(x),
                Self::Rsqrt => _mm_rsqrt_ss(x),
            };
            _mm_cvtss_f32(y).to_bits()
        }
    }

    fn table(self) -> [u32; 2048] {
        std::array::from_fn(|i| {
            self.measure(match self {
                Self::Rcp => 0x3f80_0000 | (i as u32) << 12,
                Self::Rsqrt => 0x3f00_0000 + ((i as u32) << 13),
            })
        })
    }

    fn predict(self, b: u32, table: &[u32; 2048]) -> u32 {
        let sign = b & 0x8000_0000;
        let exp = (b >> 23) & 255;
        if b & 0x7fff_ffff > 0x7f80_0000 {
            return b | 0x40_0000; // quiet the NaN, preserving its payload
        }
        if exp == 0 {
            return sign | 0x7f80_0000;
        }
        match self {
            Self::Rcp if exp >= 253 => sign,
            Self::Rcp => sign | (253 - exp) << 23 | table[(b >> 12 & 2047) as usize] & 0x7f_ffff,
            Self::Rsqrt if sign != 0 => 0xffc0_0000,
            Self::Rsqrt if exp == 255 => 0,
            Self::Rsqrt => {
                let shift = (exp as i32 - 126 - (exp & 1) as i32) / 2;
                (table[(b >> 13 & 2047) as usize] as i32 - (shift << 23)) as u32
            }
        }
    }
}

fn cpu_brand() -> String {
    if __cpuid(0x8000_0000).eax < 0x8000_0004 {
        return "unknown".into();
    }
    let mut brand = Vec::with_capacity(48);
    for leaf in 0x8000_0002..=0x8000_0004 {
        let r = __cpuid(leaf);
        for word in [r.eax, r.ebx, r.ecx, r.edx] {
            brand.extend_from_slice(&word.to_le_bytes());
        }
    }
    let end = brand.iter().position(|&b| b == 0).unwrap_or(brand.len());
    String::from_utf8_lossy(&brand[..end]).into_owned()
}

fn header(out: &mut impl Write, mode: &str) -> io::Result<()> {
    let mut mxcsr = 0u32;
    // SAFETY: stmxcsr stores four bytes to this live u32. It only reads the SSE control register.
    unsafe {
        std::arch::asm!("stmxcsr [{}]", in(reg) &mut mxcsr, options(nostack, preserves_flags));
    }
    writeln!(out, "# rcp-table 1 mode={mode}")?;
    writeln!(out, "# cpu={}", cpu_brand())?;
    writeln!(
        out,
        "# compiler={}",
        option_env!("RCP_RUSTC_VERSION").unwrap_or("rustc")
    )?;
    writeln!(out, "# mxcsr={mxcsr:08x}")
}

// Keep output in block order even when workers finish out of order.
fn map_blocks<T: Send>(threads: usize, f: impl Fn(u32) -> T + Sync) -> Vec<T> {
    let per_worker = BLOCKS.div_ceil(threads.clamp(1, BLOCKS));
    thread::scope(|scope| {
        let mut jobs = Vec::new();
        for start in (0..BLOCKS).step_by(per_worker) {
            let end = (start + per_worker).min(BLOCKS);
            let f = &f;
            jobs.push(scope.spawn(move || (start..end).map(|b| f(b as u32)).collect::<Vec<_>>()));
        }
        jobs.into_iter()
            .flat_map(|job| job.join().expect("SSE worker"))
            .collect()
    })
}

fn digest(out: &mut impl Write, threads: usize) -> io::Result<()> {
    header(out, "digest")?;
    writeln!(out, "# blocks=0..{BLOCKS} block_size={BLOCK_SIZE}")?;
    for op in INSTRUCTIONS {
        let instruction: fn(f32) -> f32 = match op {
            Instruction::Rcp => |x| f32::from_bits(Instruction::Rcp.measure(x.to_bits())),
            Instruction::Rsqrt => |x| f32::from_bits(Instruction::Rsqrt.measure(x.to_bits())),
        };
        let samples = map_blocks(threads, |block| block_digest(Func::One(instruction), block));
        for (block, state) in samples.into_iter().enumerate() {
            writeln!(out, "digest {} {block} {state:016x}", op.name())?;
        }
    }
    writeln!(out, "# end digest")
}

fn table(out: &mut impl Write, threads: usize) -> io::Result<bool> {
    header(out, "table")?;
    writeln!(out, "# rcpss <i> <bits of rcpss(0x3F800000 | i << 12)>")?;
    writeln!(
        out,
        "# rsqrtss <i> <bits of rsqrtss(0x3F000000 + (i << 13))>"
    )?;
    writeln!(out, "# rules: tools/oracle/rcp_table.rs")?;
    let tables = INSTRUCTIONS.map(Instruction::table);
    for (op, values) in INSTRUCTIONS.iter().zip(&tables) {
        for (index, value) in values.iter().enumerate() {
            writeln!(out, "{} {index} {value:08x}", op.name())?;
        }
    }
    let mut valid = true;
    for (op, values) in INSTRUCTIONS.iter().zip(&tables) {
        let results = map_blocks(threads, |block| {
            let mut count = 0u64;
            let mut first = None;
            for offset in 0..BLOCK_SIZE {
                let input = block * BLOCK_SIZE + offset;
                if op.measure(input) != op.predict(input, values) {
                    count += 1;
                    first.get_or_insert(input);
                }
            }
            (count, first)
        });
        let bad: u64 = results.iter().map(|r| r.0).sum();
        write!(
            out,
            "# verified {} inputs=4294967296 mismatches={bad}",
            op.name()
        )?;
        if let Some(first) = results.iter().find_map(|r| r.1) {
            valid = false;
            write!(out, " first={first:08x}")?;
        }
        writeln!(out)?;
    }
    writeln!(out, "# end table")?;
    Ok(valid)
}

// MSVC strtoul has a 32-bit unsigned long. The original passes no end
// pointer: an absent digit yields zero and a trailing suffix is ignored.
fn number(arg: &str, base: u32) -> u32 {
    let s = arg.trim_start_matches([' ', '\t', '\n', '\r', '\x0b', '\x0c']);
    let negative = s.starts_with('-');
    let digits = s.strip_prefix(['+', '-']).unwrap_or(s);
    let (radix, digits) = if base != 0 {
        (base, digits)
    } else if let Some(hex) = digits
        .strip_prefix("0x")
        .or_else(|| digits.strip_prefix("0X"))
    {
        (16, hex)
    } else if digits.starts_with('0') {
        (8, digits)
    } else {
        (10, digits)
    };
    let mut value = 0u32;
    for digit in digits.chars().map_while(|c| c.to_digit(radix)) {
        let Some(next) = value.checked_mul(radix).and_then(|v| v.checked_add(digit)) else {
            return u32::MAX;
        };
        value = next;
    }
    if negative {
        value.wrapping_neg()
    } else {
        value
    }
}

fn run(args: &[String]) -> io::Result<ExitCode> {
    if args.first().is_some_and(|mode| mode == "dump") {
        let [_, name, first, count, file] = args else {
            return Ok(ExitCode::from(2));
        };
        let Some(op) = INSTRUCTIONS.into_iter().find(|op| op.name() == name) else {
            return Ok(ExitCode::from(2));
        };
        let first = number(first, 0);
        let count = number(count, 0);
        let mut out = BufWriter::new(File::create(file)?);
        for offset in 0..count {
            out.write_all(&op.measure(first.wrapping_add(offset)).to_le_bytes())?;
        }
        out.flush()?;
        return Ok(ExitCode::SUCCESS);
    }
    if let [mode, opts @ ..] = args {
        if !matches!(mode.as_str(), "digest" | "table") {
            eprintln!("{USAGE}");
            return Ok(ExitCode::from(2));
        }
        let mut threads = thread::available_parallelism().map_or(1, |n| n.get());
        let mut options = opts.iter();
        while let Some(option) = options.next() {
            match (option.as_str(), options.next()) {
                ("--threads", Some(count)) => threads = number(count, 10) as usize,
                _ => return Ok(ExitCode::from(2)),
            }
        }
        let mut out = BufWriter::new(io::stdout().lock());
        let success = if mode == "digest" {
            digest(&mut out, threads)?;
            true
        } else {
            table(&mut out, threads)?
        };
        out.flush()?;
        return Ok(if success {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        });
    }
    eprintln!("{USAGE}");
    Ok(ExitCode::from(2))
}

fn main() -> ExitCode {
    match run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("rcp_table: {e}");
            ExitCode::FAILURE
        }
    }
}
