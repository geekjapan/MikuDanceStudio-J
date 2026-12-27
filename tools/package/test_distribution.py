"""配布物からの起動検査が、出力欠落や GPU 以外の障害を見落とさないかを調べる。"""
import io
import os
from pathlib import Path, PureWindowsPath
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import agent_examples
import smoke


class Distribution(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.exe = self.root / "mds-app"

    def test_windows_log_pipe_keeps_japanese_messages(self):
        output = io.BytesIO()
        with io.TextIOWrapper(output, encoding="cp1252", write_through=True) as stream, \
                patch.object(sys, "stdout", stream), \
                patch.object(sys, "argv", ["smoke.py", "試験.zip", "--target", "windows-x64"]), \
                patch.object(smoke.release, "unpack", return_value=self.exe), \
                patch.object(smoke, "prepare"), patch.object(smoke, "diagnostics"), \
                patch.object(smoke, "render"), patch.object(smoke, "agent"), \
                patch.object(smoke, "script"):
            smoke.main()
            self.assertIn("試験.zip SHA-256、文書", output.getvalue().decode("utf-8"))

    def test_only_exact_missing_adapter_message_allows_optional_render(self):
        for code, message, optional, skip in (
                (1, "mds-app: no wgpu adapter\n", True, True),
                (1, "mds-app: no wgpu adapter\n", False, False),
                (1, "mds-app: no wgpu adapter\nfatal\n", True, False),
                (1, "mds-app: missing shader DLL\n", True, False),
                (2, "mds-app: no wgpu adapter\n", True, False)):
            response = subprocess.CompletedProcess([], code, "", message)
            with self.subTest(message=message, code=code, optional=optional), \
                    patch.object(smoke.subprocess, "run", return_value=response):
                if skip:
                    self.assertIsNone(smoke.run(self.exe, self.root, allow_no_adapter=optional))
                else:
                    with self.assertRaises(RuntimeError):
                        smoke.run(self.exe, self.root, allow_no_adapter=optional)

    def test_environment_cannot_supply_shader_or_viewport(self):
        response = subprocess.CompletedProcess([], 0, "", "")
        with patch.dict(os.environ, {"MDS_VKD3D_LIB": "other", "MDS_FRAME_DUMP_PICTURE_VIEWPORT": "bad",
                                     "MDS_APP_SCREENSHOT": "other.png", "MDS_APP_SAVE_AS": "other.pmm"}), \
                patch.object(smoke.subprocess, "run", return_value=response) as run:
            smoke.run(self.exe, self.root, "--mds-trace")
            options = run.call_args.kwargs
            self.assertNotIn("MDS_VKD3D_LIB", options["env"])
            self.assertNotIn("MDS_FRAME_DUMP_PICTURE_VIEWPORT", options["env"])
            self.assertNotIn("MDS_APP_SCREENSHOT", options["env"])
            self.assertNotIn("MDS_APP_SAVE_AS", options["env"])
            self.assertEqual(options["cwd"], self.root)
            self.assertEqual(run.call_args.args[0][0], self.exe)

    def test_editor_saves_in_the_fixture_directory_and_checks_the_reloaded_scene(self):
        smoke.prepare(self.root)
        response = subprocess.CompletedProcess([], 0, "", "")
        with patch.object(smoke.subprocess, "run", return_value=response) as run:
            smoke.run(self.exe, self.root, "scene/swing600.pmm", gui=True)
            env = run.call_args.kwargs["env"]
            self.assertEqual(env["MDS_APP_SCREENSHOT"], "out/window.png")
            self.assertEqual(env["MDS_APP_SAVE_AS"], "scene/saved.pmm")
            (self.root / "out/saved.trace").write_bytes(b"incomplete")
            for scale, size in ((1, (1280, 720)), (2, (2560, 1440))):
                response.stderr = f"mds-app: saved\nmds-app: screenshot scale {scale}\n"
                with self.subTest(scale=scale), patch.object(smoke.compare, "read_png") as image, \
                        self.assertRaisesRegex(ValueError, "differs"):
                    smoke.editor(self.exe, self.root)
                image.assert_called_once_with(self.root / "out/window.png", size=size)
            self.assertEqual(run.call_args.args[0], [self.exe, "--mds-trace", "scene/saved.pmm",
                                                     "out/saved.trace", "600"])

    def test_editor_requires_one_valid_screenshot_scale(self):
        for log in ("", "mds-app: screenshot scale 0", "mds-app: screenshot scale 1\n" * 2):
            with self.subTest(log=log), patch.object(smoke, "run", return_value=log), \
                    self.assertRaisesRegex(ValueError, "scale"):
                smoke.editor(self.exe, self.root)

    def test_script_syntax_errors_cannot_leave_early_saves(self):
        def command(exe, cwd, flag, script, out, expected):
            self.assertEqual((flag, script, expected), ("--mds-script", "invalid.txt", 1))
            (cwd / out / "early.pmm").write_bytes(b"unexpected")

        with patch.object(smoke, "run", side_effect=command), self.assertRaisesRegex(ValueError, "earlier saves"):
            smoke.script(self.exe, self.root)

    def test_script_compares_generated_files_to_the_saved_manifest(self):
        def command(exe, cwd, flag, script, out, expected=0):
            if expected:
                return
            for path in (smoke.FIXTURES / "script2/expected/multiply-camera").iterdir():
                (cwd / out / path.name).write_bytes(path.read_bytes())
            (cwd / out / "multiplied.pmm").write_bytes(b"damaged")

        with patch.object(smoke, "run", side_effect=command), self.assertRaisesRegex(ValueError, "multiplied.pmm"):
            smoke.script(self.exe, self.root)

    def test_windows_examples_get_the_folders_of_the_check(self):
        examples = agent_examples.Examples.__new__(agent_examples.Examples)
        document = (smoke.ROOT / "docs/AGENT_API.md").read_text(encoding="utf-8")
        examples.blocks = list(agent_examples.blocks(document))
        examples.exe = PureWindowsPath(r"D:\app\mds-app.exe")
        examples.mmd = PureWindowsPath(r"D:\work\mmd-1")
        script, = examples.of("powershell")
        for text in (r"D:\app\mds-app.exe --agent run D:\work\mmd-1\make.json", '"D:/work/mmd-1/miku.pmx"'):
            self.assertIn(text, script)
        self.assertNotRegex(script, r"C:[\\/]")
        with patch.object(agent_examples.os, "name", "nt"):
            self.assertEqual(examples.registered("powershell", "mcp"), [
                r"D:\app\mds-app.exe", "--agent", "mcp",
                "--read-root", r"D:\work\mmd-1", "--write-root", r"D:\work\mmd-1\out"])
        tools = [tool for language, condition, tool, _ in examples.blocks if (language, condition) == ("json", None)]
        self.assertEqual(tools, ["mmd_edit", "mmd_read", "mmd_export", "mmd_edit"])

    def examples(self, program="", folder="work"):
        """`program` をアプリの代わりにして、文書の例を実行するもの。"""
        self.exe.write_text(f"#!/bin/sh\n{program}\n", encoding="utf-8")
        self.exe.chmod(0o755)
        document = (smoke.ROOT / "docs/AGENT_API.md").read_text(encoding="utf-8")
        (self.root / "AGENT_API.md").write_text(document, encoding="utf-8")
        (self.root / folder).mkdir()
        examples = agent_examples.Examples(self.exe, self.root / folder, {})
        examples.folder()
        return examples

    def test_a_folder_that_the_shell_would_split_is_refused(self):
        with self.assertRaisesRegex(ValueError, "TMPDIR|TEMP"):
            self.examples(folder="sp ace")
        self.examples(folder="作業-1")

    @unittest.skipIf(os.name == "nt", "sh")
    def test_a_silent_mcp_server_is_stopped(self):
        examples = self.examples("exec sleep 20")
        start = time.monotonic()
        with patch.object(agent_examples, "MCP_SECONDS", 0.5), \
                self.assertRaisesRegex(RuntimeError, "No answer to initialize"):
            examples.mcp([str(self.exe)], [])
        self.assertLess(time.monotonic() - start, 10)

    @unittest.skipIf(os.name == "nt", "sh")
    def test_a_window_gets_the_x_key_and_its_error_is_shown(self):
        program = """case "$*" in
            *sessions*) echo '{"ok":true,"sessions":[]}' ;;
            *) echo "no display, key in $XAUTHORITY" >&2; exit 1 ;;
        esac"""
        home = {"HOME": str(self.root / "me")}
        for more, key in (({}, self.root / "me/.Xauthority"), ({"XAUTHORITY": "/other"}, "/other")):
            with self.subTest(key=key), patch.dict(os.environ, {**home, **more}):
                if not more:
                    os.environ.pop("XAUTHORITY", None)
                examples = self.examples(program, folder=f"work{len(more)}")
                with self.assertRaisesRegex(RuntimeError, f"(?s)exit 1.*no display, key in {key}\n"):
                    examples.live()

    def test_mesh_and_trace_require_reference_bytes(self):
        a = self.root / "trace"
        b = self.root / "reference"
        b.write_bytes(b"1\r\n")
        with self.assertRaises(FileNotFoundError):
            smoke.require_equal(a, b)
        a.write_bytes(b"0\n")
        with self.assertRaisesRegex(ValueError, "differs"):
            smoke.require_equal(a, b)
        a.write_bytes(b"1\n")
        smoke.require_equal(a, b)

    def test_mme_uses_an_absolute_effect_for_native_and_continuous_modes(self):
        project = self.root / "試験 用"
        project.mkdir()
        smoke.prepare(project)
        effect = (project / "mme/anime.fx").resolve()
        self.assertTrue(effect.is_file())
        lines = (project / "mme/anime.emm").read_bytes().decode("cp932").splitlines()
        self.assertIn(f"Pmd0 = {effect}", lines)

    def test_disabled_runtime_must_cause_failure_without_output_change(self):
        smoke.prepare(self.root)
        library = self.root / "libvkd3d-shader.so.1"
        library.write_bytes(b"compiler")

        def command(exe, cwd, option, scene, out, *extra, expected=0):
            if option == "--mds-mesh-dump":
                for path in extra:
                    name = Path(path).name + ".txt"
                    (cwd / out / name).write_bytes((smoke.FIXTURES / "accessory/dump" / name)
                                                  .read_bytes().replace(b"\r\n", b"\n"))
            elif scene == "scene/swing600.pmm" and not expected:
                (cwd / out).write_bytes((smoke.FIXTURES / "l2/swing600-600.trace")
                                        .read_bytes().replace(b"\r\n", b"\n"))
            elif scene == "mme/anime.pmm":
                if not expected:
                    self.assertTrue(library.is_file())
                    (cwd / out).write_bytes(b"mds-trace 1 L2\n0 bone 0\n1 bone 0\n")
                else:
                    self.assertFalse(library.exists())
                    (cwd / out).write_bytes(b"corrupt")
                    return "MME: vkd3d-shader: unavailable"
            return ""

        with patch.object(smoke, "run", side_effect=command), self.assertRaisesRegex(ValueError, "shader"):
            smoke.diagnostics(self.exe, "linux-amd64", self.root)
        self.assertEqual(library.read_bytes(), b"compiler")


if __name__ == "__main__":
    unittest.main()
