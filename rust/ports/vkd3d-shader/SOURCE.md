# Rust 移植の変更履歴

2026-12-12 に内部の必須ポインターを参照前に検査するよう変更した。FX と TX の先頭ワードは入力範囲を確認し、非整列読み出しを使う。内部の不変条件に違反した場合、C ABI の境界ではプロセスが停止することがある。

2026-12-12 に 031e0857f384ee774de3a67d0593d21729003f80 の ARM64 用配布物から派生。Linux x86-64 の可変長引数と再試行時のカーソル複製、CMP のゼロ定数と型の生成順、シェーダーモデル 1〜3 の pow の定数畳み込み、診断用バイトの符号処理を変更した。以下のハッシュと実行結果は変更前の ARM64 版に属する。現在の入力は SOURCE-SHA256SUMS に記録している。

# Linux ARM64 source provenance

The package contains the emitted Rust source for the Linux ARM64 GNU
original-input profile of vkd3d 2.1. The release receipt for that input records
48 equal results and two expected rejections against each of the retained GCC
and freshly compiled Clang libraries. It records the callback check and the
match of 23 versioned public shader exports in the linked shared library.

The package copies all 26 compiled Rust inputs byte for byte. It replaces only
the generated package wiring. Cargo uses a relative path to the admitted
C2Rust bitfield sources, and compiles the standalone static library directly.
The generated empty build script is omitted. The lockfile preserves the exact
dependency versions and checksums. The accepted local
`c2rust-bitfields-derive` 0.22.1 source differs from the published 0.22.1 source,
so this port retains both bitfield crates from the compiler checkout used to
build the accepted archive.

| Input or evidence | SHA-256 |
| --- | --- |
| vkd3d 2.1 upstream source archive | `7510146aff2adfb4ae07ab890701a607e5ff7c66e57100cfc9f630ec92eeda6a` |
| Original C compilation units | `0d57eabc4d7df3c52a3e7ce5665d10be781e1a46fa65b91b3844ba7a50fec1bf` |
| Compiled emitted Rust inputs | `7298b39cb10f16ed496177b9992fe83c350dfddb98528b9ef59d269b323813cb` |
| Accepted generated Cargo.lock | `ae2373804fbf7a4b7ac3b45d3e5320c165b2d30c70466b7f13f05486fedf0f5f` |
| Linux ARM64 release receipt | `a504ba9c48dc967b849005228e674f1c3f8ff163e3770e2c471fdd54a0340e4c` |
| Base stable lowering patch | `462976318a3f0b7b0dc2d155b506ef35ac995003ca7ca68855a80f39420db20a` |
| Linux ARM64 lowering delta | `c333c74ba36a9ebfd54176008edba7b48ebddd1f041ee6f5fbb916f99083dd50` |
| Linux ARM64 transpiler | `e6718cb8706bc4ce10d8d51a9bc69d83bef836189099da2210647282bb831364` |
| Exact ARM64 compilation database | `17fe13b3779fcbf8908031197f5646a1716416aceb0eb1388b71b13b8a2bca61` |
| Per-unit vkd3d header manifest | `c2f877ca446eb5fcec4db68e1cc0d27ccac0482e0c9c4cd0efaa6a4330de9c1a` |
| Native Linux ARM64 variadic profile receipt | `005750b19dea167a376153dba9087402df631bb7c3ebcfe9e5074eb4f580f675` |
| Accepted Linux ARM64 Rust archive | `efd833c417ceacbf10d3046f67c8811b01dde74707ffa560990a3b41876359ba` |
| Shared library linked for the export check | `4b0b5f4e53aafa804592796001a99b2997cc39fbcc173ce4705b210c9070e504` |
| Fresh ARM64 Clang native reference | `b170dd01c6e814a66ca584432521663dfd97b24ba7595de9a738827d889b735b` |
| Retained ARM64 GCC native reference | `45fd2e0d7a2a2572b24dd173b17db4e6b8bf944a4a4f4dcdb0ab8fd6326e33e8` |
| Clang comparison result | `8aaf7605b2a18d004267a9cce650d47d58e8cb83795e3f496be3996c42834358` |
| GCC comparison result | `8aaf7605b2a18d004267a9cce650d47d58e8cb83795e3f496be3996c42834358` |

The emission used official C2Rust revision
`ac687698b6c13491dfec45c6a9ad9e8b4da35227` with the reviewed patch stack. The
ARM64 release receipt records compiler commit `d1ece0cb5adfa2c7317551213c71df9a1665c2e7`
and patched tree `b9435b591e2a35cc88af1aedc96f20a7424815ac`.

The compilation unit and emitted Rust digests hash compact JSON maps from
POSIX paths relative to the corresponding source root to lowercase SHA-256
strings, with keys sorted and separators `(',', ':')`.
`SOURCE-SHA256SUMS` lists the files delivered in this standalone package.
The native reference libraries and detailed runtime evidence are verification
inputs and do not participate in the Cargo build.
