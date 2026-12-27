"""展開した Rust アプリで、PMM、MME、メッシュ、PNG の入出力と、AI エージェント向けの文書の例を検査する。"""
import argparse
import hashlib
import math
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import agent_examples
import compare
import release


FIXTURES = ROOT / "tests/fixtures/rust"


def prepare(directory):
    for folder in ("scene", "mme", "out"):
        (directory / folder).mkdir()
    for name in ("swing600.pmm", "swing600-golden.pmm", "chain8.pmd", "chain8.pmx", "chain8_ik.pmx",
                 "morph4.pmx", "accessory/cube.x", "accessory/cube_bin.x", "golden2/groundshadow.pmm",
                 "golden2/selfshadow.pmm", "golden2/shadow_floor.x"):
        shutil.copyfile(FIXTURES / name, directory / "scene" / Path(name).name)
    for name in ("mmegold/anime.pmm", "mmegold/anime.fx", "chain8.pmx", "morph4.pmx"):
        shutil.copyfile(FIXTURES / name, directory / "mme" / Path(name).name)
    shutil.copyfile(ROOT / "rust/crates/mds-mmert/tests/data/blink.gif", directory / "mme/blink.gif")
    mapping = (FIXTURES / "mmegold/anime.emm").read_bytes()
    # 旧診断は実行ファイルの隣、通常の描画は PMM の隣から相対名を探す。
    # 両方に同じ FX を指定する。置換中に Windows の区切りを展開しない。
    effect = str((directory / "mme/anime.fx").resolve()).encode("cp932")
    mapping, count = re.subn(rb"(?m)^Pmd0 = [^\r\n]*anime\.fx(?=\r?$)",
                             lambda _: b"Pmd0 = " + effect, mapping)
    if count != 1:
        raise ValueError("MME fixture no longer selects anime.fx")
    (directory / "mme/anime.emm").write_bytes(mapping)


def run(exe, directory, *args, expected=0, allow_no_adapter=False, gui=False):
    env = os.environ.copy()
    for key in ("MDS_VKD3D_LIB", "MDS_FRAME_DUMP_PICTURE_VIEWPORT", "MDS_APP_SCREENSHOT", "MDS_APP_SAVE_AS"):
        env.pop(key, None)
    if gui:
        env.update(MDS_APP_SCREENSHOT="out/window.png", MDS_APP_SAVE_AS="scene/saved.pmm")
    print(f"{exe.name} {' '.join(args)}", flush=True)
    result = subprocess.run([exe, *args], cwd=directory, env=env, capture_output=True,
                            timeout=300, text=True, encoding="utf-8", errors="replace")
    if allow_no_adapter and result.returncode == 1 and result.stderr.strip() == "mds-app: no wgpu adapter":
        print("SKIP: no wgpu adapter. PNG 出力は未検証です。")
        return None
    if result.returncode != expected:
        raise RuntimeError(f"exit {result.returncode}, expected {expected}\n{result.stdout}\n{result.stderr}")
    return result.stderr


def require_equal(output, reference):
    if output.read_bytes() != reference.read_bytes().replace(b"\r\n", b"\n"):
        raise ValueError(f"{output.name} differs from {reference.name}")
    print(f"OK {output.name} ({output.stat().st_size} bytes)")


def diagnostics(exe, target, directory):
    trace = directory / "out/scene.trace"
    run(exe, directory, "--mds-trace", "scene/swing600.pmm", "out/scene.trace", "600")
    require_equal(trace, FIXTURES / "l2/swing600-600.trace")
    before = trace.read_bytes()
    run(exe, directory, "--mds-trace", "scene/swing600.pmm", "out/scene.trace", "0", expected=1)
    if trace.read_bytes() != before:
        raise ValueError("Invalid frame count overwrote the existing trace")
    run(exe, directory, "--mds-mesh-dump", "scene/swing600.pmm", "out",
        "scene/cube.x", "scene/cube_bin.x")
    for name in ("cube.x.txt", "cube_bin.x.txt"):
        require_equal(directory / "out" / name, FIXTURES / "accessory/dump" / name)

    mme_args = ("--mds-trace", "mme/anime.pmm", "out/mme.trace", "2")
    run(exe, directory, *mme_args)
    trace = directory / "out/mme.trace"
    before = trace.read_bytes()
    if not before.startswith(b"mds-trace 1 L2\n0 bone ") or b"\n1 bone " not in before:
        raise ValueError("Incomplete MME trace")
    library = exe.with_name(release.TARGETS[target].library)
    hidden = library.with_name(library.name + ".disabled")
    library.rename(hidden)
    try:
        err = run(exe, directory, *mme_args, expected=1)
        if "vkd3d-shader" not in err or trace.read_bytes() != before:
            raise ValueError(f"Unexpected response without the packaged shader library: {err}")
    finally:
        hidden.rename(library)
    print("OK MME ライブラリの読み込みと欠落時の出力保護")


def script(exe, directory):
    target = directory / "edited"
    target.mkdir()
    (directory / "invalid.txt").write_text("save pmm early.pmm\nunknown op\n", encoding="utf-8")
    run(exe, directory, "--mds-script", "invalid.txt", "edited", expected=1)
    if any(target.iterdir()):
        raise ValueError("A syntax error must prevent earlier saves")
    # 相対入力は実行ファイルの隣に置く。出力場所と作業ディレクトリは別にする。
    for name in ("camera3.pmm", "chain8.pmd", "chain8.pmx", "chain8_ik.pmx", "morph4.pmx"):
        shutil.copyfile(FIXTURES / name, exe.parent / name)
    source = FIXTURES / "script2"
    shutil.copyfile(source / "multiply-camera.txt", directory / "edit.txt")
    run(exe, directory, "--mds-script", "edit.txt", "edited")
    reference = source / "expected/multiply-camera"
    if {p.name for p in target.iterdir()} != {p.name for p in reference.iterdir()}:
        raise ValueError("Unexpected files from --mds-script")
    rows = (reference / "manifest.tsv").read_text(encoding="utf-8").splitlines()
    manifest = [rows[0]]
    for row in rows[1:]:
        step, name, digest = row.split("\t")
        expected = (reference / name).read_bytes()
        if hashlib.sha256(expected).hexdigest() != digest:
            raise ValueError(f"Invalid reference hash: {name}")
        if name.endswith(".emm"):
            # 自動生成された EMM は、Windows の採取環境の絶対パスだけを置換する。
            original = rb"C:\mds\w2-script2\repo\out\ci\build\Release" + b"\\"
            expected = expected.replace(original, (str(exe.parent) + os.sep).encode("cp932", errors="xmlcharrefreplace"))
        data = (target / name).read_bytes()
        if data != expected:
            raise ValueError(f"Unexpected script output: {name}")
        manifest.append(f"{step}\t{name}\t{hashlib.sha256(data).hexdigest()}")
    if (target / "manifest.tsv").read_bytes() != ("\n".join(manifest) + "\n").encode():
        raise ValueError("Unexpected script manifest")
    print("OK スクリプト編集の PMM、EMM、VMD と manifest.tsv")


def render(exe, directory, allow_no_adapter):
    frames = ("0", "150", "300", "599")
    err = run(exe, directory, "--frame-dump", "scene/swing600-golden.pmm", "out", *frames,
              allow_no_adapter=allow_no_adapter)
    if err is None:
        return False
    subprocess.run([sys.executable, "-I", str(Path(__file__).with_name("compare.py")),
                    str(directory / "out"), str(FIXTURES / "golden"), "swing600-golden", *frames],
                   timeout=120, check=True)
    run(exe, directory, "--mds-frame-dump", "mme/anime.pmm", "out", "0", "3")
    for frame in (0, 3):
        compare.read_png(directory / f"out/anime-{frame}.png")
    print("OK MME の PNG 出力")
    run(exe, directory, "--mds-msaa-probe", "scene/swing600.pmm", "out/msaa.txt")
    require_equal(directory / "out/msaa.txt", FIXTURES / "golden2/msaa.txt")
    for probe in ("edge", "ground"):
        name = f"groundshadow.{probe}.txt"
        run(exe, directory, f"--mds-{probe}-probe", "scene/groundshadow.pmm", f"out/{name}", "0", "30")
        require_equal(directory / "out" / name, FIXTURES / "golden2" / name)
    run(exe, directory, "--mds-frame-dump-4096", "scene/selfshadow.pmm", "out", "0", "30")
    for frame in (0, 30):
        compare.read_png(directory / f"out/selfshadow-{frame}.png")
    err = run(exe, directory, "--mds-frame-dump-4096", "scene/groundshadow.pmm", "out", "0", "30", expected=1)
    if "4096" not in err or (directory / "out/groundshadow-30.png").exists():
        raise ValueError("Expected a stop after the first frame without a self-shadow map")
    compare.read_png(directory / "out/groundshadow-0.png")
    print("OK 4096 のセルフシャドウと影マップ未作成時の出力順")
    return True


def agent(exe, directory, adapter, window):
    folder = directory / "agent"
    folder.mkdir()
    material = {"miku.pmx": FIXTURES / "chain8.pmx", "chain.png": FIXTURES / "mmegold/control-0.png",
                "dance.vmd": FIXTURES / "script2/expected/scalerange/scaled-chain8.vmd"}
    agent_examples.Examples(exe, folder, material).run(adapter, window)


def editor(exe, directory):
    log = run(exe, directory, "scene/swing600.pmm", gui=True)
    scales = re.findall(r"^mds-app: screenshot scale (.*)$", log, re.MULTILINE)
    scale = float(scales[0]) if len(scales) == 1 else 0
    if not math.isfinite(scale) or scale <= 0:
        raise ValueError(f"Invalid screenshot scale: {scales}")
    size = (round(1280 * scale), round(720 * scale))
    compare.read_png(directory / "out/window.png", size=size)
    run(exe, directory, "--mds-trace", "scene/saved.pmm", "out/saved.trace", "600")
    require_equal(directory / "out/saved.trace", FIXTURES / "l2/swing600-600.trace")
    print(f"OK GUI で再生と保存（倍率 {scale:g}、{size[0]}×{size[1]}）、再読込後の 600 フレーム")


def main():
    # Windows の CI では、パイプに接続した標準出力が CP1252 になる。
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--target", required=True, choices=release.TARGETS)
    parser.add_argument("--tag")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--allow-no-adapter", action="store_true")
    mode.add_argument("--gui", action="store_true", help="1280×720 のウィンドウで再生・保存と再読込、エージェントの接続を検査")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="mds-package-") as tmp:
        directory = Path(tmp).resolve()
        exe = release.unpack(args.archive, args.target, directory / "app", args.tag)
        print(f"OK {args.archive.name} SHA-256、文書、ライブラリ、CPU 種別")
        prepare(directory)
        diagnostics(exe, args.target, directory)
        adapter = render(exe, directory, args.allow_no_adapter)
        agent(exe, directory, adapter, args.gui)
        if args.gui:
            editor(exe, directory)
        script(exe, directory)


if __name__ == "__main__":
    main()
