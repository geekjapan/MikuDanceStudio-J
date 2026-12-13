# Compiler-owned diagnostic common plan

`--diagnostic-common-plan` preserves the existing `transpile()` entry point and shared preparation and emitter. It prepares every C compilation command before applying emission filters. The original typed contexts are consumed once. Native buffer snapshots, effective commands, link domain, target widths and same-export AST identity bind the immutable plan before AST transformations. Definition, declaration and enclosing Call lookups execute in the existing converters.

The plan records existing emission or Deferred. It has no lowering permission. Unknown original types, signatures, attributes, visibility, cursor dataflow, aliases and escapes remain blockers. The Python inventory remains `inventory_only`; it does not authorize compiler semantics.

The initial diagnostic publication mode requires a Linux compiler host with `renameat2(RENAME_NOREPLACE)`, `--fail-on-error` and a new `--output-dir`. It refuses existing roots, encoded link or assembly database rows, ambiguous commands, colliding selected output paths, postprocessing, definition refactoring and relative dependency paths. These are compiler-host and output-layout limits. They do not describe generated target ABI support. Shell command strings require an explicit `arguments` array. Response-file arguments and the argument separator `--` are also refused because they need a separate effective-argument binding. Existing optional preprocessing for declaration maps still uses a second native `Tool.run()`.

The hosted `shader-format-facts.yml` gate uses Rust 1.95.0 and LLVM18. It discovers and runs `closed_variadic_plan_` tests against real native contexts and emission. Its full24 gate retains the complete compiler plan, source and tool receipts, all blocker reasons, export/import traces and measured process resources. It compares all generated Rust and TOML build bytes with the flag off and on. Boundary controls exercise publication refusal after native intake and conversion failure.

Run the hosted collector after the existing untouched full24 report run:

```sh
python3 -B tools/vkd3d-rust-probe/check_common_plan.py \
  --tool "$TOOL/bin/c2rust-transpile" \
  --database "$RESULT/compile_commands.json" \
  --output "$EVIDENCE/common-plan"
```

Compiler tests, full24 resource acceptance and byte equality require actual hosted execution. Source checks do not establish stable Rust build, cursor CFG analysis, native ABI, callbacks, CMP, four-host runtime or product integration. A hosted OOM fails this candidate and requires a storage-design decision. It does not permit a smaller command universe.

Prepared native intake uses schema 3 with a version 1 invocation envelope. The ordinary report path keeps schema 2. The envelope contains the actual command selected from the private native compilation database, parser-selected arguments and the expected result of the native argument-adjustment pipeline. One typed compiler boundary binds this evidence to the intended row and extra arguments, checks the target and regenerated cc1 invocation, rejects all native unsupported reasons, and requires complete physical-buffer, builtin-buffer, AST-source and lexer coverage. A separate prepared-only FFI entry rejects a failed native `Tool.run()`, including recoverable diagnostics with a structurally valid AST.

`PreparedProgram` owns the output transaction and publication. Its final commit checks every captured physical source, including units excluded from emission. When a filter excludes all units, a successful commit publishes only the complete diagnostic report after that check. A changed source refuses publication. The transaction and its publish method are private to the program module; the driver cannot publish after an early return.

Hosted native controls include recoverable `#error`, modules and VFS-overlay refusals after a legal baseline, coordinated metadata negatives, source changes in filtered and unemitted units, and report-only filter-zero publication. Test names and successful executions are compared with the definitions in applied source. The separate `arm64-ordinary-types` job checks the actual patched ordinary tool source on an Ubuntu ARM64 host with `DOCS_RS=1`. It skips native exporter building and proves typing only; it does not execute the exporter, test native ABI or replace the LLVM18/full24 gates. All new hosted checks require an actual run before acceptance.

## 全24単位のメモリ使用量を確認する

`closed-variadic-plan.json` はスキーマ1の単一の JSON で、宣言・呼び出しは
それぞれ1レコードずつ改行して書き出す。コンパイラは翻訳単位ごとに完全な
修飾型の展開結果を共有する。深さや残りの展開回数に依存する部分木は共有しない。
全単位のシンボル解決・再束縛が終わってから出力を始め、書き込みやフラッシュに
失敗した場合は一時ディレクトリを公開しない。検査はこの改行形式のまま行う。
整形し直したファイルを入力に使うと区切りの検査で失敗する。

Linux では上記の検査コマンドを実行するシェルで `ulimit -v 12582912` を設定すると、
子プロセスを含む各プロセスの仮想アドレス空間を12 GiBに制限できる。
`on.diagnostics.jsonl` の最終行の `wait4_resource.max_rss` は子プロセスの
ピーク常駐メモリを KiB 単位で示す。入力は分割せず、全24単位の取り込みと出力の
回数、生成物の一致、未分類の定義、失敗時に出力が公開されないことを合わせて確認する。
