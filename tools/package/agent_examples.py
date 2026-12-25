"""同梱の AGENT_API.md にある例を、展開したアプリでそのまま実行する。

置き換えるのは、文書が使う 2 つのフォルダー（アプリと作品）だけ。
"""
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import threading
import time

MCP_SECONDS = 300

FENCE = re.compile(r"^```(\w+)(?: ([\w-]+))?\n(.*?)^```$", re.M | re.S)


def blocks(document):
    """コードの (言語, 条件, 直前の文にあるツールの名前, 中身)。"""
    at = 0
    for fence in FENCE.finditer(document):
        tools = re.findall(r"mmd_\w+", document[at:fence.start()])
        at = fence.end()
        yield fence[1], fence[2], tools[-1] if tools else None, fence[3]


class Examples:
    def __init__(self, exe, directory, material):
        self.exe, self.directory, self.material = exe, directory, material
        # 文書の例は、パスを引用符で囲まない。
        for path in (exe, directory):
            if re.search(r"[^\w.:/\\~+-]", str(path)):
                raise ValueError(f"The examples need a path without spaces and shell characters, not {path}. "
                                 f"Set {'TEMP' if os.name == 'nt' else 'TMPDIR'} to another folder")
        self.blocks = list(blocks((exe.parent / "AGENT_API.md").read_text(encoding="utf-8")))
        home = directory / "home"
        home.mkdir()
        # 接続先のファイルを、利用者のものと分ける。
        # X の鍵は、XAUTHORITY がなければ元の HOME にある。
        self.env = {"XAUTHORITY": str(Path.home() / ".Xauthority"), **os.environ,
                    "HOME": str(home), "LOCALAPPDATA": str(home), "PYTHONUTF8": "1"}
        self.env.pop("MDS_VKD3D_LIB", None)

    def folder(self):
        """例が前提にする、素材と out のある新しい作品フォルダー。"""
        self.mmd = Path(tempfile.mkdtemp(prefix="mmd-", dir=self.directory))
        (self.mmd / "out").mkdir()
        for name, source in self.material.items():
            shutil.copyfile(source, self.mmd / name)

    def here(self, text):
        app, mmd = self.exe.parent, self.mmd
        for shown, real in ((r"C:\mds\mds-app.exe", self.exe), (r"C:\mmd", mmd), ("C:/mmd", mmd.as_posix()),
                            ("/opt/mds/mds-app", self.exe.as_posix()), ("/opt/mds", app.as_posix())):
            text = text.replace(shown, str(real))
        return re.sub(r"(?<![\w/.:-])/mmd\b", lambda _: mmd.as_posix(), text)

    def of(self, language, condition=None):
        found = [self.here(body) for lang, cond, _, body in self.blocks if (lang, cond) == (language, condition)]
        if not found:
            raise ValueError(f"AGENT_API.md has no {language} {condition or ''} example")
        return found

    def answers(self, command, what):
        """標準出力の 1 行ずつが、成功の応答。"""
        done = subprocess.run(command, cwd=self.mmd, env=self.env, capture_output=True, timeout=600)
        out, err = (raw.decode("utf-8", errors="replace") for raw in (done.stdout, done.stderr))
        try:
            found = [json.loads(line) for line in out.splitlines()]
        except ValueError:
            found = []
        found = [answer.get("result", answer) for answer in found]
        if done.returncode or not found or not all(answer.get("ok") is True for answer in found):
            raise RuntimeError(f"{what}: exit {done.returncode}\n{out}\n{err}")
        return found

    def shell(self, condition=None):
        for script in self.of("sh", condition):
            self.answers(["bash", "-euo", "pipefail", "-c", script], script)

    def camera(self, project):
        """別のプロセスで開き直した PMM の、モデルの数、ボーンのキーの数とカメラのキー。"""
        reads = {"reads": [{"op": "project.get"}, {"op": "track.list", "tracks": ["bone:*"]},
                           {"op": "keys.get", "select": {"tracks": ["camera"]}}]}
        command = [self.exe, "--agent", "read", "--project", self.mmd / project, "--read-root", self.mmd,
                   "--args", json.dumps(reads)]
        scene, tracks, camera = self.answers(command, project)[0]["results"]
        keys = {key["frame"]: key for key in camera["tracks"][0]["keys"]}
        return len(scene["models"]), sum(t["keys"] - 1 for t in tracks["tracks"]), keys

    def saved(self, project, expected):
        models, bones, keys = self.camera(project)
        found = {frame: (key["distance"], key["rotation_deg"][1]) for frame, key in keys.items()}
        same = found.keys() == expected.keys() and all(
            abs(a - b) < 1e-3 for frame in expected for a, b in zip(found[frame], expected[frame]))
        if models != 1 or not bones or not same:
            raise ValueError(f"{project}: {models} models, {bones} bone keys, camera {found}, expected {expected}")
        print(f"OK {project} を別のプロセスで開き直し、モデル、ボーンのキー {bones} 個、カメラのキーを確認")

    def registered(self, language, condition):
        """登録の例の `--` から後ろ。クライアントの名前だけが違う。"""
        lines = [line for body in self.of(language, condition) for line in body.splitlines()]
        found = [shlex.split(line.split(" -- ")[1], posix=os.name != "nt") for line in lines]
        if [line.split()[0] for line in lines] != ["claude", "codex"] or found[0] != found[1]:
            raise ValueError(f"Unexpected registration: {lines}")
        return found[0]

    def mcp(self, command, calls):
        """登録された引数でサーバーを起動し、`calls` のツールを順に呼ぶ。"""
        with subprocess.Popen(command, cwd=self.mmd, env=self.env, stdin=subprocess.PIPE,
                              stdout=subprocess.PIPE, encoding="utf-8") as server:
            def ask(number, method, params):
                say({"id": number, "method": method, "params": params})
                while line := server.stdout.readline():
                    if (answer := json.loads(line)).get("id") == number:
                        return answer["result"]
                raise RuntimeError(f"No answer to {method}: the MCP server ended, or was stopped "
                                   f"after {MCP_SECONDS} seconds")

            def say(message):
                server.stdin.write(json.dumps({"jsonrpc": "2.0", **message}) + "\n")
                server.stdin.flush()

            # 応答を待つ readline には期限がない。サーバーを終わらせると戻る。
            limit = threading.Timer(MCP_SECONDS, server.kill)
            limit.start()
            try:
                ask(0, "initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                      "clientInfo": {"name": "smoke", "version": "0"}})
                say({"method": "notifications/initialized"})
                for number, (tool, arguments) in enumerate(calls, 1):
                    result = ask(number, "tools/call", {"name": tool, "arguments": arguments})
                    text = result["content"][0]["text"]
                    if result.get("isError") or json.loads(text).get("ok") is not True:
                        raise RuntimeError(f"{tool} {arguments}: {text}")
                server.stdin.close()
                if server.wait(timeout=60):
                    raise RuntimeError(f"The MCP server exited with {server.returncode}")
            finally:
                limit.cancel()
                server.kill()

    def run(self, adapter, window):
        self.folder()
        if sys.platform == "darwin":
            # ブラウザーで落とした配布物と同じ印。
            for path in (self.exe.parent, *self.exe.parent.rglob("*")):
                subprocess.run(["xattr", "-w", "com.apple.quarantine", "0081;00000000;Safari;", path], check=True)
            self.shell("macos")
            if subprocess.run(["xattr", "-p", "com.apple.quarantine", self.exe], capture_output=True).returncode == 0:
                raise ValueError("The example left the quarantine attribute")
            print("OK macOS の隔離属性を外す例")
        if sys.platform == "win32":
            self.powershell()
        else:
            self.shell()
            self.saved("scene.pmm", {0: (45, 0), 60: (30, 0)})
            self.saved("scene2.pmm", {0: (45, 0), 30: (37.5, 20), 60: (30, 0)})
            self.saved("scene3.pmm", {0: (50, 0), 60: (30, 0)})
            if adapter:
                self.shell("gpu")
            print("OK 文書の CLI と API の例" + ("" if adapter else "（絵を作る例は、アダプターがなく未検証）"))
        calls = [(tool, json.loads(self.here(body))) for lang, cond, tool, body in self.blocks
                 if (lang, cond) == ("json", None)]
        self.mcp(self.registered("powershell" if sys.platform == "win32" else "sh", "mcp"), calls)
        self.saved("out/scene.pmm", {0: (45, 0)})
        print(f"OK 文書の MCP の登録と {len(calls)} 回の呼出し")
        if window:
            self.live()

    def powershell(self):
        shells = [shell for shell in ("powershell", "pwsh") if shutil.which(shell)]
        for shell in shells:
            self.folder()
            script = self.directory / f"example-{shell}.ps1"
            for body in self.of("powershell"):
                script.write_text(f"$ErrorActionPreference = 'Stop'\n{body}exit $LASTEXITCODE\n", encoding="utf-8")
                self.answers([shell, "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", script], body)
            self.saved("scene.pmm", {0: (45, 0)})
            print(f"OK 文書の {shell} の例")
        if not shells:
            raise ValueError("No PowerShell")

    def live(self):
        log = self.directory / "window.log"
        with log.open("wb") as stderr:
            window = subprocess.Popen(shlex.split(self.of("sh", "window")[0]), cwd=self.mmd, env=self.env,
                                      stdout=subprocess.DEVNULL, stderr=stderr)
        try:
            limit = time.monotonic() + 60
            while not self.answers([self.exe, "--agent", "sessions"], "sessions")[0]["sessions"]:
                if window.poll() is not None or time.monotonic() > limit:
                    raise RuntimeError(f"No window to connect to, exit {window.poll()}")
                time.sleep(0.2)
            self.shell("live")
            camera = {"reads": [{"op": "camera.get", "frame": 0}]}
            self.mcp(self.registered("sh", "mcp-live"), [("mmd_read", camera)])
        except Exception as error:
            said = log.read_text(encoding="utf-8", errors="replace")[-2000:]
            raise RuntimeError(f"{error}\nThe window wrote:\n{said}") from error
        finally:
            window.kill()
            window.wait()
        print("OK 文書の、開いた画面につなぐ例")
