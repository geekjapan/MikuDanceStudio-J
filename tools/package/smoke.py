"""展開した Rust アプリから PMM、MME、メッシュ、PNG の入出力を検査する。"""
import argparse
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
import compare
import release


FIXTURES = ROOT / "tests/fixtures/rust"


def prepare(directory):
    for folder in ("scene", "mme", "out"):
        (directory / folder).mkdir()
    for name in ("swing600.pmm", "swing600-golden.pmm", "chain8.pmd", "chain8.pmx",
                 "chain8_ik.pmx", "morph4.pmx", "accessory/cube.x", "accessory/cube_bin.x"):
        shutil.copyfile(FIXTURES / name, directory / "scene" / Path(name).name)
    for name in ("mmegold/anime.pmm", "mmegold/anime.fx", "chain8.pmx", "morph4.pmx"):
        shutil.copyfile(FIXTURES / name, directory / "mme" / Path(name).name)
    shutil.copyfile(ROOT / "rust/crates/mds-mmert/tests/data/blink.gif", directory / "mme/blink.gif")
    mapping = (FIXTURES / "mmegold/anime.emm").read_bytes()
    mapping, count = re.subn(rb"(?m)^Pmd0 = [^\r\n]*anime\.fx(?=\r?$)", b"Pmd0 = anime.fx", mapping)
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


def render(exe, directory, allow_no_adapter):
    frames = ("0", "150", "300", "599")
    err = run(exe, directory, "--frame-dump", "scene/swing600-golden.pmm", "out", *frames,
              allow_no_adapter=allow_no_adapter)
    if err is None:
        return
    subprocess.run([sys.executable, "-I", str(Path(__file__).with_name("compare.py")),
                    str(directory / "out"), str(FIXTURES / "golden"), "swing600-golden", *frames],
                   timeout=120, check=True)
    run(exe, directory, "--mds-frame-dump", "mme/anime.pmm", "out", "0", "3")
    for frame in (0, 3):
        compare.read_png(directory / f"out/anime-{frame}.png")
    print("OK MME の PNG 出力")


def editor(exe, directory):
    run(exe, directory, "scene/swing600.pmm", gui=True)
    compare.read_png(directory / "out/window.png", size=(1280, 720))
    run(exe, directory, "--mds-trace", "scene/saved.pmm", "out/saved.trace", "600")
    require_equal(directory / "out/saved.trace", FIXTURES / "l2/swing600-600.trace")
    print("OK GUI で再生と保存、再読込後の 600 フレーム")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--target", required=True, choices=release.TARGETS)
    parser.add_argument("--tag")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--allow-no-adapter", action="store_true")
    mode.add_argument("--gui", action="store_true", help="1280×720 のウィンドウで再生・保存と再読込を検査")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="mds-package-") as tmp:
        directory = Path(tmp).resolve()
        exe = release.unpack(args.archive, args.target, directory / "app", args.tag)
        print(f"OK {args.archive.name} SHA-256、文書、ライブラリ、CPU 種別")
        prepare(directory)
        diagnostics(exe, args.target, directory)
        render(exe, directory, args.allow_no_adapter)
        if args.gui:
            editor(exe, directory)


if __name__ == "__main__":
    main()
