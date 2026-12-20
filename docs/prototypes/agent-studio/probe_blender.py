"""合成カメラを Blender で保存・再読込し、比較試写の各フレームの安全枠を測る。"""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory

from check_example import check, context, controls, example, root


def inputs():
    check(example)
    start, end = example["frame_range"]
    data = {k: context[k] for k in ["camera", "measurement", "fps", "frame_range"]}
    data["sizes"] = example["preview"]["sizes"]
    data["variants"] = []
    for candidate in example["variants"]:
        frames = []
        for f in range(start - 1, end + 1):
            distance, glow = controls(candidate, f)
            frames.append([f, context["camera"]["distance_m"] * distance, glow])
        data["variants"].append({"id": candidate["id"], "samples": frames})
    return data


def run(blender):
    app = shutil.which(blender)
    if not app:
        raise SystemExit("Blender を検出できません。--blender で実行ファイルを指定してください")
    data = inputs()
    with TemporaryDirectory(prefix="mds-probe-") as folder:
        temp = Path(folder)
        payload = json.dumps(data, ensure_ascii=True, sort_keys=True, allow_nan=False)
        (temp / "input.json").write_text(payload, encoding="utf-8")
        subprocess.run([
            str(Path(app).resolve()), "-b", "--factory-startup", "--disable-autoexec",
            "--python-exit-code", "1", "-P", str(root / "camera_probe_worker.py"),
        ], cwd=temp, check=True, timeout=120)
        result = json.loads((temp / "report.json").read_text(encoding="utf-8"))
        result["input_sha256"] = hashlib.sha256(payload.encode()).hexdigest()
    print(json.dumps(result, ensure_ascii=False, indent=2))
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blender", default="blender", help="Blender 4.5 の実行ファイル")
    parser.add_argument("--save", type=Path, help="新規作成する JSON 報告書")
    args = parser.parse_args()
    report = run(args.blender)
    if args.save:
        with args.save.open("x", encoding="utf-8") as stream:
            json.dump(report, stream, ensure_ascii=False, indent=2)
            stream.write("\n")
