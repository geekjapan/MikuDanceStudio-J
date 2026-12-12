# カメラ再読み込みの比較データ

`PostModelReload` の C++ 版と同じ入力で、モデル選択後のカメラと親ボーンの基底を検査する。
通常のテストではリポジトリのルートで次を実行する。C++ と DirectX は不要。

```sh
cargo test --locked --manifest-path rust/Cargo.toml -p mds-doc --test camera_reload
```

## 入出力と出典

旧 C++ 版のコミットは `8103cfbdc0e8dff051ab98c3f05604d2be07ab03`。
Linux x86_64 の AMD EPYC 7763 上で、MinGW-w64 GCC 13、Wine 9.0 と
Microsoft の x64 版 `d3dx9_43.dll` を使った。実行したのは
`src/window/ui_model_reload.cpp` から固定版の抽出スクリプトで取り出した関数本体。

| ファイル | SHA-256 |
|---|---|
| 旧 `src/window/ui_model_reload.cpp` | `7692549a2207d0c038f549a19224a7155276b5a1d6ba432b2a6a192ac447bcc9` |
| 旧 `camera_reload_body.inc`、LF | `fa3a639373e61f982c830cb34821727e5ff8d1f8461e5492743cd8ee25179335` |
| 旧 `tools/oracle/camera_reload.cpp` | `27602160c6ab9aac5deae3b6cd0714b7af3907ffd2b163fb0498c2320c09903c` |
| `d3dx9_43.dll` | `84b900dbd7fa978d6e0caee26fc54f2f61d92c9c75d10b35f00e3e82cd1d67b4` |
| `models.txt` | `229348b433e1960dd2e6d860817ff4341757134ec91075ed0d7c8962f8989fe8` |
| `cases.tsv` | `56ce606a1a82cabdc0aac766dbf54de02a54af0503f4919185b237467293a9c9` |

- 74 回の比較で異なる入力は 44 件。共通する 4 種類のモデル姿勢を `models.txt` に 1 行ずつ収録した。
- `cases.tsv` の左列は `models.txt` の行番号を 0 から数えた値、親モデル、親ボーン、選択モデル、参照モード、モデル数、カメラ 9 値の順。
  行番号を除き、該当するモデルの行を末尾に足すと検証ツールの標準入力になる。
- 各モデルはセンターボーン、選択ボーン、ボーン数に続き、ボーンごとに行列 16 値と位置 3 値を持つ。
- 右列は旧 C++ 版の標準出力。カメラ 9 値と行列 16 値を順に並べた。
  製品テストでは既存の許容差 `abs(a - b) < 0.00005` を使う。

## Windows x64 で D3DX9 を直接使う

Microsoft の `d3dx9_43.dll` を使える環境で、リポジトリのルートから `cmd.exe` で実行する。
Rust 版の検証ツールは `mds-doc` と `mds-math` に依存しない。

```bat
if not exist out mkdir out
rustc --edition=2021 -O tools\oracle\camera_reload.rs -o out\camera_reload_oracle.exe
set "MDS_CAMERA_RELOAD_ORACLE=%CD%\out\camera_reload_oracle.exe"
set "MDS_CAMERA_RELOAD_LOG_DIR=%CD%\out\camera-rust-%RANDOM%"
cargo test --locked --manifest-path rust\Cargo.toml -p mds-doc --test camera_reload
python -I tools\oracle\camera_cases.py "%MDS_CAMERA_RELOAD_LOG_DIR%" out\camera-rust
```

## 旧 C++ 版で期待値を再取得する

[Windows で旧版を別展開する手順](../../../../tools/oracle/math.md#windows-で同じ入力を旧版に渡す)
の `%OLD%` と `d3dx9_43.lib` を使う。同じ x64 Native Tools Command Prompt で続ける。
旧版の出力は `out\camera-cpp` に保存する。

```bat
pushd "%OLD%"
python tools\oracle\extract_camera_reload.py src\window\ui_model_reload.cpp camera_reload_body.inc
cl /nologo /std:c++17 /EHsc /O2 /MD /fp:precise /I. /Iinclude /Ithird_party\mmeffect\include tools\oracle\camera_reload.cpp d3dx9_43.lib
popd
set "MDS_CAMERA_RELOAD_ORACLE=%OLD%\camera_reload.exe"
set "MDS_CAMERA_RELOAD_LOG_DIR=%CD%\out\camera-cpp-%RANDOM%"
cargo test --locked --manifest-path rust\Cargo.toml -p mds-doc --test camera_reload
python -I tools\oracle\camera_cases.py "%MDS_CAMERA_RELOAD_LOG_DIR%" out\camera-cpp
fc /b out\camera-cpp\models.txt out\camera-rust\models.txt
fc /b out\camera-cpp\cases.tsv out\camera-rust\cases.tsv
set "MDS_CAMERA_RELOAD_ORACLE="
set "MDS_CAMERA_RELOAD_LOG_DIR="
```
