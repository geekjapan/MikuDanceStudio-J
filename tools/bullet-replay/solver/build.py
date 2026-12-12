"""既存の Rust コアを実行別の一時出力先でビルドする。"""

from difflib import unified_diff
import json
import os
from pathlib import Path
import re
import subprocess
from threading import Timer

from common import CORE, CRT, HERE, ROOT, require, save, snapshot, sources

RUST = HERE / "rust"
TOOLCHAIN = ["rustup", "run", "1.95.0"]
EXE = ".exe" if os.name == "nt" else ""


def diagnostic_solver(source):
    """旧診断の反復数をばねの速度計算と反復ループの両方に渡す。"""
    step = "                    iterations: 10,"
    loop = "        for iteration in 0..10 {"
    for anchor in (step, loop):
        require(source.splitlines().count(anchor) == 1 and source.count(anchor) == 1,
                f"診断用の反復数の設定位置が一意でない {anchor!r}")
    return source.replace(step, step.replace("10", "crate::bullet_diagnostics::ITERATIONS")).replace(
        loop, loop.replace("10", "crate::bullet_diagnostics::ITERATIONS as usize"))


def observe_simplex(source):
    call = re.compile(
        r"(            self\.manifolds\[index\]\.manifold\.process\(\n"
        r"                objects\[a\]\.contact,\n                objects\[b\]\.contact,\n)"
        r"                ([^\n]+),\n            \);"
    )
    matches = list(call.finditer(source))
    require(len(matches) == 1, "単体法の引数を観測する位置が不明")
    match = matches[0]
    probe = """            let configured = &self.simplex as *const VoronoiSimplexSolver;
            let used = ARGUMENT;
            if matches!(self.manifolds[index].manifold.kind(),
                super::contact::PairKind::ConvexConvex | super::contact::PairKind::CapsuleCapsule) {
                eprintln!("SIMPLEX {}", usize::from(std::ptr::eq(configured, used)));
            }
""".replace("ARGUMENT", match[2])
    return source[:match.start()] + probe + match[1] + "                used,\n            );" + source[match.end():]


def overlay(folder, driver, changed):
    """変更するモジュールだけを出力先に置き、残りの参照は同じ Rust コアに向ける。"""
    folder.mkdir()
    paths = {}
    runner = RUST / f"{driver}.rs"
    changes = dict(changed)
    source = changes.pop("runner.rs", runner.read_text(encoding="utf-8"))
    for name, text in changes.items():
        require(Path(name).name == name and (CORE / name).is_file(), f"未知のモジュール {name}")
        local = folder / name
        local.write_text(text, encoding="utf-8", newline="\n")
        paths[CORE / name] = local

    def attribute(path):
        target = paths.get(path, path)
        return "#[path = " + json.dumps(target.as_posix(), ensure_ascii=False) + "]"

    if driver != "mixed" and changes:
        original = CORE / "mod.rs"
        module = folder / "core.rs"
        code = re.sub(
            r"(?m)^(?:pub(?:\([^)]*\))? )?mod (\w+);",
            lambda m: attribute(CORE / (m[1] + ".rs")) + "\n" + m[0],
            original.read_text(encoding="utf-8"),
        )
        module.write_text(code, encoding="utf-8", newline="\n")
        paths[original] = module

    rewritten = re.sub(r'#\[path = "([^"]+)"\]', lambda m: attribute((RUST / m[1]).resolve()), source)
    out = folder / "runner.rs"
    out.write_text(rewritten, encoding="utf-8", newline="\n")
    return out


class Build:
    def __init__(self, out):
        self.out = out
        self.commands = []
        self.generated = out / "generated"
        self.generated.mkdir()
        self.frozen = {}
        self.original = sources()
        save(out / "sources-start.json", self.original)
        self.env = {k: v for k, v in os.environ.items()
                    if not k.startswith(("OPENMMD_DUMP_", "RUST_TEST_", "DBVT_"))}

    def verify(self):
        require(self.frozen == snapshot(self.generated, [self.generated]), "生成ソースの構成または内容が変更されました")
        require(self.original == sources(), "検査中に Rust ソース・基準・検証用ファイルが変更されました")

    def stage(self, folder, driver, changes):
        self.verify()
        dest = self.generated / folder.name
        changed = {}
        for name, text in changes.items():
            path = RUST / f"{driver}.rs" if name == "runner.rs" else CORE / name
            old = path.read_text(encoding="utf-8")
            require(text != old, f"変更されない変異 {folder.name} {name}")
            changed[name] = "".join(unified_diff(old.splitlines(True), text.splitlines(True), name, name))
        save(folder / "changes.json", changed)
        source = overlay(dest, driver, changes)
        current = snapshot(self.generated, [dest])
        expected = set(changes) - {"runner.rs"}
        if driver != "mixed" and expected:
            expected.add("core.rs")
        expected.add(source.name)
        require(set(current) == {f"{dest.name}/{path}" for path in expected}, "生成ファイルの構成が不正")
        self.frozen.update(current)
        return source

    def execute(self, label, args, *, stdin=None, consume=None, failing_test=False):
        self.verify()
        command = list(map(str, args))
        entry = {"label": label.relative_to(self.out).as_posix(), "argv": command, "returncode": None}
        self.commands.append(entry)
        save(self.out / "commands.json", self.commands)
        stderr = Path(str(label) + ".stderr")
        with stderr.open("wb") as errors:
            if consume is None:
                result = subprocess.run(command, cwd=ROOT / "rust", env=self.env, input=stdin,
                                        stdout=subprocess.PIPE, stderr=errors, timeout=1200)
                code, output = result.returncode, result.stdout
                Path(str(label) + ".stdout").write_bytes(output)
            else:
                with subprocess.Popen(command, cwd=ROOT / "rust", env=self.env, stdout=subprocess.PIPE,
                                      stderr=errors) as process:
                    timer = Timer(1200, process.kill)
                    timer.start()
                    try:
                        output = consume(process.stdout)
                        code = process.wait()
                    except BaseException:
                        process.kill()
                        entry["returncode"] = process.wait()
                        save(self.out / "commands.json", self.commands)
                        raise
                    finally:
                        timer.cancel()
        entry["returncode"] = code
        save(self.out / "commands.json", self.commands)
        if failing_test:
            require(code == 101 and b"test result: FAILED" in output, f"変異が試験を通過、または異常停止 {label}")
        else:
            require(code == 0, f"コマンドが終了 {code}、詳細は {stderr}")
        self.verify()
        return output

    def setup(self):
        identity = self.execute(self.out / "rustc", [*TOOLCHAIN, "rustc", "-vV"])
        self.crt = self.out / "libmds_crtmath.rlib"
        self.support = self.out / "libbullet_core_support.rlib"
        for name, file, out in [
            ("mds_crtmath", CRT / "lib.rs", self.crt),
            ("bullet_core_support", RUST / "support.rs", self.support),
        ]:
            args = [*TOOLCHAIN, "rustc", "--edition=2021", "-O", "--crate-type", "rlib",
                    "--crate-name", name, "-D", "warnings", file, "-o", out]
            if name == "bullet_core_support":
                args.extend(["--extern", f"mds_crtmath={self.crt}"])
            self.execute(self.out / name, args)
        return identity

    def compile(self, folder, driver, *, changes=None, observe=False, clippy=False):
        folder.mkdir()
        binary = folder / ("runner" + EXE)
        source = self.stage(folder, driver, changes) if changes else RUST / f"{driver}.rs"
        tool = "clippy-driver" if clippy else "rustc"
        args = [*TOOLCHAIN, tool, "--edition=2021", "-O", source, "-o", binary,
                "--extern", f"mds_crtmath={self.crt}"]
        if not changes or driver == "mixed":
            args.extend(["-D", "warnings"])
        if driver == "mixed":
            args.extend(["-L", f"dependency={self.out}", "--extern", f"bullet_core_support={self.support}"])
        if driver in ("tests", "diagnostics"):
            args.append("--test")
        if observe:
            args.extend(["--cfg", "observe"])
        self.execute(folder / "compile", args)
        return binary
