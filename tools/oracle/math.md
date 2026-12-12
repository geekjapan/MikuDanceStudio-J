# 数学の基準値を再現する

リポジトリのルートで Rust 1.95.0 を使う。通常のテストでは C++ をビルドしない。
既存の基準ファイルは上書きせず、比較用の出力を `out` に保存する。

## ホストの数学関数を比較する

Linux または macOS で次を実行する。

```sh
mkdir -p out
python3 -I tools/oracle/test_math_oracles.py
rustc --edition=2021 -O tools/oracle/math_digest_host.rs -o out/math_digest_host
out/math_digest_host --func sinf,atan2f,powf --blocks 0 2 --threads 2
out/math_digest_host > out/det.txt
```

`--func` を省くと全 10 関数を計算する。`--blocks first last` は first 以上、last 未満を指定する。
既定値は 0 以上 4096 未満。各ブロックは連続した 2^20 個の f32 ビット列を含む。
入力の生成と NaN の正規化は [digest.rs](../../rust/crates/mds-crtmath/src/digest.rs) が定義する。
`source=det_math.h` は旧形式の識別子で、各関数はホストの f64 演算結果を f32 に丸める。
Windows の UCRT とホストの libm で結果が異なるブロックを関数別に数えるには次を実行する。

```sh
awk '$1=="digest" {key=$2 FS $3; if (NR==FNR) ref[key]=$4; else {n[$2]++; if ($4!=ref[key]) diff[$2]++}} END {for (f in n) print f, diff[f]+0, n[f]}' \
    tests/fixtures/rust/math/crt-digests-fma3.txt out/det.txt
```

## 固定した旧版を別ディレクトリに取り出す

旧 C++ 版と直接比較するときだけ実行する。既存の Rust ツリーに旧ファイルを展開しない。
同じホストで採取した `det.txt` と照合する。

```sh
base=8103cfbdc0e8dff051ab98c3f05604d2be07ab03
old=$(mktemp -d)
git archive "$base" tools/oracle include/mikudancestudio/d3dx_dyn.hpp \
    third_party/mmeffect/include/d3dx9.h src/window/ui_model_reload.cpp | tar -x -C "$old"
clang++ -std=c++17 -O2 -pthread "$old/tools/oracle/math_digest_host.cpp" -o "$old/host"
"$old/host" > "$old/det.txt"
cmp "$old/det.txt" out/det.txt
```

## Windows x64 で D3DX と UCRT を測定する

Microsoft の `d3dx9_43.dll` を使う。Windows PowerShell 5.1 のリダイレクトは
UTF-16 に変換するため、次のコマンドは `cmd.exe` で実行する。

```bat
if not exist out mkdir out
for /f "delims=" %v in ('rustc -V') do set "MATH_RUSTC_VERSION=%v"
rustc --edition=2021 -O tools\oracle\math_vectors.rs -o out\math_vectors.exe
set "MDS_MATH_VECTORS=%CD%\out\math_vectors.exe"
python -I tools\oracle\test_math_oracles.py
out\math_vectors.exe d3dx --seed 0x4d445331 > out\d3dx-vectors.txt
out\math_vectors.exe crt > out\crt-digests-fma3.txt
out\math_vectors.exe crt --no-fma3 > out\crt-digests-nofma3.txt
```

- `d3dx` は 12 関数の 428 件と関数別の件数を出力する。各 f32 は 8 桁の 16 進数で表す。
  `ret=0` は NULL 戻り値を指す。出力先の初期値は `3f800001`。
- `crt` はホスト版と同じ `--func`、`--blocks`、`--threads` を受け付ける。
  全範囲は各関数 4096 行。ファイル名にかかわらず `# fma3_enabled=` で実際の設定を確認する。
- コンパイラの行は Rust 版が `# compiler=`、旧版が `# msc_ver=` を記録する。
  テストは既存の i9-12900K の記録または AMD EPYC 7763 での旧 C++ の出力に照合する。
  CPU ごとに逆数の近似などが異なるため、新しい環境で差が出たらそのホストで旧版も測定する。

## Windows で同じ入力を旧版に渡す

x64 Native Tools Command Prompt で別のディレクトリに固定版を取り出す。
`d3dx9_43.lib` は固定版のヘッダーから生成する。DLL は配布物に含めない。

```bat
set "OLD=%TEMP%\mds-math-8103cfbd-%RANDOM%"
mkdir "%OLD%"
git archive 8103cfbdc0e8dff051ab98c3f05604d2be07ab03 tools/oracle include/mikudancestudio/d3dx_dyn.hpp third_party/mmeffect/include/d3dx9.h scripts/gen_d3dx_imports.py src/window/ui_model_reload.cpp | tar -x -C "%OLD%"
pushd "%OLD%"
python scripts\gen_d3dx_imports.py third_party\mmeffect\include\d3dx9.h imports d3dx9_43
lib /nologo /MACHINE:X64 /DEF:imports\d3dx_imports.def /OUT:d3dx9_43.lib
cl /nologo /std:c++17 /EHsc /O2 /MD /fp:precise /Iinclude /Ithird_party\mmeffect\include tools\oracle\math_vectors.cpp d3dx9_43.lib
math_vectors.exe d3dx > d3dx-vectors.txt
math_vectors.exe crt --blocks 1016 1018 > crt.txt
popd
out\math_vectors.exe crt --blocks 1016 1018 > out\crt.txt
findstr /v /b /c:"# " "%OLD%\d3dx-vectors.txt" > "%OLD%\old.body"
findstr /v /b /c:"# " out\d3dx-vectors.txt > "%OLD%\new.body"
fc /b "%OLD%\old.body" "%OLD%\new.body"
findstr /b /c:"digest " "%OLD%\crt.txt" > "%OLD%\old.crt"
findstr /b /c:"digest " out\crt.txt > "%OLD%\new.crt"
fc /b "%OLD%\old.crt" "%OLD%\new.crt"
```

旧 RM-3 の L2 トレースと GUI 操作を含む全 10 レーンの手順は
`git show 8103cfbdc0e8dff051ab98c3f05604d2be07ab03:tools/oracle/math_vectors.cpp` の冒頭にある。
レーン 9 の Rust 版の手順は `tools/oracle/fx/README.md` にある。
