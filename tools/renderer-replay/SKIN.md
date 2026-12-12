# 半透明の PMX と輪郭の照合

対象は `tests/fixtures/rust/golden2/skin.pmm` のフレーム 0 と 30。
Windows x64 の参照は [採取記録](../../tests/fixtures/rust/golden2/README.md) の
`55a19d9e6a3a0a0b6113f4099712d247b2b2f969`、RTX 3090、D3D9 の 8x MSAA。
Rust の変更前は `aea1dd2f0d25fd939f78c11bb8b6e0d6be7a7f5f`、
変更後は `300193011cafd6f901656511e9a10e6f4f2dee89`。
どちらも Linux x86-64、Vulkan、llvmpipe (LLVM 20.1.2, 256 bits) で測った。

## 結果

両方とも**画像比較は不合格**。640×360 のうちグリッドを除いた 205,206 画素で、
参照との RGB の最大成分差が 4 以下の画素を 99.99% 以上、全体の最大差を 48 以下とする。
最大差は条件を満たした。4 を超える画素は 20 以下にする必要がある。

| フレーム | 4 超の画素数 | 最大差 | 画素ごとの最大成分差の合計 | 変更前の最大点での差 | 変更後の最大点での差 |
| --- | --- | --- | --- | --- | --- |
| 0 | 147 → 130 | 78 → 47 | 6,935 → 6,253 | (327, 237) 78 → 16 | (332, 232) 22 → 47 |
| 30 | 245 → 211 | 112 → 47 | 7,225 → 6,305 | (360, 148) 112 → 0 | (361, 149) 37 → 47 |

- `golden2` のほかの 11 枚では、採点領域の RGBA がすべて変更前と一致した。
  別の `grid_lines` で調べる領域では `perspective-0` の同一平面にある PMD と
  Y 軸の重なりで 66 画素が変化し、1 サンプル相当の差を超える数は 58 → 61
  （上限 100）、最大差は 118 → 118。PMD と PMX は同じ投影を使う。
- `golden` の 4 フレームと `render_hash` の 4 モデルの PNG は変更前とバイト単位で一致。
  `hashes.tsv` にこの GPU の登録がないため、後者のハッシュ試験自体は `SKIP`。
- `test_run.py` の `test_gpu_skin_depth` で、変更前に最大だった 2 点の参照と観測を
  確かめ、最大差・4 超の画素数・誤差合計の退行を検出する。
  `result.json` の `maxima.documented_point` は変更前の観測点であり、
  `discrepancy` は当時からの変化を示す。現在の合否は `metrics.passes` にある。

## 切り分け

1. `skin_tex.pmx` の 12 頂点、6 三角形、3 材質には BDEF1・BDEF2・BDEF4・SDEF、
   頂点・UV・材質・ボーンモーフが含まれる。旧 Windows 版 CLI を Wine 上で
   実行した骨行列、モーフ、ワールド行列、カメラと輪郭倍率の計 192 語は
   Rust の入力と一致し、`--mds-edge-probe` は参照ファイルともバイト単位で一致した。
   旧 `tools/skin_check` で双方の入力から計算した頂点、法線、UV と追加 UV、
   輪郭の位置と色、材質ごとに 16 成分の各計 576 語が Rust と一致した。
   C++ のボーンモーフの別出力 4 行は比較外で、骨は入力行列を照合した。
   この C++ 検査器では数学関数に Rust の FFI を使う。
   Windows GPU 内部の頂点変換結果は採取していない。
2. 変更前の最大点はどちらも頂点 8、9、10 の面と輪郭が重なる。
   投影した三角形から求めた中心の深度差は D24 の単位でおよそ 0.7 と 2。
   旧 `src/render/model_renderers.cpp` の `RenderModelsFixed` では輪郭だけ
   `D3DCMP_LESS`、`RenderModelsEffect` では `D3DCMP_LESSEQUAL`。
   固定機能の輪郭を同一深度で落とす修正だけでは、4 超は 156 と 255 に増えた。
3. D3D9 は 1 回の投影で全サンプルを処理する。Rust で 1 サンプルずつ描く
   固定機能の透視投影では、`View::clip` と同じ順で積和を計算し、
   サンプルの移動前に XY を 1/256 画素単位に丸めた。投影の比較から得た近似であり、
   この粒度を実機から直接読み出したわけではない。Z・W は量子化しない。
   `vs_main` を使う本体・アクセサリと `vs_edge` をそろえる。
   単独サンプル、ハードウェア MSAA、平行投影、セルフ影の投影は従来どおり。
4. 異方性フィルターを 1 にした変更前の比較は 147 と 257。
   拡大時に 8 ビットの重みでテクスチャの 4 点補間を追加した試行は、
   変更後の 130 と 211 から 130 と 210 になった。製品のフィルターは維持した。
5. 変更後の 8 サンプルを一律に RGB の単純平均に替えると、
   4 超のうち 81 と 170 画素は許容内に入るが、新たに 799 と 912 画素が外れる。
   `msaa.txt` の白黒の観測は sRGB を線形化して平均する現行の結果と合う。
   Wine の再計測は 4x で白黒の中間値も異なる。半透明面が重なる箇所の
   合成順と深度判定には未解明の差が残る。単純平均への切り替えは行っていない。

## 再現

Linux の準備は [描画の比較と再計算](README.md) を参照する。
新旧の比較は固定した 2 コミットを空の作業先に展開する。
この手順での `golden2` は既知の不合格を含むため終了コード 101 になる。
現在の版ではほかの画像の結果が変わり得るので、`skin` 2 件を個別に読む。

```bash
set -eu
tmp=$(mktemp -d)
for rev in aea1dd2f0d25fd939f78c11bb8b6e0d6be7a7f5f 300193011cafd6f901656511e9a10e6f4f2dee89
do
    mkdir "$tmp/$rev"
    git archive "$rev" | tar -xf - -C "$tmp/$rev"
    (
        cd "$tmp/$rev"
        export CARGO_TARGET_DIR="$tmp/target-$rev" CARGO_INCREMENTAL=0 LP_NUM_THREADS=2
        flock /tmp/mds-rust-test.lock python3 -I -B tools/renderer-replay/run.py gpu --out "$tmp/gpu-$rev"
        python3 -I -B -O tools/renderer-replay/run.py verify --out "$tmp/gpu-$rev"
    )
done
python3 -I -B -O tools/renderer-replay/test_run.py --evidence "$tmp/gpu-300193011cafd6f901656511e9a10e6f4f2dee89"
WGPU_BACKEND=vulkan flock /tmp/mds-rust-test.lock cargo +1.95.0 test --release --locked \
    --manifest-path rust/Cargo.toml -p mds-render --test persistent -- coincident_outline --nocapture
```

`test_gpu_skin_depth` に変更前の `--evidence` を与えると 78 と 112 の 2 件で失敗する。
`coincident_outline_depends_on_the_model_pass` は同じ面に幅 0 の輪郭を重ね、
固定機能 → セルフ影あり → 固定機能の順で中心が緑 → 赤 → 緑になることを調べる。
旧ソースでの追加調査には
`git archive 21256494415b39f10b952364a7d9933852d0efb8` を別ディレクトリに展開し、
`tools/skin_check/run.sh` と `tools/renderer-skin-frame-inputs` を参照する。
通常の画像試験に C++ と Windows 版の実行ファイルは不要。
