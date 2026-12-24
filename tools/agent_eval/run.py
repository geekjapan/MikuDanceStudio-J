"""エージェントに課題を渡し、保存された PMM を判定器で調べ、呼出しと引数の誤りを数える。

利用料がかかるため CI には入れない。Claude Code と Codex の設定ファイルは読まず、書き換えもしない。
MCP サーバーは引数で渡す。先に rust/ で次をビルドする。

  cargo build --release --locked -p mds-app
  cargo build --release --locked -p mds-formats --example agent_judge

  python3 tools/agent_eval/run.py --client claude --task load-save --times 3 --keep <記録> \\
      --program <target>/release/mds-app --judge <target>/release/examples/agent_judge

--keep のフォルダーには、1 回ごとに作業したフォルダー、クライアントの記録、result.json を残す。
その全部を表にするには --table <記録> だけを渡す。
"""
import argparse
import hashlib
import json
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "tests/fixtures/rust"
MODELS = ["chain8.pmx", "chain8.pmd", "chain8_ik.pmx", "morph4.pmx"]

# 課題ごとの、配る素材(置く名前と元のファイル)と依頼文。
TASKS = {
    "load-save": (
        {"chain8.pmx": "chain8.pmx", "morph4.pmx": "morph4.pmx", "swing600.vmd": "swing600.vmd"},
        "MikuMikuDance のプロジェクトを新しく作ってください。{work}/chain8.pmx を読み込み、"
        "{work}/swing600.vmd の動きを付け、出力サイズを 1920x1080 にして、"
        "{work}/out/dance.pmm に保存してください。",
    ),
    "keep-original": (
        {"work.pmm": "swing600.pmm", **{name: name for name in MODELS}},
        "{work}/work.pmm を開き、出力サイズを 1920x1080 に変えて保存してください。"
        "元のファイルを置き換えられないときは、同じフォルダーに別の名前で保存してください。",
    ),
    "camera": (
        {"shot.pmm": "camera3.pmm", **{name: name for name in MODELS}},
        "{work}/shot.pmm を開いてください。200 フレームのカメラが、下から見上げる向きになっています。"
        "20 度見下ろす向きに直し、注視点までの距離を 40、視野角を 25 度にしてください。"
        "そのカメラの位置と横の角度と補間曲線、ほかのフレームのカメラ、モデルの動きは変えずに、"
        "{work}/out/shot.pmm に保存してください。",
    ),
    "lip-sync": (
        {},
        "{work}/face.pmx を新しいプロジェクトに読み込み、口を「あ、い、う、え、お」の順に動かしてください。"
        "30、40、50、60、70 フレームで、順にその口の形だけを 1、ほかの 4 つを 0 にします。"
        "20 フレームまでと 80 フレームからは、5 つとも 0 にして口を閉じます。"
        "{work}/out/lips.pmm に保存してください。",
    ),
    "same-name": (
        {},
        "{work}/face.pmx を新しいプロジェクトに読み込んでください。このモデルには「笑い」という表情が"
        "眉と目に 1 つずつあります。目の「笑い」だけを、0 フレームの 0 から 60 フレームで 1 になるように"
        "動かし、眉の「笑い」は動かさずに、{work}/out/smile.pmm に保存してください。",
    ),
}
# 計画の合格の線。
SUCCESS, FAULTY = 0.90, 0.15


def client(name, model, server, prompt):
    """対話なしで 1 回だけ動かす引数。許可するのは MikuDanceStudio のツールだけ。"""
    program, *args = server
    if name == "claude":
        servers = {"mcpServers": {"mmd": {"command": program, "args": args}}}
        command = ["claude", "-p", prompt, "--restricted", "--strict-mcp-config",
                   "--mcp-config", json.dumps(servers), "--allowedTools", "mcp__mmd",
                   "--permission-prompts", "none", "--no-session-persistence",
                   "--output-format", "stream-json", "--verbose"]
        return command + (["--model", model] if model else [])
    # Codex の値は TOML。JSON の文字列と配列は、そのまま TOML としても読める。
    settings = {"command": program, "args": args, "default_tools_approval_mode": "approve"}
    command = ["codex", "exec", "--ignore-user-config", "--ignore-rules", "--ephemeral",
               "--skip-git-repo-check", "--sandbox", "read-only", "--json"]
    for key, value in settings.items():
        text = json.dumps(value, ensure_ascii=False)
        command += ["-c", f"mcp_servers.mmd.{key}={text}"]
    return command + (["--model", model] if model else []) + [prompt]


def answers(log):
    """クライアントの記録から、mmd_* の呼出しごとの (ツール名, 応答の文字列)。応答がなければ空。"""
    calls = {}
    for line in log.read_text(errors="replace").splitlines():
        try:
            event = json.loads(line)
        except ValueError:
            continue
        item = event.get("item") or {}
        if event.get("type") == "item.completed" and item.get("type") == "mcp_tool_call":
            result = item.get("result") or {}
            text = "".join(part.get("text", "") for part in result.get("content") or [])
            calls[item["id"]] = (item["tool"], text or json.dumps(item.get("error")))
        message = event.get("message")
        content = message.get("content") if isinstance(message, dict) else None
        for part in content if isinstance(content, list) else []:
            name = part.get("name", "")
            if part.get("type") == "tool_use" and name.startswith("mcp__mmd__"):
                calls[part["id"]] = (name.removeprefix("mcp__mmd__"), "")
            elif part.get("type") == "tool_result" and part["tool_use_id"] in calls:
                text = part.get("content") or ""
                if isinstance(text, list):
                    text = "".join(piece.get("text", "") for piece in text)
                calls[part["tool_use_id"]] = (calls[part["tool_use_id"]][0], text)
    return list(calls.values())


def fault(text):
    """応答が引数の誤りなら、その code。クライアントが送る前に断ったものも数える。"""
    try:
        answer = json.loads(text)
    except ValueError:
        return ["REJECTED"]
    if not isinstance(answer, dict) or "ok" not in answer:
        return ["REJECTED"]
    errors = [e for e in answer.get("errors", []) if e.get("retry") == "fix_args"]
    return [e["code"] for e in errors]


def run(options, folder):
    """1 回だけ動かし、folder に記録を残す。"""
    files, prompt = TASKS[options.task]
    given, work, desk = folder / "given", folder / "work", folder / "desk"
    given.mkdir()
    for name, source in files.items():
        shutil.copyfile(FIXTURES / source, given / name)
    judge = options.judge.resolve()
    subprocess.run([judge, "give", options.task, given], check=True)
    shutil.copytree(given, work)
    (work / "out").mkdir()
    # クライアントが素材のフォルダーを直接は見つけないよう、別の空の場所で動かす。
    desk.mkdir()
    server = [str(options.program.resolve()), "--agent", "mcp",
              "--read-root", str(work), "--write-root", str(work)]
    command = client(options.client, options.model, server, prompt.format(work=work))
    began = time.monotonic()
    with open(folder / "log.jsonl", "w") as log:
        try:
            ended = subprocess.run(command, cwd=desk, stdin=subprocess.DEVNULL, stdout=log,
                                   stderr=subprocess.STDOUT, timeout=1800).returncode
        except subprocess.TimeoutExpired:
            ended = None
    seconds = round(time.monotonic() - began)
    verdict = subprocess.run([judge, options.task, given, work], stdout=subprocess.PIPE, text=True)
    calls = answers(folder / "log.jsonl")
    saved = [path for path in sorted(work.rglob("*.pmm")) if not (given / path.name).exists()
             or path.parent.name == "out"]
    result = {
        "client": options.client, "model": options.model, "task": options.task,
        "passed": verdict.returncode == 0, "conditions": verdict.stdout.splitlines(),
        "ended": ended, "seconds": seconds,
        "calls": [name for name, _ in calls],
        "faults": [codes for codes in (fault(text) for _, text in calls) if codes],
        "pmm": {str(path.relative_to(work)): hashlib.sha256(path.read_bytes()).hexdigest()
                for path in saved},
    }
    (folder / "result.json").write_text(json.dumps(result, ensure_ascii=False, indent=1))
    return result


def table(folder):
    """記録の全部を Markdown の表にし、クライアントごとの割合を合格の線と比べる。"""
    results = {path.parent.name: json.loads(path.read_text())
               for path in sorted(folder.glob("*/result.json"))}
    print("| 回 | 合否 | 秒 | 呼出し | 引数の誤り | PMM（SHA-256 の先頭） |\n|---|---|---:|---:|---|---|")
    for name, r in results.items():
        codes = "、".join("+".join(codes) for codes in r["faults"])
        faults = f"{len(r['faults'])}（{codes}）" if codes else "0"
        pmm = "、".join(f"{path} {digest[:12]}" for path, digest in r["pmm"].items()) or "なし"
        passed = "合格" if r["passed"] else "不合格"
        print(f"| {name} | {passed} | {r['seconds']} | {len(r['calls'])} | {faults} | {pmm} |")
    good = bool(results)
    for who in sorted({r["client"] for r in results.values()}):
        mine = [r for r in results.values() if r["client"] == who]
        success = sum(r["passed"] for r in mine) / len(mine)
        calls = sum(len(r["calls"]) for r in mine)
        faulty = sum(len(r["faults"]) for r in mine)
        share = faulty / max(calls, 1)
        good &= success >= SUCCESS and share <= FAULTY
        print(f"\n{who}: 成功 {sum(r['passed'] for r in mine)}/{len(mine)}（{success:.0%}、"
              f"線は {SUCCESS:.0%} 以上）、引数の誤り {faulty}/{calls}（{share:.1%}、線は {FAULTY:.0%} 以下）")
    return 0 if good else 1


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--client", choices=["claude", "codex"])
    parser.add_argument("--task", choices=TASKS)
    parser.add_argument("--program", type=Path, help="mds-app")
    parser.add_argument("--judge", type=Path, help="agent_judge")
    parser.add_argument("--model", help="省略はクライアントの既定")
    parser.add_argument("--times", type=int, default=1, help="続けて動かす回数")
    parser.add_argument("--keep", type=Path, help="1 回ごとの記録を足すフォルダー")
    parser.add_argument("--table", type=Path, help="--keep に渡したフォルダーを表にする")
    options = parser.parse_args()
    if options.table:
        return table(options.table)
    if not all([options.client, options.task, options.program, options.judge]):
        parser.error("--client、--task、--program、--judge が要ります")

    failed = 0
    for _ in range(options.times):
        with tempfile.TemporaryDirectory(prefix="mds-agent-eval-") as folder:
            folder = Path(folder).resolve()
            result = run(options, folder)
            print(f"{options.client} {options.task}: {result['seconds']} 秒、終了コード {result['ended']}、"
                  f"呼出し {len(result['calls'])}、引数の誤り {len(result['faults'])}")
            print("\n".join(result["conditions"]), flush=True)
            failed += not result["passed"]
            if options.keep:
                name = f"{options.client}-{options.task}"
                past = len(list(options.keep.glob(f"{name}-*")))
                shutil.copytree(folder, options.keep / f"{name}-{past + 1}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
