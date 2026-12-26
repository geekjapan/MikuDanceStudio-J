//! コマンドラインの標準出力、標準エラー、終了コード。期待値は、処理をライブラリの要求に
//! 分ける前の版（`3a3f200e`）の出力。
use std::path::Path;
use std::process::Command;

const GLB: &str = "同じボーンのウェイトを 2 頂点で合算しました
SDEF 1 頂点を追加属性に保存。非対応ビューアでは線形スキニングで近似します
GLBでは材質を近似。IK、付与親、物理設定は保存されません。再生用は --bake を使用してください
";
const LOST: &str = "未対応ボーン: 全ての親
未対応ボーン: 頭
未対応ボーン: 首
未対応ボーン: 髪1
未対応ボーン: 髪2
未対応ボーン: 髪3
未対応ボーン: 髪ＩＫ
照明・影・IK切替トラックは交換対象外です
";
const BVH: &str = "BVHは同名・同一レスト骨格を前提に30fpsへ変換します\n";
const HELP: &str = "mds-interop INPUT OUTPUT [--motion FILE.vmd] [--model FILE.pmx] [--original FILE.vmd|FILE.pmx] [--scale 0.08] [--png-depth 8] [--bake FILE.pmm --end FRAME [--settle-steps COUNT | --recording FILE.timed]] [--author NAME] [--clip INDEX] [--rig fk] [--frames FIRST-LAST] [--tracks model|camera] [--position-mm MM --rotation-deg DEG] [--bone-keys MAX] [--keep-frames FIRST-LAST] [--joint-weight WEIGHT] [--joint-mm MM] [--interpolation linear|bezier]\n";

#[test]
fn the_command_line_says_what_it_said() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
    let dir = std::env::temp_dir().join(format!("mds-interop-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["morph4.pmx", "swing600.vmd"] {
        std::fs::copy(fixtures.join(name), dir.join(name)).unwrap();
    }
    // 後の行は、前の行が書いたファイルを読む。
    for (args, code, told) in [
        ("morph4.pmx a.glb", 0, GLB.to_owned()),
        ("morph4.pmx a.glb", 1, "mds-interop: 既存の出力は上書きしません\n".into()),
        (
            "a.glb back.pmx --original morph4.pmx",
            0,
            "元PMXの頂点位置のみ 0 件更新。法線・UV・材質・モーフなどの編集は反映されません\n".into(),
        ),
        (
            "a.glb new.pmx",
            0,
            "新規PMXに SDEF 1 頂点を復元。元のIK・物理・特殊材質は復元されません\n".into(),
        ),
        (
            "morph4.pmx a.bvh --motion swing600.vmd",
            0,
            format!("{LOST}bvh はカメラを収録しません\nBVHは30fpsのボーン動作のみ。モーフ、IK設定、補間曲線は保存されません\n"),
        ),
        (
            "a.bvh a.vmd --position-mm 1 --rotation-deg 1",
            0,
            format!("{BVH}ボーンキーを 1200 個から 4 個に削減。許容差は親基準の入力時刻ごとに評価\n更新ボーン 1 / 表情 0、追加キーの補間は線形\n"),
        ),
        (
            "swing600.vmd b.glb --model morph4.pmx",
            1,
            format!("{LOST}mds-interop: 平行投影のカメラは glTF 交換の対象外です\n"),
        ),
        ("swing600.vmd b.glb", 1, "mds-interop: VMDには --model が必要です\n".into()),
        (
            "a.bvh b.vmd --position-mm 1",
            1,
            "mds-interop: --position-mm と --rotation-deg は両方指定してください\n".into(),
        ),
        // 値の誤りは、その値を使う所まで進んでから伝える。
        (
            "a.bvh b.vmd --frames 9-1",
            1,
            format!("{BVH}mds-interop: 切り出す範囲が不正です（最終フレーム 599）\n"),
        ),
        ("a.glb b.vmd --clip x", 1, "mds-interop: invalid digit found in string\n".into()),
        (
            "morph4.pmx b.glb --clip 1",
            1,
            "mds-interop: この変換には --clip を指定できません\n".into(),
        ),
        ("morph4.pmx b.vrm", 1, "mds-interop: VRMには --author が必要です\n".into()),
        ("morph4.pmx", 1, format!("mds-interop: {HELP}")),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_mds-interop"))
            .args(args.split(' '))
            .current_dir(&dir)
            .output()
            .unwrap();
        let text = String::from_utf8(out.stderr).unwrap();
        assert_eq!((out.status.code(), text), (Some(code), told), "{args}");
        assert!(out.stdout.is_empty(), "{args}");
        let output = args.split(' ').nth(1).unwrap_or("");
        assert!(code == 0 || output == "a.glb" || !dir.join(output).is_file(), "{args}");
    }
    let read = |name: &str| std::fs::read(dir.join(name)).unwrap();
    assert_eq!(read("back.pmx"), read("morph4.pmx"));
    let help = Command::new(env!("CARGO_BIN_EXE_mds-interop"))
        .arg("--help")
        .output()
        .unwrap();
    assert_eq!(String::from_utf8(help.stdout).unwrap(), HELP);
    assert!(help.status.success() && help.stderr.is_empty());
    std::fs::remove_dir_all(dir).unwrap();
}
