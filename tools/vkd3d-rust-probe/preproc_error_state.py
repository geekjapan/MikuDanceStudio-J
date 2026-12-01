"""Compare the observed preproc_error_ diagnostic state with emitted stable Rust."""
import argparse
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.dont_write_bytecode = True

from block_name_state import (COMBINED_FLAGS, PROBE_FLAGS, compare_trace, externs, require_syntax, run,
                              rust_fn, rust_type, translation_receipt)
from full_compiler import UNITS, source_manifest, verify_cursor_tool
from member_name_lowering import extract_function, loads, need, sha
from member_name_state import REMOVED
from probe import compilation_entries


PARSER = "libs/vkd3d-shader/preproc.tab.c"
MAIN = "libs/vkd3d-shader/vkd3d_shader_main.c"
DEBUG = "libs/vkd3d-common/debug.c"
MEMORY = "libs/vkd3d-common/memory.c"
NATIVE_UNITS = (PARSER, MAIN, DEBUG, MEMORY, "libs/vkd3d-shader/preproc.yy.c", "libs/vkd3d-shader/checksum.c")
HARNESS = Path(__file__).resolve().with_name("fixtures") / "preproc-error-state" / "harness.c"
SYMBOL = "preproc_error_"
NATIVE_ANCHOR = "static void VKD3D_PRINTF_FUNC(5, 6) " + SYMBOL + "("
LAYOUT = (
    ("preproc_ctx", ("message_context", "error")),
    ("vkd3d_shader_message_context", ("log_level", "messages")),
    ("vkd3d_string_buffer", ("buffer", "buffer_size", "content_size")),
    ("vkd3d_shader_location", ("source_name", "line", "column")),
)
SITES = (
    ("preproc_yyparse", "ERROR_DIRECTIVE", "Error directive.", None),
    ("preproc_yyparse", "ERROR_DIRECTIVE", "Error directive: %s", "(yyvsp[-1].string)"),
    ("preproc_yyparse", "INCLUDE_FAILED", "Failed to open %s.", "(yyvsp[-1].string)"),
    ("preproc_yyerror", "INVALID_SYNTAX", "%s", "string"),
)


def direct_wrappers(mixed):
    arms = []
    for i, (function, error, fmt, value) in enumerate(SITES):
        args = f'ctx, loc, VKD3D_SHADER_ERROR_PP_{error}, "{function}", "{fmt}"'
        if value:
            args += ", arg"
        arms.append(f"        case {i}: preproc_error_({args}); break;")
    if mixed:
        arms = ["    probe_rust_call(ctx, loc, kind, arg);"]
    else:
        arms = ["    switch (kind)", "    {", *arms, "        default: abort();", "    }"]
    wrapper = """
void probe_call(struct preproc_ctx *ctx, const struct vkd3d_shader_location *loc, unsigned int kind, const char *arg)
{
""" + "\n".join(arms) + "\n}\n"
    if mixed:
        return wrapper

    layout = []
    for name, fields in LAYOUT:
        offsets = ", ".join(f"offsetof(struct {name}, {field})" for field in fields)
        layout.append(f'    probe_report_layout("{name}", sizeof(struct {name}), _Alignof(struct {name}),'
                      f' (const size_t[]){{{offsets}}}, {len(fields)});')
    return wrapper + """
void probe_report_layout(const char *, size_t, size_t, const size_t *, size_t);
void probe_layout(void)
{
""" + "\n".join(layout) + "\n}\n"


def parser_unit(source, work, mixed=False):
    original = source / PARSER
    body = original.read_text()
    need(body.count(NATIVE_ANCHOR) == 1, "unique native preproc_error_ definition required")
    need("ctx->error = true;" in extract_function(body, NATIVE_ANCHOR), "native preproc_error_ state assignment missing")
    calls = re.findall(r'^[ \t]+preproc_error\(ctx, (.*?), VKD3D_SHADER_ERROR_PP_(\w+), "(.*?)"(?:, (.*))?\);$',
                       body, re.M)
    expected = [("loc" if function == "preproc_yyerror" else "&(yyloc)", error, fmt, value or "")
                for function, error, fmt, value in SITES]
    need(sorted(calls) == sorted(expected), "exact native preproc_error_ call sites required")
    need(len(re.findall(r"\bpreproc_error\(", body)) == len(SITES) + 1, "unrecognized native preproc_error call")
    parser = work / "parser.c"
    if mixed:
        for i, (location, error, fmt, argument) in enumerate(expected):
            args = f'ctx, {location}, VKD3D_SHADER_ERROR_PP_{error}, "{fmt}"'
            if argument:
                args += ", " + argument
            old = "preproc_error(" + args + ");"
            need(body.count(old) == 1, "exact native parser dispatch site required: " + old)
            body = body.replace(old, f"probe_rust_call(ctx, {location}, {i}, {argument or 'NULL'});")
        prefix = """
#include <stddef.h>
#include "preproc.h"
void probe_rust_call(struct preproc_ctx *, const struct vkd3d_shader_location *, unsigned int, const char *);
"""
        parser.write_text(prefix + body + direct_wrappers(mixed))
    else:
        parser.write_text(f'#include <stddef.h>\n#include "{original}"\n' + direct_wrappers(mixed))
    return parser


def compile_object(command, output, dependencies):
    depfile = output.with_suffix(".d")
    command = [*command, "-MMD", "-MF", depfile, "-MT", "oracle", "-o", output]
    print("native compile: " + shlex.join(map(str, command)))
    run(command)
    target, separator, paths = depfile.read_text().replace("\\\n", " ").partition(":")
    need(target == "oracle" and separator, "invalid oracle dependency rule")
    dependencies.update(Path(path).resolve() for path in shlex.split(paths))


def native_objects(source, original, work, cc, mixed=False):
    parser = parser_unit(source, work, mixed)
    # Compile whole native translation units and let the linker retain the public preprocess closure.
    entries = compilation_entries(source, original, cc, [source / unit for unit in NATIVE_UNITS])
    dependencies = set()
    objects = []
    for entry in entries:
        name = Path(entry["file"]).name
        input_path = parser if name == "preproc.tab.c" else entry["file"]
        output = work / (name + ".o")
        flags = ["-O0", "-ffunction-sections", "-fdata-sections", "-Drealloc=probe_realloc"]
        compile_object([*entry["arguments"][:-2], *flags, "-c", input_path], output, dependencies)
        objects.append(output)
    harness = work / "harness.o"
    flags = ["-DPROBE_RUST"] if mixed else []
    compile_object([*entries[0]["arguments"][:-2], *flags, "-O0", "-c", HARNESS], harness, dependencies)
    dependencies.update(source / unit for unit in NATIVE_UNITS)
    inputs = {str(path): sha(path.read_bytes()) for path in sorted(dependencies) if not path.is_relative_to(work)}
    return [*objects, harness], inputs


def native_executable(cc, work, objects):
    executable = work / "native"
    command = [cc, *objects, "-Wl,-dead_strip" if sys.platform == "darwin" else "-Wl,--gc-sections",
               "-lm", "-pthread", "-o", executable]
    print("native link: " + shlex.join(map(str, command)))
    run(command)
    return executable


def run_trace(executable, debug):
    environment = {key: value for key, value in os.environ.items() if key not in REMOVED}
    environment.update(VKD3D_SHADER_DEBUG=debug, VKD3D_DEBUG=debug)
    environment.pop("VKD3D_SHADER_DUMP_PATH", None)
    result = subprocess.run([executable], capture_output=True, env=environment, check=True, timeout=30)
    need(not result.stderr, f"unexpected diagnostic stderr: {result.stderr!r}")
    return result.stdout


SEED = b"seed|"
REUSE = b"E4001: Error directive: reuse\n"
PUBLIC_DIAGNOSTICS = (
    b"fixture.hlsl:1:1: E4001: Error directive.\n",
    b"fixture.hlsl:1:1: E4001: Error directive:  bytes%\xff\x80X\n",
    b'fixture.hlsl:1:1: E4002: Failed to open "missing%\xff.h".\n',
    b"fixture.hlsl:1:8: E4000: syntax error, unexpected T_NEWLINE, expecting T_IDENTIFIER or T_IDENTIFIER_PAREN\n",
    b'nested.h:1:1: E4002: Failed to open "missing%\xff.h".\n'
    b"fixture.hlsl:2:1: E4001: Error directive:  later\n",
)
ALLOCATIONS = {
    (0, 0, 29, 1): [(58, 1)],
    (1, 0, 16, 0): [(32, 0)],
    (1, 1, 6, 0): [(48, 0), (384, 0)],
    (1, 1, 6, 1): [(48, 1), (384, 0)],
    (1, 1, 6, 2): [(48, 0), (384, 1)],
    (1, 1, 6, 2**32 - 1): [(48, 1), (384, 1), (12, 1)],
}


def direct_diagnostic(kind, where, capacity, fail):
    location = (b"", b"name%\xff:19:23: ", b"name%\xff: ", b"<anonymous>:19:23: ")[where]
    prefix = location + (b"E4001: ", b"E4001: ", b"E4002: ", b"E4000: ")[kind]
    operand = b"byte%\xff\x80X"
    if capacity == 16:
        operand = b""
    elif capacity == 6:
        operand = b"x" * 254 + b"%\xff"
    payload = (b"Error directive.", b"Error directive: " + operand, b"Failed to open " + operand + b".", operand)[kind]
    if capacity == 29:
        return prefix + payload
    if capacity == 6:
        if fail == 1:
            return payload + b"\n"
        if fail == 2:
            return prefix + b"\n"
        if fail == 2**32 - 1:
            return b""
    return prefix + payload + b"\n"


def verify_direct(key, events, debug):
    kind, where, capacity, fail, level = key
    state_index = next(i for i, event in enumerate(events) if event[0] == "state")
    before, state, after = events[:state_index], events[state_index], events[state_index + 1:]
    enabled = bool(level) or debug == "warn"
    diagnostic = direct_diagnostic(kind, where, capacity, fail) if enabled else b""
    logical = SEED + (diagnostic if level else b"")
    physical = SEED + diagnostic
    allocations = ALLOCATIONS.get((kind, where, capacity, fail), []) if enabled else []
    final_capacity = max([capacity] + [size for size, failed in allocations if not failed])
    need(state == ["state", "1", str(len(logical)), str(final_capacity), logical.hex(),
                   str(len(physical)), (physical + b"\0").hex()], f"native state differs: {key}")
    need(after[-1] == ["reuse", "1", str(len(logical + REUSE)), (logical + REUSE + b"\0").hex()],
         f"native rollback or error flag differs after reuse: {key}")
    need(all(event[1] == "1" if event[0] == "log" else event[-1] == "1" for event in after[:-1]),
         f"error flag changed during reuse: {key}")
    expected = []
    for size, failed in allocations:
        expected.append(("alloc", str(size), str(failed)))
        if failed and debug == "warn":
            expected += [
                ("log", b"vkd3d:err:vkd3d:vkd3d_realloc "),
                ("log", f"Out of memory, size {size}.\n".encode()),
                ("log", b"vkd3d:err:vkd3d:vkd3d_string_buffer_resize "),
                ("log", b"Failed to grow buffer.\n"),
            ]
    if debug == "warn":
        expected += [("log", f"vkd3d:warn:vkd3d:{SITES[kind][0]} ".encode()), ("log", diagnostic)]
    need(all(event[1] == "0" if event[0] == "log" else event[-1] == "0" for event in before),
         f"error flag set before diagnostics finished: {key}")
    need([event_summary(event) for event in before] == expected, f"allocation or log order differs: {key}")


def event_summary(event):
    if event[0] == "log":
        return ("log", bytes.fromhex(event[3]) if len(event) == 4 else b"")
    if event[0] == "alloc":
        return tuple(event[:3])
    return tuple(event)


def verify_public(key, events, debug):
    kind, level = key
    if kind == 5:
        code = b"float4 x ; \n\n"
        need(events == [["result", "0", "1", str(len(code)), "0", code.hex()]], "public control output differs")
        return
    diagnostic = PUBLIC_DIAGNOSTICS[kind]
    expected_result = ["result", "-4", "0", "0", str(level)]
    if level:
        expected_result.append((diagnostic + b"\0").hex())
    need(events[-1] == expected_result, f"public failure output differs: {key}")
    expected = []
    if kind == 4:
        expected.append(("open", "1", "1", "0", b"nested.h".hex()))
    if kind in (2, 4):
        expected.append(("open", "1", str(int(kind == 2)), str(int(kind == 4)), b"missing%\xff.h".hex()))
    if debug == "warn":
        function = SITES[kind if kind < 4 else 2][0]
        for i, line in enumerate(diagnostic.splitlines(keepends=True)):
            if i:
                expected.append(("close",))
            expected += [("log", f"vkd3d:warn:vkd3d:{function} ".encode()), ("log", line)]
        expected += [("log", b"vkd3d:warn:vkd3d:preproc_lexer_parse "), ("log", b"Failed to preprocess.\n")]
    elif kind == 4:
        expected.append(("close",))
    need([event_summary(event) for event in events[:-1]] == expected, f"public callback bytes or order differ: {key}")


def verify_native_trace(trace, debug):
    groups = {}
    layouts = []
    for line in trace.decode("ascii").splitlines():
        fields = line.split()
        if fields[0] == "layout":
            layouts.append(fields[1])
            continue
        if fields[0] in ("direct", "public"):
            key = (fields[0], *map(int, fields[1:]))
            need(key not in groups, f"duplicate trace case {key}")
            groups[key] = []
        else:
            groups[key].append(fields)
    need(layouts == [name for name, _ in LAYOUT], "native trace must cover exact ABI layout")
    direct_cases = {(kind, where, 256, 0) for kind in range(4) for where in range(4)} | ALLOCATIONS.keys()
    expected = {("direct", *case, level) for case in direct_cases for level in range(2)}
    expected |= {("public", kind, level) for kind in range(6) for level in range(2)}
    need(groups.keys() == expected, "native corpus must cover exact direct and public cases")
    for (scope, *key), events in groups.items():
        check = verify_direct if scope == "direct" else verify_public
        check(tuple(key), events, debug)
    return groups

RUST_MODULES = (
    "src/vkd3d_shader/preproc_tab.rs",
    "src/vkd3d_shader/vkd3d_shader_main.rs",
    "src/vkd3d_common/debug.rs",
    "src/vkd3d_common/memory.rs",
)
PRODUCT_FLAG = "--lower-preproc-error"


def emitted_sources(product, source, tool, cc, native_inputs):
    result = product.parent
    baseline = source.parent
    need(product == result / "rust-raw" and source == baseline / "source"
         and baseline != result and baseline.parent == result.parent, "paired baseline and product required")
    receipt = translation_receipt(result, tool, (*COMBINED_FLAGS, PRODUCT_FLAG), "preprocessor product")
    baseline_receipt = translation_receipt(baseline, tool, PROBE_FLAGS, "baseline")
    need(receipt["paired_source_root"] == str(source) and "paired_source_root" not in baseline_receipt,
         "preprocessor product must use the live unpaired baseline source root")
    need(all(receipt[key] == baseline_receipt[key] for key in ("source", "input_sha256", "header_sha256")),
         "preprocessor product source differs from baseline")
    original = Path(receipt["source"])
    need(original.is_absolute() and original.resolve() == original and original.is_dir() and original != source,
         "configured original source root required")
    for root in (original, source):
        sources = {str(path.relative_to(root)): sha(path.read_bytes())
                   for parent in ("libs/vkd3d-shader", "libs/vkd3d-common") for path in (root / parent).glob("*.c")}
        need(sources == receipt["input_sha256"], f"all24 sources differ from receipt: {root}")
    headers = {str(path): sha(path.read_bytes())
               for parent in (source / "include", source / "libs", original.parent / "hdr/include",
                              original.parent / "spv/include") for path in parent.rglob("*.h")}
    need(headers == receipt["header_sha256"], "preprocessor product headers differ from receipt")
    for name, digest in native_inputs.items():
        path = Path(name)
        if path == HARNESS:
            continue
        recorded = receipt["input_sha256"].get(path.relative_to(source).as_posix()) if path.is_relative_to(source) else None
        need(digest == (recorded or headers.get(name)), "compiler-observed native input differs from receipt: " + name)
    entries = compilation_entries(source, original, cc)
    database_bytes = (result / "compile_commands.json").read_bytes()
    need(database_bytes == (baseline / "compile_commands.json").read_bytes() and loads(database_bytes) == entries,
         "product and native source compile databases differ")
    require_syntax(baseline_receipt, baseline, entries)
    require_syntax(receipt, result, entries)
    raw = source_manifest(product)
    need(raw == receipt["raw_sha256"], "preprocessor raw product differs from receipt")
    expected_rust = {f"src/{Path(name).parent.name.replace('-', '_')}/{Path(name).stem.replace('.', '_')}.rs"
                     for name in UNITS}
    need(expected_rust <= raw.keys()
         and sorted(name for name in raw if name.endswith(".rs")) == sorted(receipt["rust_files"]),
         "preprocessor raw product must contain all24 emitted modules")
    verify_cursor_tool(tool, member_name_product=True, block_name_product=True, preproc_error_product=True)
    tool_digest = sha(tool.read_bytes())
    need(receipt["transpiler_sha256"] == {"before": tool_digest, "after": tool_digest},
         "preprocessor transpiler bytes differ from receipt")
    modules = []
    for name in RUST_MODULES:
        content = (product / name).read_bytes()
        need(sha(content) == raw[name], f"emitted module changed after receipt verification: {name}")
        print(f"emitted input: {name} SHA-256 {raw[name]}")
        modules.append(content.decode())
    return modules, original


def stable_function(source, name):
    pattern = rf'^(?:pub(?:\([^)]*\))? )?(?:unsafe )?fn {re.escape(name)}(?=[(<])'
    anchors = re.findall(pattern, source, re.M)
    need(len(anchors) == 1, f"unique stable Rust function required: {name}")
    definition = extract_function(source, anchors[0])
    need(not re.search(r"\.\.\.|::core::ffi::VaList", definition), f"unstable cursor in emitted function: {name}")
    return definition


def emitted_calls(parser):
    parser_body = re.findall(r'^pub unsafe extern "C" fn preproc_yyparse\([\s\S]*?^}', parser, re.M)
    need(len(parser_body) == 1, "unique emitted yyparse function required")
    calls = re.findall(r"^[ \t]*preproc_error_\([^;]+;", parser_body[0], re.M)
    need(len(calls) == 3, "exactly three emitted yyparse call expressions required")
    result = []
    for _, error, fmt, _ in SITES[:3]:
        matches = [call for call in calls if f"VKD3D_SHADER_ERROR_PP_{error}" in call and f'b"{fmt}\\0"' in call]
        need(len(matches) == 1 and matches[0].count("&raw mut yyloc") == 1,
             "exact emitted parser call required: " + fmt)
        # The wrapper borrows the same raw C location, or NULL for direct tests.
        result.append(matches[0].strip().replace("&raw mut yyloc", "loc"))
    return result


def emitted_type(source, kind, name):
    visibility = f"pub(crate) {kind} {name}"
    public = f"pub {kind} {name}"
    lookup = source.replace(visibility, public, 1)
    item = rust_type(lookup, name, kind)
    # rust_type already retains attributes for structs.
    if kind in ("enum", "union"):
        prefix = lookup[:lookup.index(item)]
        attributes = re.search(r"(?:^#\[[^\n]+\]\n)+\Z", prefix, re.M)
        if attributes:
            item = attributes[0] + item
    return item.replace(public, visibility, 1) if lookup != source else item


def common_debug_types(source):
    return [
        *(rust_type(source, name) for name in ("vkd3d_debug_class", "vkd3d_debug_channel")),
        rust_type(source, "vkd3d_debug_class", "impl"),
        rust_type(source, "uint8_t", "type"),
    ]


def shader_types(source):
    return [
        *(rust_type(source, name) for name, _ in LAYOUT[1:]),
        *(rust_type(source, name, kind) for name in ("vkd3d_shader_log_level", "vkd3d_shader_error")
          for kind in ("struct", "impl")),
    ]


def native_channel_globals(source):
    return [
        rust_type(source, "VKD3D_DEBUG_ENV_NAME", "const"),
        *(rust_type(source, name, "static mut") for name in (
            "vkd3d_debug_channel__vkd3d", "vkd3d_debug_channel_default")),
    ]


def product_program(parser, main, debug, memory):
    target = stable_function(parser, SYMBOL)
    need("C2RustPromoted" in target and "c2rust_preproc_vkd3d_shader_verror" in target,
         "product target must use the fixed emitted diagnostic path")
    syntax_error = rust_fn(parser, "preproc_yyerror")
    need("C2RustPromoted" in syntax_error and syntax_error.count("preproc_error_(") == 1,
         "emitted syntax error caller must use the fixed emitted diagnostic path")
    calls = emitted_calls(parser)
    need("C2RustPromoted" in calls[1] and "C2RustPromoted" in calls[2],
         "emitted directive and include callers must use typed operands")
    cases = "\n".join(f"        {i} => {{ {call} }}," for i, call in enumerate(calls))
    layout = []
    for name, fields in LAYOUT:
        offsets = ", ".join(f"::core::mem::offset_of!({name}, {field})" for field in fields)
        layout.append(f'    probe_report_layout(c"{name}".as_ptr(), ::core::mem::size_of::<{name}>(),'
                      f' ::core::mem::align_of::<{name}>(), [{offsets}].as_ptr(), {len(fields)});')
    wrappers = f"""
unsafe extern "C" {{
    fn probe_report_layout(name: *const ::core::ffi::c_char, size: usize, align: usize,
                           offsets: *const usize, count: usize);
}}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn probe_layout() {{
{chr(10).join(layout)}
}}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn probe_rust_call(
    ctx: *mut preproc_ctx,
    loc: *const vkd3d_shader_location,
    kind: u32,
    arg: *const ::core::ffi::c_char,
) {{
    let values = [PREPROC_YYSTYPE {{ string: arg.cast_mut() }}, PREPROC_YYSTYPE {{ integer: 0 }}];
    let yyvsp = values.as_ptr().add(1);
    match kind {{
{cases}
        3 => preproc_yyerror(loc, ::core::ptr::null_mut(), ctx, arg),
        _ => unreachable!(),
    }}
}}
"""
    function_state = rust_type(parser, "preproc_func_state")
    state_type = re.findall(r"^    pub state: (C2Rust_Unnamed(?:_\d+)?),$", function_state, re.M)
    need(len(state_type) == 1, "emitted parser function-state enum required")
    parser_parts = [
        *shader_types(parser),
        *(rust_type(parser, name) for name in (
            "preproc_ctx", "rb_tree", "rb_entry", state_type[0], "parse_arg_names")),
        function_state,
        *(rust_type(parser, name, "type") for name in ("size_t", "rb_compare_func", "uint32_t")),
        rust_type(parser, "r#true", "const"),
        emitted_type(parser, "union", "PREPROC_YYSTYPE"),
        # Pointer-only fields outside the captured closure.
        *(f"struct {name};" for name in (
            "preproc_file", "preproc_expansion", "preproc_macro", "preproc_text", "vkd3d_shader_preprocess_info")),
        target, syntax_error, wrappers,
    ]
    main_parts = [
        *shader_types(main), *common_debug_types(main), *native_channel_globals(main),
        externs(main, ("vkd3d_debug_channel_get_flags",)),
        rust_type(main, "size_t", "type"),
        *(rust_type(main, name, "const") for name in ("r#true", "r#false")),
        *(stable_function(main, "c2rust_preproc_" + name) for name in (
            "vkd3d_shader_verror", "vkd3d_string_buffer_printf", "vkd3d_string_buffer_vprintf",
            "vkd3d_string_buffer_resize")),
    ]
    debug_parts = [
        *common_debug_types(debug),
        externs(debug, ("gettid",)),
        rust_type(debug, "__pid_t", "type"),
        # Native debug.c retains the getenv and flag parsing closure used by both paths.
        """struct FILE;
unsafe extern "C" {
    static mut stderr: *mut FILE;
    fn vkd3d_debug_channel_get_flags(channel: *mut vkd3d_debug_channel,
                                    name: *const ::core::ffi::c_char) -> u8;
}""",
        rust_type(debug, "debug_class_names", "static mut"),
        emitted_type(debug, "enum", "C2RustPromoted"),
        emitted_type(debug, "union", "C2RustVaSlot"),
        emitted_type(debug, "struct", "C2RustVaList"),
        emitted_type(debug, "type", "C2RustPreprocLogCallback"),
        rust_type(debug, "log_callback", "static mut").replace("PFN_vkd3d_log", "C2RustPreprocLogCallback"),
        *(stable_function(debug, "c2rust_preproc_" + name) for name in (
            "vkd3d_debug_channel_printf", "vkd3d_dbg_output", "vkd3d_dbg_voutput", "with_va_list",
            "vsnprintf", "vfprintf")),
        """#[unsafe(no_mangle)]
pub unsafe extern "C" fn probe_set_rust_callback(callback: C2RustPreprocLogCallback) {
    log_callback = callback;
}""",
    ]
    memory_parts = [
        *common_debug_types(memory), *native_channel_globals(memory),
        externs(memory, ("realloc",)), rust_type(memory, "size_t", "type"),
        *(rust_type(memory, name, "const") for name in ("r#true", "r#false")),
        *(stable_function(memory, "c2rust_preproc_" + name) for name in ("vkd3d_array_reserve", "vkd3d_realloc")),
    ]
    preproc, shader_main, debug_body, memory_body = map(
        "\n".join, (parser_parts, main_parts, debug_parts, memory_parts))
    return f"""#![no_main]
mod src {{
    pub(crate) mod vkd3d_shader {{
        pub(crate) mod preproc_tab {{ {preproc} }}
        pub(crate) mod vkd3d_shader_main {{ {shader_main} }}
    }}
    pub(crate) mod vkd3d_common {{
        pub(crate) mod debug {{ {debug_body} }}
        pub(crate) mod memory {{ {memory_body} }}
    }}
}}
"""


def report_trace(label, trace):
    sections = {"direct": [], "public": []}
    scope = None
    for line in trace.splitlines(keepends=True):
        heading = line.split()[0].decode()
        if heading in sections:
            scope = heading
        if scope:
            sections[scope].append(line)
    print(f"{label}: all SHA-256 {sha(trace)}, direct SHA-256 {sha(b''.join(sections['direct']))}, "
          f"public SHA-256 {sha(b''.join(sections['public']))}")


def compare_product(modules, header_source, original, cc, rustc, work, native):
    version = run([*rustc, "-vV"]).decode()
    need("host: x86_64-unknown-linux-gnu\n" in version and re.search(r"^release: \d+\.\d+\.\d+$", version, re.M),
         "the emitted diagnostic cursor requires stable Rust on x86_64 Linux GNU")
    print(version.strip())
    mixed = work / "mixed"
    mixed.mkdir()
    objects, _ = native_objects(header_source, original, mixed, cc, mixed=True)
    rust = work / "product.rs"
    rust.write_text(product_program(*modules))
    for opt in (0, 3):
        executable = work / f"product-{opt}"
        command = [*rustc, "--edition=2024", "-A", "warnings", "-C", f"opt-level={opt}",
                   "-C", f"linker={cc}", "-C", "link-arg=-Wl,--gc-sections", "-C", "link-arg=-lm",
                   "-C", "link-arg=-pthread"]
        for obj in objects:
            command += ["-C", f"link-arg={obj}"]
        command += [rust, "-o", executable]
        print("Rust compile: " + shlex.join(map(str, command)))
        run(command)
        for debug, trace in native.items():
            product_trace = run_trace(executable, debug)
            compare_trace(trace, product_trace)
            report_trace(f"matched native, emitted Rust direct and mixed C/Rust public opt-level={opt} debug={debug}",
                         product_trace)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True, help="configured native shader source")
    parser.add_argument("--original", type=Path, help="original source root for a paired translation")
    parser.add_argument("--show-trace", action="store_true")
    parser.add_argument("--product-raw", type=Path)
    parser.add_argument("--c2rust", type=Path)
    parser.add_argument("--rustc", type=Path, help="explicit stable rustc executable")
    args = parser.parse_args()
    if bool(args.product_raw) != bool(args.c2rust):
        parser.error("--product-raw and --c2rust are required together")
    if args.product_raw and not args.original:
        parser.error("--product-raw requires the paired --original source")
    cc_path = shutil.which(os.environ.get("CC", "clang"))
    need(cc_path is not None, "configured oracle C compiler is unavailable")
    cc = Path(cc_path).resolve()
    print(run([cc, "--version"]).decode().strip())
    source = args.source.resolve()
    original = args.original.resolve() if args.original else source
    with TemporaryDirectory(prefix="preproc-error-state-") as directory:
        work = Path(directory)
        objects, inputs = native_objects(source, original, work, cc)
        for path, digest in inputs.items():
            print(f"native input: {path} SHA-256 {digest}")
        native = native_executable(cc, work, objects)
        native_traces = {}
        for debug in ("none", "warn"):
            trace = run_trace(native, debug)
            native_traces[debug] = trace
            groups = verify_native_trace(trace, debug)
            report_trace(f"native debug={debug}, {len(groups)} cases", trace)
            if args.show_trace:
                print(trace.decode(), end="")
        if args.product_raw:
            modules, receipt_original = emitted_sources(
                args.product_raw.resolve(), source, args.c2rust.resolve(), cc, inputs)
            need(receipt_original == original, "native original source differs from stable product")
            rustc = [str(args.rustc)] if args.rustc else ["rustc", "+1.95.0"]
            compare_product(modules, source, original, cc, rustc, work, native_traces)


if __name__ == "__main__":
    main()
