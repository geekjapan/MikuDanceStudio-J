//! RM-3 のホスト版と Windows 版で同じブロック範囲と出力順を使う。
use std::ops::Range;
use std::thread;
use std::time::Instant;

#[path = "cli_number.rs"]
mod cli_number;
use cli_number::number;

#[path = "../../rust/crates/mds-crtmath/src/digest.rs"]
mod digest;
pub use digest::Func;
use digest::{block_digest, BLOCK_COUNT, BLOCK_SIZE};

pub struct Options {
    blocks: Range<u32>,
    threads: usize,
    only: Option<String>,
    pub no_fma3: bool,
}

impl Options {
    pub fn parse(mut args: impl Iterator<Item = String>, crt: bool) -> Option<Self> {
        let mut opts = Self {
            blocks: 0..BLOCK_COUNT,
            threads: thread::available_parallelism().map_or(1, usize::from),
            only: None,
            no_fma3: false,
        };
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--func" => opts.only = Some(args.next()?),
                "--blocks" => opts.blocks = number(&args.next()?, 10)..number(&args.next()?, 10),
                "--threads" => opts.threads = number(&args.next()?, 10) as usize,
                "--no-fma3" if crt => opts.no_fma3 = true,
                _ => return None,
            }
        }
        (!opts.blocks.is_empty() && opts.blocks.end <= BLOCK_COUNT).then_some(opts)
    }

    pub fn header(&self) -> String {
        format!("blocks={:?} block_size={BLOCK_SIZE}", self.blocks)
    }

    pub fn print(&self, functions: [(&str, Func); 10], timing: bool) {
        let count = self.blocks.len();
        let chunk = count.div_ceil(self.threads.clamp(1, count));
        for (name, f) in functions {
            if self
                .only
                .as_ref()
                .is_some_and(|list| !list.split(',').any(|s| s == name))
            {
                continue;
            }
            let start = Instant::now();
            let mut digests = vec![0; count];
            thread::scope(|scope| {
                for (i, dest) in digests.chunks_mut(chunk).enumerate() {
                    let first = self.blocks.start + (i * chunk) as u32;
                    scope.spawn(move || {
                        for (block, result) in (first..).zip(dest) {
                            *result = block_digest(f, block);
                        }
                    });
                }
            });
            for (block, digest) in self.blocks.clone().zip(digests) {
                println!("digest {name} {block} {digest:016x}");
            }
            if timing {
                eprintln!(
                    "# {name} {count} blocks, {} threads, {:.1} s",
                    self.threads,
                    start.elapsed().as_secs_f64()
                );
            }
        }
    }
}
