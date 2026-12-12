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
  どの CPU と実行環境の記録を使うかは、下記の区別に従う。

## D3DX の CPU 差と実行環境の差を分けて検証する

`tests/fixtures/rust/math/d3dx-vectors.txt` は Intel i9-12900K の Windows で旧 C++ が採取した全 428 件。
同じ版を AMD EPYC 7763 の Wine 9.0 と Microsoft の `d3dx9_43.dll` で測定した結果から、
出力が異なる 126 行の変更欄だけを `d3dx-epyc7763-wine.txt` に保存した。入力と戻り値は共通。
テストは両者を合成して旧 C++ の Wine 出力を復元し、先頭 4 行を外して残りを LF で結合した本文の
SHA-256 が `9f6adae3b0cfd93859f6fcd52f5d52be4d992be933322eba2480f833b9d09631` と一致することを確認する。

- `multiply`、`inverse`、`quatMultiply`、`vec3Normalize`、`quatNormalize` の 124 行は
  CPU ごとに演算の結果が異なる。5 関数を通して 1 つの CPU の記録に固定して全行を照合する。
- `quatToAxisAngle` は `msvcrt.dll` の `acosf` で得た値の 2 倍が角度になる。
  0 番と 29 番の角度は Windows と Wine で 1 ULP 異なる。Windows では Windows の旧記録を、
  Linux で `MDS_MATH_VECTORS` に Wine 起動用ラッパーを指定したときは Wine の旧記録を使う。
- それ以外の行、全入力、戻り値、件数、終端も完全一致が条件。新しい環境で差が出たら
  エラーに示される行を同じホスト上で採取した旧版の出力と比較する。
  `mds-math` の単体試験は、従来通り全件を Intel Windows の固定値と照合する。

差分の採取には、下記の手順で固定版から作った旧 `math_vectors.exe` と Microsoft の
`d3dx9_43.dll` を `out/old` に用意して、AMD EPYC 7763 と Wine 9.0 で次を実行する。
比較先を上書きしないように新しいファイルを `out` に出す。

```sh
wine64_bin=$(command -v wine64 || printf %s /usr/lib/wine/wine64)
WINEDLLOVERRIDES="d3dx9_43=n" "$wine64_bin" out/old/math_vectors.exe d3dx >out/old-wine.txt
python3 - out/old-wine.txt out/changed-fields.txt <<'PY'
from pathlib import Path
import sys
native = Path("tests/fixtures/rust/math/d3dx-vectors.txt").read_bytes().splitlines()[4:]
wine = Path(sys.argv[1]).read_bytes().splitlines()[4:]
rows = []
for a, b in zip(native, wine, strict=True):
    if a == b:
        continue
    tag, name, index, *fields = b.split()
    assert tag == b"d3dx" and a.split()[:3] == [tag, name, index]
    changed = [y for x, y in zip(a.split()[3:], fields, strict=True) if x != y]
    assert all(y.startswith((b"det=", b"out=", b"angle=")) for y in changed)
    rows.append(b" ".join([name, index, *changed]))
Path(sys.argv[2]).write_bytes(b"\n".join(rows) + b"\n")
PY
cmp out/changed-fields.txt tests/fixtures/rust/math/d3dx-epyc7763-wine.txt
```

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
