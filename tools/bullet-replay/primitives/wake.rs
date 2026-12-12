// テスト用のコピーから呼び出しの前後を観測する。出力形式は旧版の I 行と O wake 行に合わせる。
#![forbid(unsafe_code)]
#[allow(dead_code)]
#[path = "rust/crates/mds-bullet/src/core/mod.rs"]
mod core;
#[path = "rust/crates/mds-bullet/tests/pure_bullet/islands.rs"]
mod islands;

use std::cell::RefCell;
use std::fmt::Write;

thread_local! {
    static RECORD: RefCell<String> = const { RefCell::new(String::new()) };
}

fn start(id: usize) {
    RECORD.with_borrow_mut(|out| writeln!(out, "I {id}").unwrap());
}

fn wake(
    phase: &str,
    index: usize,
    source: usize,
    target: usize,
    objects: &[core::islands::IslandObject],
) {
    RECORD.with_borrow_mut(|out| {
        write!(
            out,
            "O wake_{phase} {index} {source} {target} {}",
            objects.len()
        )
        .unwrap();
        for (i, o) in objects.iter().enumerate() {
            write!(
                out,
                " {} {} {} {} {} {}",
                i,
                o.activation.state as i32,
                o.island_tag,
                o.companion_id,
                o.hit_fraction.to_bits(),
                o.activation.deactivation_time.to_bits()
            )
            .unwrap();
        }
        out.push('\n');
    });
}

fn save() {
    let file = std::env::var_os("MDS_WAKE_ACTUAL").unwrap();
    RECORD.with_borrow(|out| std::fs::write(file, out).unwrap());
}
