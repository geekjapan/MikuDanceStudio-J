//! D3DBC の定数表を診断出力する際に、各バイトを符号なしの値として扱う。
mod common;

use mds_shader::vkd3d::Target;
use std::{env, process::Command};

#[test]
fn ctab_logs_each_byte_with_two_hex_digits() {
    // vkd3d はログ設定を最初の呼び出しで保持するため、別プロセスで採取する。
    const CHILD: &str = "MDS_TEST_CTAB_TRACE";
    if env::var_os(CHILD).is_some() {
        let source = "uniform float4 color = float4(1.0, 1.25, 1.5, 1.75);
                      float4 main() : COLOR0 { return color; }";
        let vk = common::vkd3d();
        vk.compile_hlsl(source, "color.hlsl", "ps_3_0", "main", Target::D3dAsm)
            .unwrap();
        return;
    }

    let child = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "ctab_logs_each_byte_with_two_hex_digits",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .env("VKD3D_SHADER_DEBUG", "trace")
        .env("LC_ALL", "C")
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&child.stderr);
    assert!(child.status.success(), "{}\n{log}", child.status);
    let ctab = log
        .lines()
        .find(|s| s.contains("shader_sm1_read_comment") && s.contains("CTAB"))
        .expect("CTAB の診断出力なし");
    // 4 個の float のリトルエンディアン表現。0x3f は印字可能なので '?' になる。
    assert!(
        ctab.contains(r"\00\00\80?\00\00\a0?\00\00\c0?\00\00\e0?"),
        "{ctab}"
    );
}
