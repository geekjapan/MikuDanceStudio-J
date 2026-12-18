# MMD と Blender の間でモデルと動きを交換する

同じモデルの動きを編集する場合は元の PMX を使い続け、Blender から戻すときに元の VMD を指定する。これで PMX 固有の IK、付与親、物理、特殊材質を維持し、変更のない VMD トラックは元のキーと補間曲線を再利用できる。変換結果と原本は別ファイルにする。

## 最初の往復

リポジトリのルートでビルドする。以下は Bash の例。アプリからは同じ引数を `mds-app --interop` に渡せる。変換は CLI で行う。

```sh
cargo build --manifest-path rust/Cargo.toml --locked --release -p mds-interop
tool=rust/target/release/mds-interop
"$tool" model.pmx motion.glb --motion dance.vmd
blender -b --factory-startup --python-exit-code 1 -P tools/interop_blender.py -- motion.glb back.glb
"$tool" back.glb back.vmd --original dance.vmd
cmp dance.vmd back.vmd
```

`CARGO_TARGET_DIR` を指定した場合は実行ファイルの場所を読み替える。出力が既に存在するとエラーになる。スクリプトは Blender 4.5 用で、出力先に同名の `.blend` も新規作成する。無編集試験の後、次のコマンドでフレーム 24 の右手首とまばたきを変更する。両方の名前がモデルに存在することが条件。

```sh
blender -b --factory-startup --python-exit-code 1 -P tools/interop_blender.py -- motion.glb edited.glb --edit 24
"$tool" edited.glb edited.vmd --original dance.vmd
```

手動で編集する場合も 30 fps、開始フレーム 0 に合わせる。秒からの変換で生じる微小なずれは付属スクリプトで整数フレームに補正できる。再出力時はカスタムプロパティ、シェイプキー、スキン、アニメーションを含め、全ボーンを維持し、アクティブなアクションを毎フレーム評価する。複数のクリップがある入力は `--clip 0` から選ぶ。

## モデル、物理、他の形式

```sh
"$tool" model.pmx model.gltf
"$tool" model.gltf imported.pmx
"$tool" model.gltf positions.pmx --original model.pmx
"$tool" dance.vmd animated.glb --model model.pmx
"$tool" animated.glb new.vmd
"$tool" model.pmx baked.glb --bake scene.pmm --end 90
"$tool" model.pmx avatar.vrm --author "作者名"
"$tool" avatar.vrm avatar.pmx
"$tool" model.pmx dance.bvh --motion dance.vmd
"$tool" dance.bvh skeletal.vmd --original dance.vmd
```

| 用途 | 対応範囲と制約 |
|---|---|
| glTF 2.0 | GLB と単一バッファの JSON glTF。JSON 出力は埋め込み形式。入力は埋め込みまたは同じディレクトリ以下の相対 BIN。画像は bufferView に格納する。1 メッシュノード、複数の三角形プリミティブ、最大 4 ウェイト、頂点モーフに対応。 |
| 新規 PMX | BDEF、頂点モーフ、基本色とベースカラーテクスチャを生成。PNG と JPEG は出力先にハッシュ名で保存。SDEF と QDEF は線形スキニングで近似する。IK、剛体、ジョイント、特殊材質、頂点以外のモーフは自動生成しない。 |
| 元 PMX への反映 | `--original model.pmx` では頂点位置だけを反映する。原本の SHA-256、面インデックス、頂点数、骨格の照合が必要。頂点分割や並べ替えを伴う Blender 出力では拒否される場合がある。法線、UV、モーフ等は原本を維持する。テクスチャ付きなら元 PMX と同じフォルダに出力する。 |
| ベイク | 同じボーン名と順序の単一モデル PMM を Rust の物理エンジンで 0 から指定フレームまで順に評価する。VMD 同時指定は不可。再生用の結果に IK や物理を再適用すると動きが変わる。 |
| VRM 1.0 | モデル専用。必須 15 ボーンを MMD 名または humanoid 名から判定。作者名は利用者が指定し、利用者を作者本人に限定、再配布不可として出力する。利用条件と T ポーズを事前に確認する。T ポーズ補正、揺れ物、表情プリセット、利用許諾の自動移行は未対応。 |
| BVH | 同一レスト骨格と同名ボーンを前提にする。UTF-8、Y 上、右手系、単一ルート。出力は 30 fps、ZXY 回転。入力は指定回転順で評価し 30 fps に変換。モーフと物理は含まない。別骨格へのリターゲットは行わない。 |

## 差分とエラーの見方

- `--scale` の既定値は MMD 1 単位あたり 0.08 m。Z 成分と面の巻き順を反転する。往復で同じ倍率を指定する。
- `--original` では元 VMD のハッシュが GLB に残っていれば照合する。メタデータがない場合は警告して名前で照合するため、同じ原本を指定する。未収録トラック、カメラ、照明、影、IK 切替、末尾データは元 VMD から維持する。外部でのトラック削除は反映しない。
- 未編集の判定は両トラックの評価時刻の和集合で行う。位置差は MMD 単位で 0.0001 未満、符号を揃えた四元数の距離は 0.0001 未満、表情差は 0.00001 未満を同一視する。これより小さい編集は反映されない。変更したトラック全体を線形キーに変換する。一定値の区間にある中間表情キーは省略する。
- 標準エラーに未対応名、近似した頂点数、除外モーフ数、更新トラック数などを出す。新規 VMD 名が CP932 で 15 バイトを超える場合や、30 fps への丸めでキーが重なる場合は停止する。CUBICSPLINE と拡縮アニメーションは事前に変換が必要。元データの持ち出しや再配布には素材の利用条件が適用される。

## 検証

`cargo test --manifest-path rust/Cargo.toml --locked -p mds-interop` は合成データで形状、面順、補間、編集、ハッシュ不一致、VRM 骨格、BVH 回転順、キー圧縮などを検証する。実素材はリポジトリに含めない。

Blender 4.5.9 で 283 ボーンの実素材を GLB から読み、保存した blend を再読込して GLB に戻した。元 VMD 指定時に全 160,180 ボーンキーと 2,850 表情キーを含むファイルがバイト一致した。短い区間の編集では右手首とまばたきだけに差分が出た。別の 83 ボーンの素材で BVH を Blender に読み込めることも確認した。Khronos Validator で GLB と JSON glTF のエラー・警告は 0 件。VRM 拡張の完全な適合性、本家 MikuMikuDance 9.32 での描画・接地・物理の一致はこの試験の判定範囲外。

仕様は [glTF 2.0](https://github.com/KhronosGroup/glTF/blob/main/specification/2.0/Specification.adoc)、[VRM 1.0](https://github.com/vrm-c/vrm-specification/tree/master/specification/VRMC_vrm-1.0)、[BVH](https://research.cs.wisc.edu/graphics/Courses/cs-838-1999/Jeff/BVH.html) を参照。
