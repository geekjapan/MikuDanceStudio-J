# 本家 MikuMikuDance 9.32 との直接比較（2026-12-13）

[VPVP の 1.4](https://sites.google.com/view/vpvp/) から入手した MikuMikuDance_v932x64.zip の MikuMikuDance.exe を Wine 9.0、Xvfb 1440×1000、Openbox で起動した。対照は Linux x86_64 の mds-app、main の d280b2f5eba4fb695b7608947512319556e2f1aa、GitHub Actions artifact 16662764898。配布ZIPのダイジェストと対象コミットを照合した。

| 実行ファイル | SHA-256 |
|---|---|
| MikuMikuDance.exe | 07516fd3bf1e6b1339836b6773a156f61bdd6f848eeb621fdda012375df313a1 |
| mds-app | 6c1be26e49701697380d69e989649754792221fcd9c3448820637c9ff4c88619 |

本家はGUI、Rustは編集とフレーム移動に `--mds-script`、画像出力にGUIと `--frame-dump` を使用した。操作結果と互換性を評価する。差があっても既存の利用目的を満たす同等以上の結果や上位互換は合格。既存の情報や機能の喪失は要修正。確認条件が整わない項目は pending として集計から除く。以下は今回の試験範囲に限った判定である。

## 判定

| 対象 | 判定 | 根拠 |
|---|---|---|
| PMX、PMD の読込と全ボーンの VMD 保存 | 合格（同等） | 各962バイト。差はヘッダー終端の後の余白1バイトだけ。全ボーンのデータが一致 |
| PMM の相互読込とフレーム移動 | 合格 | Rust作成の11点、本家作成の4点で双方の保存フレームが指定値と一致 |
| カメラ・照明のキーと補間 | 合格（同等） | カメラ位置、回転、距離、透視設定は一致。視野角の最大差は0.000003815度未満、照明の最大成分差は0.000000030未満で表示精度を下回る |
| Xアクセサリの配置・色 | 合格（同等） | 640×360で図形内部100,725画素の位置が一致。RGBは本家 (145,72,36)、Rust (144,72,36)。赤のみ8ビットの最小刻み1段階差。輪郭やグリッド全体の一致は判定外 |
| 最終キー後の影の距離 | [要修正 #370](https://github.com/geekjapan/MikuDanceStudio-J/issues/370) | 49、50では双方8875、8000。51、60で本家は8000を維持し、Rustは8875に戻る |
| 通常のPNGの透過 | [要修正 #371](https://github.com/geekjapan/MikuDanceStudio-J/issues/371) | 本家の透明白114,927画素が失われる。本家のαは0、64、128、191、255、Rustは全画素255。背景合成に影響する |

## 再現手順

1. `tests/fixtures/rust/` の `chain8.pmx`、`script3/inputs/lips.pmd`、`script/inputs/tri.x` をそれぞれ作業用にコピーする。PMDとPMXは新規シーンで1個ずつ読み込み、Edit の select all bone frame と File の save motion data でVMDを出力する。Rustは順に `load model ファイル名`、`select all bone`、`save vmd 出力名.vmd` を実行する。ヘッダーのNUL終端とデータ部を別々に比較する。今回の差は0始まりの26番（20対0）。
2. [#370 の登録条件](https://github.com/geekjapan/MikuDanceStudio-J/issues/370) で両方のPMMを作る。本家では各パネルの register を押す。Rustでは下記のスクリプトを実行する。両方でカメラ、照明、影の全キーを選択してVMDも保存する。270バイト中、26番の余白と252番の初期影モード（0対1）だけが異なった。
3. Rust作成の同一PMMを双方で開き、0、1、10、15、29、30、44、45、49、50、60で別名保存する。本家作成の同一PMMでも49、50、51、60を比較する。Rustでは `load pmm 入力.pmm` と `select camera` の後に `frame 番号` と `save pmm 出力名.pmm` を繰り返す。モデルなしで上記キーのみを含む1416バイトのPMM専用の読取位置は、先頭から42（視野角）、219（カメラ9成分と透視フラグ）、338（照明6成分）、368（フレーム）、1275（影の距離用の値）。数値はlittle-endian、フレームはi32、フラグはu8、他はf32。影の距離は round(10000 − 値 × 100000)。
4. [#371 の手順](https://github.com/geekjapan/MikuDanceStudio-J/issues/371) でアクセサリを配置し、同じPMMを両方のGUIからPNG出力する。RGBAを背景と合成せずに読む。図形内部は上表の各RGBかつα255の座標集合を比較した。本家で独立に配置したPNGと本家でRust作成PMMを開いたPNGもバイト一致した。RustのGUIとCLIのPNGもバイト一致した。

```text
select camera
frame 30
camera position 1 2 3
camera rotation 10 -20 5
camera distance 25
camera fov 40
register camera
frame 45
light color 200 100 50
light direction 0.5 -1 0.25
register light
frame 50
shadow mode 2
shadow range 8000
register shadow
save pmm edit.pmm
select all camera
select all light
select all shadow
save vmd edit.vmd
```

## pending

- Kinect実機からの取得はセンサー未接続のためスキップ。[仮想センサーの録画と本家でのVMD再保存](VIRTUAL_KINECT.md)は合格。
- 実音声の再生と映像同期は音声デバイスがなく、本家で `Cannot make DirectSound!!`、Rustで `no sound` となったためスキップ。
- 影の初期モード差と描画結果は、Wine上の本家でviewのself-shadowが無効のため保留。距離の保存試験とは分けた。
- Windowsネイティブでの追試は実行環境がLinuxのため保留。

ローカルの採取物は `out/mmd932/` に保存した。同ディレクトリで `python3 verify.py` を実行するとImageMagickのconvertを使って再集計できる。配布物と生のPMMはリポジトリに含めない。

## #370・#371 修正後の追試

上表は修正前の d280b2f5 に対する結果。以下は同じ本家の採取物を基準に、Linux の修正版で再実行した結果である。

| 試験 | 本家 | Rust 修正版 | 判定 |
|---|---|---|---|
| 本家作成 PMM の距離（49、50、51、60） | 8875、8000、8000、8000 | 8875、8000、8000、8000 | 合格 |
| 通常 PNG の背景・輪郭・不透明部分 | α 0、64、128、191、255 | α 0、32、64、96、128、159、191、223、255 | 合格（同等） |

本家で透明だった画素が修正版で完全に不透明になった箇所は0。サンプリングによって輪郭の段階数と完全透明の画素数（本家114,927、Rust 113,761）は異なる。Rust の全画素の RGB は修正前から変わらず、GUI と通常の `--frame-dump` は PNG 全体がバイト一致した。MME の読戻しと旧版診断用コマンドは今回の変更対象外。

再試験は `rust/` で次を実行する。GPU が使えない環境での描画試験のスキップは pending とする。

```sh
cargo test --locked -p mds-doc --test commands self_shadow_holds_the_last_key_on_seek_and_reload
cargo test --locked -p mds-app --test app_core --test frame_dump -- --test-threads=2 --nocapture
```
