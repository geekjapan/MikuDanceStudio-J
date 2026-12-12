# カメラドラッグの保存結果

`expected/*.pmm` は C++ 製品版が `view.txt` を実行して保存した9個の PMM。Rust の `camera_drag` テストは同じ入力を実行し、各ファイルを全バイト比較する。`state.txt` は C++ のドラッグと親カメラ書き戻し処理から独立に採取した9個ずつの単精度値（16進表記）。

## 採取環境

- C++ リビジョン `67cdb8fe36151e0bb40711c09efc1788cd5e3375`、windows-2022 / Visual Studio 2022 x64 Release。GitHub Actions [run 48944196714 の windows / build](https://github.com/geekjapan/MikuDanceStudio-J/actions/runs/48944196714/job/150536107814) の `tests-x64` に収録された `MikuDanceStudio.exe` を使用した。SHA-256 は `e15deb6f5aa7d86af247cf8716f8847f4b7496689a48e79b3071dfca7badba8e`。
- Ubuntu、Wine 9.0、Xvfb 2280×1280・24ビット、ALSA の null 出力、Microsoft DirectX June 2010 の x64 D3DX9/D3DCompiler 43。Wine に `WINEDLLOVERRIDES=d3dx9_43,d3dcompiler_43=n,b` を設定し、DirectSound が利用できる状態で起動した。

## 再計測

1. 上記リビジョンの x64 Release を用意し、`MMDxShow.dll` を実行ファイルの隣の `Data` に配置する。
2. `tests/fixtures/rust/script2/pmm1/expected/v1_rig/v1_rig.pmm`、`tests/fixtures/rust/pmm1/rig3.pmd`、このディレクトリの `view.txt` を実行ファイルと同じディレクトリにコピーする。
3. 同じディレクトリに空の `out` を作成して `MikuDanceStudio.exe --mds-script view.txt out` を実行する。Wine ではコマンドの先頭に `wine64` を付ける。終了コードが0で、`out` の9個の PMM が `expected` の同名ファイルと一致することを確認する。
4. リポジトリの `rust` ディレクトリで `cargo +1.95.0 test --locked -p mds-doc --test camera_drag` を実行する。

## マウスの境界値

`bounds.txt` は Windows x64 の C++ 版 `67cdb8fe` で使用した12組の入力。
Wine の日本語環境、仮想画面 2280×1280、ビューポート中心 (1265, 515) で
`MikuDanceStudio.exe --mds-script bounds.txt <出力先>` を2回実行し、各 PMM の SHA-256 を照合した。
`bounds.sha256` に記録した値を `cargo test --locked -p mds-app --test script_cli` で確認する。
