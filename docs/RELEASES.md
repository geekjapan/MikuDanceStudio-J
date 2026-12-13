# 版番号とリリース

このフォークでは上流の版番号を引き継ぎます。[FORK.md](FORK.md) に記したとおり、リリース用タグの作成・送信や GitHub Release の公開は行いません。PR で配布物を検証するにはタグも書き込み権限も不要です。

## 版番号の確認

製品の版番号はルートの `VERSION` だけで管理します。書式は `10.06` のように、先頭ゼロのない正の整数と 2 桁の小数部です。メジャー番号の上限は Windows のバージョンリソースに合わせて 65535 です。Rust アプリのバージョン表示、配布物名、同梱する `VERSION` がこの値を使います。動作比較の対象は引き続き MikuMikuDance 9.32 です。

リポジトリのルートで以下を実行すると、ローカルの版番号とタグ文字列の一致を確認できます。`--verify-ref` は対象のタグがローカルに存在し、現在の `HEAD` と同じコミットを指す場合だけ成功します。タグの作成や変更は行いません。

```sh
python3 -I scripts/release.py
python3 -I scripts/release.py --tag v10.06
python3 -I scripts/release.py --tag v10.06 --verify-ref
```

## GitHub Actions の検証範囲

[配布用ワークフロー](../.github/workflows/rust-package.yml) は PR のコミットで Windows x64、Linux x64、macOS arm64 の Rust 版をビルドします。各アーカイブを新しいディレクトリに展開し、その中の `mds-app` から物理トレース、メッシュ情報、MME の読み込み、スクリプトの編集・保存を確認します。Linux では描画診断と GUI からの保存・再読込も検証します。描画の判定とローカルでの再現手順は [PACKAGING.md](PACKAGING.md) にあります。検証を通過したアーカイブと SHA-256 は Actions の成果物になります。

[Windows release](../.github/workflows/release.yml) は従来どおり `v*` のタグイベントまたは既存タグを指定した手動実行を受け付けます。対象は Windows x64 だけです。

1. `refs/tags/` 以下のタグを明示して取得し、`VERSION` と `v<版番号>` の完全一致を確認します。軽量タグと注釈付きタグはどちらもコミットまで解決します。
2. 検証したコミットを固定して Rust 版を梱包し、実際に展開して起動します。旧版との比較に使う D3DX9 の検証は [Windows build](../.github/workflows/windows-build.yml) で別に行います。
3. 公開ジョブだけが `contents: write` を持ちます。タグを再取得してコミットが変わっていないことと、ZIP の SHA-256 が一致することを確認します。扱うファイルは `MikuDanceStudio-v<版番号>-windows-x64.zip` と同名の `.zip.sha256` だけです。既存リリースの再実行では対応する 2 ファイルを置き換えます。

## Windows 版を開く

ZIP をフォルダーごと展開し、`mds-app.exe` を起動します。MME は同じフォルダーの `libvkd3d-shader-1.dll` と MinGW ランタイムを使います。旧版の `Data/MMDxShow.dll`、DirectX 9 用の D3DX DLL、外部モデル・モーション・エフェクトは同梱しません。Kinect 用の `Data/DxOpenNI.dll` はオプションです。依存ライセンスや保留部分は同梱の `licenses/` を参照してください。
