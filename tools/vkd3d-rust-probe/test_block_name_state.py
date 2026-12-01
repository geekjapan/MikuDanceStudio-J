import contextlib
import copy
import io
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import block_name_state as state


class ProductReceiptTests(unittest.TestCase):
    def setUp(self):
        directory = TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        root = Path(directory.name).resolve()
        self.baseline = root / "result"
        self.result = root / "block-name-product"
        self.product = self.result / "rust-raw"
        self.source = self.baseline / "source"
        original = root / "prepared" / "vkd3d"
        self.tool = root / "tool" / "bin" / "c2rust-transpile"
        self.clang = Path(sys.executable).resolve()
        self.write(self.tool, "compiler fixture")
        inputs = {}
        for name in state.UNITS:
            for tree in (original, self.source):
                self.write(tree / name, name)
            inputs[name] = state.sha(name.encode())
        self.native_inputs = dict(inputs)
        headers = {}
        for name in state.REQUIRED_HEADERS:
            path = self.source / name
            self.write(path, name)
            headers[str(path)] = self.native_inputs[name] = state.sha(name.encode())
        self.entries = state.compilation_entries(self.source, original, self.clang)
        units = [str(Path(entry["file"]).relative_to(self.source)) for entry in self.entries]
        self.database = self.result / "compile_commands.json"
        self.baseline_database = self.baseline / "compile_commands.json"
        for database in (self.database, self.baseline_database):
            self.write(database, json.dumps(self.entries))
        rust_files = []
        for entry in self.entries:
            name = Path(entry["file"])
            module = f"src/{name.parent.name.replace('-', '_')}/{name.stem.replace('.', '_')}.rs"
            self.write(self.product / module, module)
            rust_files.append(module)
        self.write(self.product / "Cargo.toml", "manifest fixture")
        self.receipt = dict(
            source=str(original), status="translation_only_success", translation_only=True,
            complete_translation=True, invalid_output_markers=[], rust_toolchain="1.95.0",
            translation_units=len(state.UNITS), translated_sources=units,
            input_sha256=inputs, header_sha256=headers, rust_files=rust_files,
            raw_sha256=state.source_manifest(self.product),
            transpile=self.step([str(self.tool), *state.COMBINED_FLAGS, "--output-dir",
                                 str(self.result / "rust"), str(self.database)], "transpile.log"),
            syntax=[self.step(entry["arguments"][:-2] + ["-fsyntax-only", entry["file"]], f"syntax-{i:02}.log")
                    for i, entry in enumerate(self.entries)],
        )
        baseline_receipt = dict(
            self.receipt,
            transpile=self.step([str(self.tool), *state.PROBE_FLAGS, "--output-dir",
                                 str(self.baseline / "rust"), str(self.baseline_database)], "transpile.log", self.baseline),
            syntax=[self.step(entry["arguments"][:-2] + ["-fsyntax-only", entry["file"]], f"syntax-{i:02}.log",
                              self.baseline) for i, entry in enumerate(self.entries)],
        )
        self.write(self.baseline / "result.json", json.dumps(baseline_receipt))
        tool_digest = state.sha(self.tool.read_bytes())
        self.receipt.update(paired_source_root=str(self.source),
                            transpiler_sha256={"before": tool_digest, "after": tool_digest})
        tool_check = patch.object(state, "verify_cursor_tool")
        self.verify_tool = tool_check.start()
        self.addCleanup(tool_check.stop)

    @staticmethod
    def write(path, text):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)

    def step(self, command, name, result=None):
        log = (result or self.result) / name
        self.write(log, "log fixture")
        return dict(command=command, log=str(log), timed_out=False, exit_code=0, process_exit_code=0)

    def admit(self):
        self.write(self.result / "result.json", json.dumps(self.receipt))
        with contextlib.redirect_stdout(io.StringIO()):
            return state.emitted_sources(self.product, self.source, self.tool, self.clang, self.native_inputs)

    def test_admits_live_combined_inventory(self):
        self.assertEqual(self.admit(), list(state.RUST_MODULES))
        self.verify_tool.assert_called_once_with(self.tool, member_name_product=True, block_name_product=True)

    def test_rejects_incomplete_or_unbound_commands(self):
        for change, error in (
            (lambda r: r["translated_sources"].pop(), "all24 combined product source inventory"),
            (lambda r: r["transpile"]["command"].remove("--lower-member-name-cb"), "combined product"),
            (lambda r: r["transpile"]["command"].__setitem__(0, "/unrelated/c2rust-transpile"), "combined product"),
            (lambda r: r["transpile"]["command"].__setitem__(-2, "/unrelated/rust"), "combined product"),
            (lambda r: r["syntax"][0].update(timed_out=True), "unbound syntax receipt"),
        ):
            with self.subTest(error=error):
                receipt = self.receipt
                self.receipt = copy.deepcopy(receipt)
                try:
                    change(self.receipt)
                    with self.assertRaisesRegex(ValueError, error):
                        self.admit()
                finally:
                    self.receipt = receipt

    def test_rejects_retargeted_compile_database(self):
        self.entries[0]["arguments"][0] = "/unrelated/clang"
        for database in (self.database, self.baseline_database):
            self.write(database, json.dumps(self.entries))
        with self.assertRaisesRegex(ValueError, "clang binding"):
            self.admit()

    def test_rejects_database_with_same_records_but_different_bytes(self):
        self.write(self.database, json.dumps(self.entries, indent=2))
        with self.assertRaisesRegex(ValueError, "compile database differs from baseline bytes"):
            self.admit()

    def test_rejects_unpaired_source_root(self):
        self.receipt["paired_source_root"] = str(self.result / "source")
        with self.assertRaisesRegex(ValueError, "live unpaired baseline source root"):
            self.admit()

    def test_rejects_different_baseline_source_manifest(self):
        path = self.baseline / "result.json"
        receipt = json.loads(path.read_text())
        receipt["input_sha256"]["libs/vkd3d-common/blob.c"] = "different"
        self.write(path, json.dumps(receipt))
        with self.assertRaisesRegex(ValueError, "source identity differs from baseline receipt"):
            self.admit()

    def test_rejects_tool_hash_drift(self):
        self.receipt["transpiler_sha256"]["before"] = "different"
        with self.assertRaisesRegex(ValueError, "transpiler bytes differ"):
            self.admit()

    def test_rejects_observed_header_mismatch(self):
        self.native_inputs["include/vkd3d_windows.h"] = "unexpected"
        with self.assertRaisesRegex(ValueError, "observed oracle input"):
            self.admit()

    def test_rejects_non_oracle_c_source_change(self):
        self.write(Path(self.receipt["source"]) / "libs/vkd3d-common/blob.c", "different source")
        with self.assertRaisesRegex(ValueError, "all24 sources differ"):
            self.admit()

    def test_rejects_smaller_raw_emission_even_with_matching_digests(self):
        module = "src/vkd3d_common/blob.rs"
        (self.product / module).unlink()
        self.receipt["raw_sha256"].pop(module)
        self.receipt["rust_files"].remove(module)
        with self.assertRaisesRegex(ValueError, "contain all24 emitted modules"):
            self.admit()

    def test_rejects_non_oracle_raw_file_change(self):
        self.write(self.product / "Cargo.toml", "unrecorded replacement")
        with self.assertRaisesRegex(ValueError, "whole raw Rust product inventory"):
            self.admit()


if __name__ == "__main__":
    unittest.main()
