"""固定版のカメラ比較ログを、テストの順序に依存しない 2 ファイルにまとめる。"""

from pathlib import Path
import sys


def collect(logs, dest):
    cases = {}
    inputs = list(logs.glob("*.input.txt"))
    if len(inputs) != 74:
        raise ValueError(f"カメラの入力は 74 件必要です。取得数 {len(inputs)}")
    for path in inputs:
        words = path.read_text().split()
        out = path.with_name(path.name.replace(".input.", ".output.")).read_text().split()
        if len(out) != 25:
            raise ValueError(f"カメラの出力数が不正です {path}")
        key = (" ".join(words[:14]), " ".join(words[14:]))
        result = " ".join(out)
        if cases.setdefault(key, result) != result:
            raise ValueError(f"同じ入力に対する出力が異なります {path}")
    models = sorted({model for _, model in cases})
    rows = [
        f"{models.index(model)} {camera}\t{out}"
        for (camera, model), out in sorted(cases.items())
    ]
    dest.mkdir(parents=True, exist_ok=True)
    for name, lines in [("models.txt", models), ("cases.tsv", rows)]:
        (dest / name).write_text("\n".join(lines) + "\n", encoding="ascii", newline="\n")


if __name__ == "__main__":
    collect(Path(sys.argv[1]), Path(sys.argv[2]))
