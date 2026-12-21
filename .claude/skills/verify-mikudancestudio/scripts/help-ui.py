#!/usr/bin/env python3
"""mds-app の X11 ウィンドウを検査し、Help メニューの表示言語を往復する。"""
import argparse
import csv
import hashlib
import io
import os
from pathlib import Path
import subprocess
import tempfile
import time


def output(*args, data=None):
    return subprocess.run(args, input=data, stdout=subprocess.PIPE, check=True, timeout=15).stdout


def window_for(pid, exe):
    if not Path(f"/proc/{pid}/exe").samefile(exe):
        raise RuntimeError(f"実行ファイルが異なります。PID {pid}")
    ids = output("xdotool", "search", "--all", "--onlyvisible", "--pid", str(pid),
                 "--name", "^MikuDanceStudio$").decode().splitlines()
    if len(ids) != 1 or output("xdotool", "getwindowpid", ids[0]).decode().strip() != str(pid):
        raise RuntimeError(f"対象ウィンドウを特定できません。PID {pid} の候補 {ids}")
    return ids[0]


def words(png, region, page_mode):
    x, y, width, height = region
    crop = output("convert", "png:-", "-crop", f"{width}x{height}+{x}+{y}",
                  "+repage", "-resize", "300%", "png:-", data=png)
    tsv = output("tesseract", "stdin", "stdout", "-l", "eng", "--psm", str(page_mode),
                 "tsv", data=crop).decode()
    return [r for r in csv.DictReader(io.StringIO(tsv), delimiter="\t", quoting=csv.QUOTE_NONE)
            if r["level"] == "5" and r["text"]]


def point(rows, label, region):
    tokens = label.split()
    for i in range(len(rows) - len(tokens) + 1):
        group = rows[i:i + len(tokens)]
        line = ("block_num", "par_num", "line_num")
        if [r["text"] for r in group] == tokens and all(group[0][k] == group[-1][k] for k in line):
            first = group[0]
            return (region[0] + (int(first["left"]) + int(first["width"]) // 2) // 3,
                    region[1] + (int(first["top"]) + int(first["height"]) // 2) // 3)
    return None


def inspect_ui(pid, exe, region, choices, mode, evidence=None):
    deadline = time.monotonic() + 30
    png = None
    while True:
        try:
            wid = window_for(pid, exe)
            png = output("import", "-window", wid, "png:-")
            rows = words(png, region, mode)
            matches = []
            for labels in choices:
                points = [point(rows, label, region) for label in labels]
                if all(points):
                    matches.append((labels, points))
            if len(matches) == 1:
                labels, points = matches[0]
                if evidence:
                    evidence.write_bytes(png)
                print(f"PID={pid} XID={wid} で {', '.join(labels)} を確認", flush=True)
                return wid, labels, points
        except subprocess.CalledProcessError:
            pass
        if time.monotonic() >= deadline:
            if evidence and png:
                evidence.write_bytes(png)
            raise RuntimeError(f"表示を特定できません。候補 {choices} (PID={pid})")
        time.sleep(0.25)


TOP = (0, 0, 1000, 25)
JAPANESE = ("English Mode",)
ENGLISH = ("Japanese Mode", "About")


def doctor(pid, exe, evidence=None):
    print(f"exe={exe} sha256={hashlib.sha256(exe.read_bytes()).hexdigest()}", flush=True)
    wid, _, points = inspect_ui(pid, exe, TOP, [("File", "Help", "MMEffect")], 7, evidence)
    return wid, points[1]


def click(wid, label, position):
    print(f"{label} をクリック XID={wid} x={position[0]} y={position[1]}", flush=True)
    output("xdotool", "mousemove", "--window", wid, *map(str, position), "click", "1")


def language(exe, folder):
    folder.mkdir(parents=True, exist_ok=False)
    with tempfile.TemporaryDirectory(prefix="mds-ui-") as scratch, (folder / "app.log").open("w") as log:
        env = os.environ.copy()
        for key in ("WAYLAND_DISPLAY", "MDS_APP_SCREENSHOT", "MDS_APP_SAVE_AS"):
            env.pop(key, None)
        env.update(HOME=scratch, XDG_RUNTIME_DIR=scratch, XDG_CONFIG_HOME=scratch,
                   XDG_CACHE_HOME=scratch, XDG_DATA_HOME=scratch, XDG_STATE_HOME=scratch)
        app = subprocess.Popen([exe], env=env, cwd=scratch, stdout=log, stderr=log)
        try:
            wid, help_pos = doctor(app.pid, exe, folder / "01-ready.png")
            menu = (max(0, help_pos[0] - 28), 0, 235, 210)
            # Data/mmconfig.ini やロケールにかかわらず、最初に観測した表示に戻す。
            choices = [JAPANESE, ENGLISH]
            for name in ("02-initial", "03-switched", "04-restored"):
                click(wid, "Help", help_pos)
                wid, labels, points = inspect_ui(app.pid, exe, menu, choices, 6, folder / f"{name}.png")
                if name != "04-restored":
                    choices = [ENGLISH if labels == JAPANESE else JAPANESE]
                    click(wid, labels[0], points[0])
                    # メニューが閉じるフレームを挟んでから次のクリックを送る。
                    time.sleep(0.35)
            projects = [p for p in Path(scratch).rglob("*") if p.suffix.lower() in (".pmm", ".emm")]
            if projects:
                raise RuntimeError(f"言語切替中にプロジェクトが作成されました。{projects}")
            print("作業領域の PMM・EMM は 0 件です。", flush=True)
        finally:
            app.terminate()
            try:
                app.wait(5)
            except subprocess.TimeoutExpired:
                app.kill()
                app.wait()
    print("検証プロセスを終了し、一時ディレクトリを削除した。", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="action", required=True)
    for name in ("doctor", "language"):
        cmd = sub.add_parser(name)
        cmd.add_argument("exe", type=Path)
        if name == "doctor":
            cmd.add_argument("pid", type=int)
        else:
            cmd.add_argument("output_dir", type=Path)
    args = parser.parse_args()
    os.environ["OMP_THREAD_LIMIT"] = "1"
    try:
        binary = args.exe.resolve(strict=True)
        if args.action == "doctor":
            doctor(args.pid, binary)
        else:
            language(binary, args.output_dir.resolve())
    except (OSError, RuntimeError, subprocess.SubprocessError) as error:
        parser.exit(1, f"画面の検証を中止しました。{error}\n")
