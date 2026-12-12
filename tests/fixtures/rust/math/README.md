# Math reference data

Written by `tools/oracle/math_vectors.cpp` (last changed at `202acc6`) on the
Windows host `nanoha-lan`: i9-12900K, MSVC 19.44 UCRT, and
`C:\WINDOWS\SYSTEM32\d3dx9_43.dll`. Each file starts with a header that
records the CPU, compiler, and module.

| File | sha256 | Content |
|---|---|---|
| `d3dx-vectors.txt` | `6f42ec42ffa8ff0b791c6a30c5f85fc573cff260737e01713cd09af0649a820c` | Inputs and outputs as float bit patterns for the D3DX matrix, quaternion, and vector functions the app calls. Seed `0x4d445331`. |
| `crt-digests-fma3.txt` | `ce866ddf3faba21870eacb98216edb0e9fcad99a81e082922424d9903c87086e` | One digest per block of 2^20 inputs over all 2^32 float bit patterns, for `sinf` `cosf` `tanf` `asinf` `acosf` `atanf` `atan2f` `expf` `logf` `powf`, with the UCRT FMA3 paths on. |
| `crt-digests-nofma3.txt` | `513f99924266abee8e6a6c056a45112cd5cbca2f67f0b584173e329b0f611950` | The same with the FMA3 paths off. |

`d3dx-epyc7763-wine.txt` は AMD EPYC 7763 と Wine 9.0 で固定版
`8103cfbdc0e8dff051ab98c3f05604d2be07ab03` の C++ を実行し、上記の Intel 版と異なる
出力欄を保存したもの。各行は関数名、ケース番号、変更欄の順。LF 形式の SHA-256 は
`6215f737554c14476a353569f92ccb00667207db8a0e31c2066c7d80da111329`。
CPU ごとの 124 行と `msvcrt.acosf` による 2 行の差は別々に検証する。

[Rust 版の再現手順](../../../../tools/oracle/math.md) に従い、同じ CPU と DLL で比較する。
入力とダイジェストの定義は [digest.rs](../../../../rust/crates/mds-crtmath/src/digest.rs) にある。
