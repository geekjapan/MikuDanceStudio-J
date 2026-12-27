# 仮想 Kinect による録画と検証

実機も DxOpenNI.dll も使わず、モデルの追跡表示、録画、キー登録、保存を試せる。
起動時に `--virtual-kinect` を指定したウィンドウだけで有効になる。
通常起動時の実機接続と、ONI ファイルの読込先は変わらない。

## GUI で録画する

リポジトリ直下で実行する。ビルド済みなら `mds-app --virtual-kinect` でも起動できる。
起動引数の最後に PMM のパスを追加してもよい。

```sh
cargo run --manifest-path rust/Cargo.toml --locked -p mds-app -- --virtual-kinect
```

1. モデル操作の読込から `tests/fixtures/rust/chain8.pmx` を開き、モデルを選択する。既存のキーに重ねたくない場合は空きフレームへ移動する。
2. **MoCap → Kinect（仮想）** を選ぶ。右上に赤い骨格が表示され、モデルが左右に動く。赤人表示の切替は録画に影響しない。
3. **MoCap → ｷｬﾌﾟﾁｬ** を選ぶ。カウントダウン後に赤い REC が表示されたら録画中。もう一度同じ項目を選ぶと、記録したキーが開始フレーム以降に登録される。センサーも停止する。録画の確定にはキャプチャの停止を使う。
4. タイムラインをシークして動きを確認する。PMM を保存するか、全ボーンフレームを選択して VMD を書き出す。

録画中に別のプロジェクトを開くか、新規作成すると、録画は止まり、記録は捨てられる。旧 C++ 版は録画を続け、前の場面の動きを新しいプロジェクトにキーとして登録する。ここは意図して変えている。

仮想入力は OpenNI 1.50 相当の23関節を mm 単位で供給する。デモは120サンプルで一周し、横移動と右腕の振りを繰り返す。1回の追跡問い合わせで1サンプル進むため、実時間の周期はアプリの更新頻度に依存する。赤人表示には深度画像の代わりに骨格を描く。モデルに対応するボーンがなければその部位の動きは登録されない。

## 画面なしで録画する

`--agent` の `mocap.start` と `mocap.record` は、窓も `--virtual-kinect` も使わずに同じキーを作る。引数の意味は[操作の一覧](AGENT_API.md#mocapstart)を参照。

```sh
target/release/mds-app --agent run - --project scene.pmm --write-root "$PWD" <<'JSON'
{"steps":[
  {"edit":{"ops":[{"op":"mocap.start","source":"virtual","model":"m1"}]}},
  {"edit":{"ops":[{"op":"mocap.record","start_frame":0,"countdown_ms":0,"max_samples":60}]}},
  {"export":{"ops":[{"op":"project.save","path":"/絶対パス/made.pmm"}]}}
]}
JSON
```

`"source":{"frames":"/絶対パス/samples.json"}` は、骨格の記録を再生する。中身は `[サンプル, …]` で、1 サンプルは OpenNI ID 順の `[x,y,z]` 23 個（mm）、追跡喪失は `null`、1 関節の欠測は y が -999。

## 自動試験

```sh
cd rust
cargo test --locked -p mds-kinect
cargo test --locked -p mds-doc --test kinect
cargo test --locked -p mds-app --test ui_mocap
```

- `VirtualSensor::replay` は OpenNI ID 順の座標配列を `Some(sample)` で受け取る。1関節の欠測は y を `joints::LOST` に、全体の追跡喪失はそのフレームを `None` にする。入力の終端では追跡が停止する。
- デモ2周期を平滑化なし、30、60、300 fps 相当で処理し、17部位の回転が有限で単位長を維持することを確認する。水平成分がゼロの骨はヨー角を0として扱う。
- UI 試験では録画開始前のキー不変、追跡喪失・復帰、左右反転、30フレームのキーの連続性、PMM・VMD の再読込、Undo・Redo を検査する。
- [既存のポーズ照合](../rust/crates/mds-kinect/tests/README.md) は旧 C++ 版から採取した28ケース、195フレームを使用する。

## 本家 MikuMikuDance 9.32 との VMD 互換試験

2026-12-13 に Linux の Xvfb 上で上記モデルを使い、GUI で録画した PMM を再読込して全ボーンの VMD を出力した。本家 x64 版を Wine 9.0 で起動し、同一モデルにフレーム0で読み込み、全ボーンフレームを選択して VMD を再保存した。

両ファイルは73,556バイト。センター、上半身、首の各219キーと他5ボーンの初期キーを合わせた662キーはすべて一致した。差はヘッダーの終端後の余白1バイト（0始まりの26番、Rust 0、本家 20）のみで、動作上は同等と判定した。手動の録画時間によってキー数は変わる。

本家との直接比較は VMD の読込・再保存に限る。実機の関節推定精度、センサー遅延、実際の深度画像、DxOpenNI.dll と実際の ONI ファイルは pending とする。
