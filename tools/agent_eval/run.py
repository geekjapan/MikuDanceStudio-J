"""エージェントに課題を 1 つ渡し、保存された PMM を判定器で調べる。

利用料がかかるため CI には入れない。Claude Code と Codex の設定ファイルは読まず、書き換えもしない。
MCP サーバーは引数で渡す。先に rust/ で次をビルドする。

  cargo build --release --locked -p mds-app
  cargo build --release --locked -p mds-formats --example agent_judge

  python3 tools/agent_eval/run.py --client claude --task load-save \\
      --program <target>/release/mds-app --judge <target>/release/examples/agent_judge
"""
import argparse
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
}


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


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--client", required=True, choices=["claude", "codex"])
    parser.add_argument("--task", required=True, choices=TASKS)
    parser.add_argument("--program", required=True, type=Path, help="mds-app")
    parser.add_argument("--judge", required=True, type=Path, help="agent_judge")
    parser.add_argument("--model", help="省略はクライアントの既定")
    parser.add_argument("--keep", type=Path, help="作業したフォルダーと記録を残す、まだないフォルダー")
    options = parser.parse_args()

    files, prompt = TASKS[options.task]
    with tempfile.TemporaryDirectory(prefix="mds-agent-eval-") as folder:
        folder = Path(folder).resolve()
        given, work, desk = folder / "given", folder / "work", folder / "desk"
        for place in (given, work):
            place.mkdir()
            for name, source in files.items():
                shutil.copyfile(FIXTURES / source, place / name)
        (work / "out").mkdir()
        # クライアントが素材のフォルダーを直接は見つけないよう、別の空の場所で動かす。
        desk.mkdir()
        server = [str(options.program.resolve()), "--agent", "mcp",
                  "--read-root", str(work), "--write-root", str(work)]
        command = client(options.client, options.model, server, prompt.format(work=work))
        began = time.monotonic()
        with open(folder / "log.jsonl", "w") as log:
            ended = subprocess.run(command, cwd=desk, stdin=subprocess.DEVNULL, stdout=log,
                                   stderr=subprocess.STDOUT, timeout=1800)
        print(f"{options.client} {options.task}: {time.monotonic() - began:.0f} 秒、"
              f"終了コード {ended.returncode}", flush=True)
        verdict = subprocess.run([options.judge.resolve(), options.task, given, work])
        if options.keep:
            shutil.copytree(folder, options.keep)
    return verdict.returncode


if __name__ == "__main__":
    sys.exit(main())
