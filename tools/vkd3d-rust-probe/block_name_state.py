"""Compare block-name state against the native vkd3d implementation."""
import argparse
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.dont_write_bytecode = True

from full_compiler import UNITS, source_manifest, verify_cursor_tool
from probe import compilation_entries
from member_name_lowering import extract_function, loads, need, sha
from member_name_state import REMOVED, rust_item


IR = "libs/vkd3d-shader/ir.c"
MAIN = "libs/vkd3d-shader/vkd3d_shader_main.c"
MEMORY = "libs/vkd3d-common/memory.c"
NATIVE_UNITS = (IR, MAIN, MEMORY)
REQUIRED_HEADERS = {
    "include/config.h", "include/vkd3d_windows.h", "libs/vkd3d-shader/vkd3d_shader_private.h",
    "include/private/vkd3d_memory.h", "include/private/vkd3d_common.h",
}
PROBE_FLAGS = (
    "--fail-on-error", "--disable-rustfmt", "--edition", "2024", "--emit-build-files", "--emit-variadic-inventory",
)
COMBINED_FLAGS = (*PROBE_FLAGS, "--lower-member-name-cb", "--lower-block-name")
TIMEOUT = 180
SYMBOL = "cf_flattener_create_block_name"
FORMATS = (
    "branch%u_merge",
    "branch%u_true",
    "branch%u_false",
    "loop%u_header",
    "loop%u_body",
    "loop%u_continue",
    "loop%u_merge",
    "switch%u_merge",
    "switch%u_case%u",
    "switch%u_default",
)
VARIANTS = (
    "BranchMerge", "BranchTrue", "BranchFalse", "LoopHeader", "LoopBody",
    "LoopContinue", "LoopMerge", "SwitchMerge", "SwitchCase", "SwitchDefault",
)
RUST_MODULES = (
    "src/vkd3d_shader/ir.rs",
    "src/vkd3d_shader/vkd3d_shader_main.rs",
    "src/vkd3d_common/memory.rs",
)
STATE_FIELDS = ("block_names", "block_name_capacity", "block_name_count")
HARNESS = Path(__file__).with_name("fixtures") / "block-name-state" / "harness.c"
MAX_U32 = 2**32 - 1


def cases():
    # Each group starts with a fresh flattener. Later calls see the same table.
    edges = (0, 9, 10, 99, 100, 999, 1000, 2**31 - 1, 2**31, MAX_U32)
    groups = [[(1, kind, value, other, 0)]
              for kind in range(len(FORMATS)) for value in edges for other in (0, MAX_U32)]
    groups += [
        [(1, 0, 1, 0, 0), (8, 5, 17, 0, 0), (3, 8, 15, 93, 0), (8, 2, 99, 0, 0)],
        [(1, 0, 1, 0, 0), (8, 8, MAX_U32, MAX_U32, 1), (8, 8, MAX_U32, MAX_U32, 0)],
        [(1, 0, 1, 0, 1), (1, 0, 1, 0, 0)],
        [(1, 8, MAX_U32, MAX_U32, 3)],
        [(1, 0, 1, 0, 0), (4, 8, MAX_U32, MAX_U32, 2)],
        [(MAX_U32, 8, MAX_U32, MAX_U32, 1), (1, 0, 1, 0, 0)],
    ]
    rows = [(int(i == 0), *case) for group in groups for i, case in enumerate(group)]
    return "".join(" ".join(map(str, (i, *row))) + "\n" for i, row in enumerate(rows)).encode()


def make_native(source, work):
    ir = (source / IR).read_text()
    main = (source / MAIN).read_text()
    memory = (source / MEMORY).read_text()
    cf_type = extract_function(ir, "struct cf_flattener\n") + ";\n"
    (work / "cf_flattener.h").write_text(cf_type)
    definition = extract_function(ir, "static void VKD3D_PRINTF_FUNC(3, 4) " + SYMBOL + "(")
    calls = ir[ir.index(definition) + len(definition):]
    names = re.findall(r'\b' + SYMBOL + r'\([^;]*?"([a-z%_]+)"', calls)
    need(tuple(names) == FORMATS, "exact native block-name callers")
    wrappers = [
        f'        case {i}: {SYMBOL}(f, block, "{fmt}", first'
        + (", second" if fmt.count("%u") == 2 else "") + "); break;"
        for i, fmt in enumerate(FORMATS)
    ]
    members = ", ".join(f"offsetof(struct cf_flattener, {field})" for field in STATE_FIELDS)
    (work / "native.c").write_text(
        '#include <assert.h>\n#include <stddef.h>\n#include <stdlib.h>\n'
        'void *probe_malloc(size_t size);\nvoid *probe_realloc(void *, size_t);\n'
        '#define malloc probe_malloc\n#define realloc probe_realloc\n'
        '#include "vkd3d_shader_private.h"\n#include "cf_flattener.h"\n'
        + "\n".join((
            extract_function(memory, "bool vkd3d_array_reserve("),
            extract_function(main, "void vkd3d_string_buffer_init("),
            extract_function(main, "static bool vkd3d_string_buffer_resize("),
            extract_function(main, "int vkd3d_string_buffer_vprintf("),
            definition,
        ))
        + '\nvoid probe_call(void *f, unsigned block, unsigned kind, unsigned first, unsigned second)\n'
        '{\n    switch (kind)\n    {\n' + "\n".join(wrappers)
        + '\n        default: abort();\n    }\n}\n'
        'void probe_report_layout(size_t, size_t, size_t, size_t, size_t);\n'
        'void probe_layout(void)\n{\n'
        '    probe_report_layout(sizeof(struct cf_flattener),'
        f' _Alignof(struct cf_flattener), {members});\n}}\n'
    )


def run(command, data=None):
    environment = {k: v for k, v in os.environ.items() if k not in REMOVED}
    result = subprocess.run(command, input=data, capture_output=True, env=environment, check=False, timeout=TIMEOUT)
    if result.returncode:
        raise ValueError(f"{shlex.join(map(str, command))} exited {result.returncode}\n{result.stderr.decode()}")
    need(not result.stderr, f"unexpected stderr from {command[0]}: {result.stderr.decode()}")
    return result.stdout


def native_trace(source, work, data, clang):
    make_native(source, work)
    flags = [clang, "-std=gnu11", "-O0", "-Werror"]
    for path in ("include", "include/private", "libs/vkd3d-shader"):
        flags += ["-I", source / path]
    dependencies = set()
    for name, source_file in (("harness", HARNESS), ("native", work / "native.c")):
        depfile = work / f"{name}.d"
        command = [*flags, "-I", work, "-MMD", "-MF", depfile, "-MT", "oracle", "-c", source_file,
                   "-o", work / f"{name}.o"]
        print("native compile: " + shlex.join(map(str, command)))
        run(command)
        dependency_rule = depfile.read_text().replace("\\\n", " ")
        target, separator, paths = dependency_rule.partition(":")
        need(target == "oracle" and separator, "invalid oracle dependency rule")
        dependencies.update(Path(path).resolve() for path in shlex.split(paths))
    native_inputs = {
        path.relative_to(source).as_posix(): sha(path.read_bytes())
        for path in sorted(dependencies) if path.is_relative_to(source)
    }
    need(REQUIRED_HEADERS <= native_inputs.keys(), "oracle compiler did not observe every required project header")
    native_inputs.update((name, sha((source / name).read_bytes())) for name in NATIVE_UNITS)
    harness = work / "harness.o"
    native = work / "native"
    command = [clang, work / "native.o", harness, "-o", native]
    print("native link: " + shlex.join(map(str, command)))
    run(command)
    return run([native], data), harness, native_inputs


def successful_step(step, command, log):
    return (step["command"] == command and step["log"] == str(log) and log.is_file()
            and step["timed_out"] is False
            and all(type(step[key]) is int and step[key] == 0 for key in ("exit_code", "process_exit_code")))


def translation_receipt(result, tool, flags, label):
    receipt_path = result / "result.json"
    receipt_bytes = receipt_path.read_bytes()
    receipt = loads(receipt_bytes)
    need(receipt["status"] == "translation_only_success" and receipt["translation_only"] is True
         and receipt["complete_translation"] is True and receipt["invalid_output_markers"] == []
         and receipt["rust_toolchain"] == "1.95.0", "successful stably configured " + label + " translation required")
    need(receipt["translation_units"] == len(UNITS) and sorted(receipt["translated_sources"]) == list(UNITS)
         and sorted(receipt["input_sha256"]) == list(UNITS), "exact all24 " + label + " source inventory required")
    command = [str(tool), *flags, "--output-dir", str(result / "rust"), str(result / "compile_commands.json")]
    need(successful_step(receipt["transpile"], command, result / "transpile.log"),
         "successful live " + label + " transpiler command required")
    print(f"{label} translation receipt: {receipt_path} SHA-256 {sha(receipt_bytes)}")
    return receipt


def require_syntax(receipt, result, entries):
    syntax = receipt["syntax"]
    need(len(syntax) == len(UNITS), "exact all24 syntax receipts required")
    for i, (step, entry) in enumerate(zip(syntax, entries)):
        command = entry["arguments"][:-2] + ["-fsyntax-only", entry["file"]]
        need(successful_step(step, command, result / f"syntax-{i:02}.log"),
             "unsuccessful or unbound syntax receipt in " + str(result) + ": " + entry["file"])


def emitted_sources(product, source, tool, clang, native_inputs):
    result = product.parent
    baseline = result.parent / "result"
    database = result / "compile_commands.json"
    need(result != baseline and product == result / "rust-raw" and source == baseline / "source",
         "product requires the live sibling baseline result/source and its own rust-raw")
    receipt = translation_receipt(result, tool, COMBINED_FLAGS, "combined product")
    baseline_receipt = translation_receipt(baseline, tool, PROBE_FLAGS, "baseline")
    need(receipt["paired_source_root"] == str(source) and "paired_source_root" not in baseline_receipt,
         "combined product must use the live unpaired baseline source root")
    need(all(receipt[key] == baseline_receipt[key] for key in ("source", "input_sha256", "header_sha256")),
         "combined product source identity differs from baseline receipt")
    original = Path(receipt["source"])
    need(original.is_absolute() and original.resolve() == original and original.is_dir()
         and original != source, "live configured source tree required")
    for root in (original, source):
        native_files = [path for directory in ("libs/vkd3d-shader", "libs/vkd3d-common")
                        for path in sorted((root / directory).glob("*.c"))]
        need({str(path.relative_to(root)): sha(path.read_bytes()) for path in native_files} == receipt["input_sha256"],
             "all24 sources differ from product receipt: " + str(root))
    headers = {
        str(path): sha(path.read_bytes())
        for directory in (source / "include", source / "libs",
                          original.parent / "hdr/include", original.parent / "spv/include")
        for path in directory.rglob("*.h")
    }
    need(headers == receipt["header_sha256"], "live product header inventory differs from receipt")
    for path, digest in native_inputs.items():
        recorded = receipt["input_sha256"].get(path, headers.get(str(source / path)))
        need(recorded == digest, "observed oracle input differs from product receipt: " + path)
    entries = compilation_entries(source, original, clang)
    database_bytes = database.read_bytes()
    need(database_bytes == (baseline / "compile_commands.json").read_bytes(),
         "combined product compile database differs from baseline bytes")
    need(loads(database_bytes) == entries, "live all24 compile database differs from source and clang binding")
    require_syntax(baseline_receipt, baseline, entries)
    require_syntax(receipt, result, entries)
    raw_files = source_manifest(product)
    need(raw_files == receipt["raw_sha256"], "whole raw Rust product inventory differs from receipt")
    expected_units = {
        f"src/{Path(name).parent.name.replace('-', '_')}/{Path(name).stem.replace('.', '_')}.rs"
        for name in UNITS
    }
    need(expected_units <= raw_files.keys()
         and sorted(name for name in raw_files if name.endswith(".rs")) == sorted(receipt["rust_files"]),
         "raw Rust product must contain all24 emitted modules")
    verify_cursor_tool(tool, member_name_product=True, block_name_product=True)
    tool_digest = sha(tool.read_bytes())
    need(receipt["transpiler_sha256"] == {"before": tool_digest, "after": tool_digest},
         "combined product transpiler bytes differ across execution and live verification")
    print(f"verified product tool: {tool} SHA-256 {tool_digest}")
    print(f"identical all24 product and baseline compile databases: SHA-256 {sha(database_bytes)}")
    print(f"product raw file inventory: {len(raw_files)} files, SHA-256 {sha(json.dumps(raw_files, sort_keys=True).encode())}")
    modules = []
    for name in RUST_MODULES:
        body = (product / name).read_bytes()
        need(sha(body) == raw_files[name], "emitted Rust changed after receipt verification: " + name)
        print(f"emitted input: {name} SHA-256 {raw_files[name]}")
        modules.append(body.decode())
    return modules


def rust_type(source, name, kind="struct"):
    return rust_item(source, name, kind)[2]


def rust_fn(source, name):
    anchor = re.findall(r'^(?:pub(?:\([^)]*\))? )?unsafe extern "C" fn ' + name + r'\(', source, re.M)
    need(len(anchor) == 1, "unique emitted Rust function: " + name)
    definition = extract_function(source, anchor[0])
    if source[:source.index(definition)].endswith("#[unsafe(no_mangle)]\n"):
        definition = "#[unsafe(no_mangle)]\n" + definition
    return definition


def externs(source, names):
    declarations = []
    for name in names:
        matches = re.findall(r"^    unsafe fn " + name + r"\([\s\S]*?;", source, re.M)
        need(len(matches) == 1, "unique emitted extern: " + name)
        declaration = matches[0]
        if name in ("malloc", "realloc"):
            declaration = f'    #[link_name = "probe_{name}"]\n' + declaration
        declarations.append(declaration)
    return 'unsafe extern "C" {\n' + "\n".join(declarations) + "\n}"


def product_program(ir, main, memory):
    target = rust_fn(ir, SYMBOL)
    need("c2rust_args" not in target and "C2RustBlockName" in target and "..." not in target,
         "product target must have the fixed block-name signature")
    formats = rust_type(ir, "C2RustBlockName", "enum")
    need("#[repr(u8)]" in ir[:ir.index(formats)].splitlines()[-4:],
         "emitted block-name enum must have fixed u8 representation")
    formats = "#[repr(u8)]\n" + formats
    ir_types = [rust_type(ir, name) for name in (
        "cf_flattener", "vkd3d_result", "vkd3d_shader_location", "vkd3d_shader_instruction_array",
        "vkd3d_string_buffer",
    )]
    # These pointer-only fields are never dereferenced in the extracted function.
    opaque = "\n".join("struct " + name + ";" for name in (
        "vsir_program", "vkd3d_shader_instruction", "cf_flattener_info",
    ))
    arms = "\n".join(f"        {i} => C2RustBlockName::{variant}," for i, variant in enumerate(VARIANTS))
    offsets = ", ".join(f"::core::mem::offset_of!(cf_flattener, {field})" for field in STATE_FIELDS)
    ir_wrapper = f"""
unsafe extern "C" {{
    fn probe_report_layout(size: usize, alignment: usize, names: usize, capacity: usize, count: usize);
}}
#[unsafe(no_mangle)]
unsafe extern "C" fn probe_layout() {{
    probe_report_layout(::core::mem::size_of::<cf_flattener>(),
                        ::core::mem::align_of::<cf_flattener>(), {offsets});
}}
#[unsafe(no_mangle)]
unsafe extern "C" fn probe_call(state: *mut ::core::ffi::c_void, block: u32, kind: u32, first: u32, second: u32) {{
    let kind = match kind {{
{arms}
        _ => unreachable!(),
    }};
    cf_flattener_create_block_name(state.cast(), block, kind, first, second);
}}
"""
    ir_externs = ["vkd3d_array_reserve", "vkd3d_string_buffer_init", "memset"]
    if re.search(r"\bmemcpy\s*\(", target):
        ir_externs.append("memcpy")
    ir_body = "\n".join((externs(ir, ir_externs), rust_type(ir, "size_t", "type"),
                         *ir_types, opaque, formats, target, ir_wrapper))
    main_body = "\n".join((
        externs(main, ("malloc", "memset", "vkd3d_array_reserve", "vkd3d_debug_channel_printf")),
        *(rust_type(main, name, "type") for name in ("size_t", "uint8_t")),
        *(rust_type(main, name) for name in ("vkd3d_string_buffer", "vkd3d_debug_class", "vkd3d_debug_channel")),
        rust_type(main, "vkd3d_debug_class", "impl"),
        *(rust_type(main, name, "const") for name in ("VKD3D_DEBUG_ENV_NAME", "r#true", "r#false")),
        *(rust_type(main, name, "static mut") for name in (
            "vkd3d_debug_channel_default", "vkd3d_debug_channel__vkd3d")),
        *(rust_fn(main, name) for name in (
            "vkd3d_malloc", "vkd3d_string_buffer_init", "vkd3d_string_buffer_resize")),
    ))
    reallocation = externs(memory, ("realloc",)).splitlines()[2]
    need(memory.count(reallocation) == 1, "unique allocator hook in emitted memory module")
    memory = memory.replace(reallocation, '    #[link_name = "probe_realloc"]\n' + reallocation, 1)
    return f"""#![no_main]
mod vkd3d_common {{ mod memory {{
{memory}
}} }}
mod vkd3d_shader {{
    mod vkd3d_shader_main {{
{main_body}
    }}
    mod ir {{
{ir_body}
    }}
}}
"""


def verify_native_trace(data, native):
    lines = native.splitlines()
    rows = [tuple(map(int, line.split())) for line in data.splitlines()]
    need(len(lines) == len(rows) + 1 and lines[0].startswith(b"layout "), "native trace covers every call and layout")
    required = {
        (1, 1, 5, 99, 0, 0): ("R:32:0:1 M:16:0:2 T:1:1:4 2:", "loop99_continue"),
        (1, 1, 5, 100, 0, 0): ("R:32:0:1 M:16:0:2 R:32:2:3 T:1:1:4 3:", "loop100_continue"),
        (1, 1, 8, MAX_U32, MAX_U32, 0): (
            "R:32:0:1 M:16:0:2 R:32:2:3 T:1:1:4 3:", "switch4294967295_case4294967295"),
        (0, 8, 8, MAX_U32, MAX_U32, 1): (
            "R:64:1:1 E:vkd3d_realloc:Out of memory, size 64. T:1:1:4 2:", "branch1_merge"),
        (0, 8, 5, 17, 0, 0): (
            "R:64:1:3 M:16:0:4 T:3:8:8 2:6272616e6368315f6d6572676500 0 0 0 0 0 0 4:",
            "loop17_continue"),
        (1, MAX_U32, 8, MAX_U32, MAX_U32, 1): (
            "R:34359738368:0:0 E:vkd3d_realloc:Out of memory, size 34359738368. T:0:0:0", None),
        (1, 1, 8, MAX_U32, MAX_U32, 3): (
            "R:32:0:1 M:16:0:2 R:32:2:2 E:vkd3d_realloc:Out of memory, size 32. "
            "E:vkd3d_string_buffer_resize:Failed to grow buffer. T:1:1:4 2:", ""),
    }
    for (row, *fields), line in zip(rows, lines[1:]):
        index, trace = line.decode().split(" ", 1)
        need(int(index) == row, f"native trace row ID differs at {row}")
        expected = required.pop(tuple(fields), None)
        if expected is not None:
            prefix, name = expected
            expected_trace = prefix if name is None else prefix + name.encode().hex() + "00"
            need(trace == expected_trace, f"native oracle invariant failed at {row}")
    need(not required, "native trace misses an allocation boundary")


def compare_trace(native, product):
    native_rows, product_rows = native.splitlines(), product.splitlines()
    for i, (expected, actual) in enumerate(zip(native_rows, product_rows)):
        need(actual == expected, f"trace mismatch at line {i + 1}\nC: {expected!r}\nRust: {actual!r}")
    need(len(product_rows) == len(native_rows), "product trace line count differs from native")


def compare_product(modules, work, harness, native, data):
    rust = work / "product.rs"
    rust.write_text(product_program(*modules))
    for opt in (0, 3):
        executable = work / f"product-{opt}"
        command = ["rustc", "+1.95.0", "--edition=2024", "-A", "warnings", "-C", f"opt-level={opt}",
                   "-C", f"link-arg={harness}", rust, "-o", executable]
        print("Rust compile: " + shlex.join(map(str, command)))
        run(command)
        compare_trace(native, run([executable], data))
        print(f"emitted Rust opt-level={opt}: matched native trace")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True, help="captured native shader source root")
    parser.add_argument("--product-raw", type=Path, help="emitted Rust tree with an adjacent transpiler result.json")
    parser.add_argument("--c2rust", type=Path, help="verified c2rust-transpile executable for live product evidence")
    args = parser.parse_args()
    if bool(args.product_raw) != bool(args.c2rust):
        parser.error("--product-raw and --c2rust are required together")
    clang_path = shutil.which(os.environ.get("CC", "clang"))
    need(clang_path is not None, "configured oracle compiler is unavailable")
    clang = Path(clang_path).resolve()
    print(run([clang, "--version"]).decode().strip())
    data = cases()
    source = args.source.resolve()
    with TemporaryDirectory(prefix="block-name-state-") as directory:
        work = Path(directory)
        trace, harness, native_inputs = native_trace(source, work, data, clang)
        verify_native_trace(data, trace)
        for path, digest in sorted(native_inputs.items()):
            print(f"native input: {path} SHA-256 {digest}")
        print(f"native corpus: {len(data.splitlines())} calls, SHA-256 {sha(data)}")
        print(f"native trace: SHA-256 {sha(trace)}", flush=True)
        if args.product_raw:
            modules = emitted_sources(args.product_raw.resolve(), source, args.c2rust.resolve(), clang, native_inputs)
            print(run(["rustc", "+1.95.0", "-vV"]).decode().strip())
            compare_product(modules, work, harness, trace, data)


if __name__ == "__main__":
    main()
