# MME の固定機能パスを検証する

対象は `VertexShader` または `PixelShader` の指定がないパスと、明示的に `NULL` を代入したパス。最後の代入がその段を決める。空の `pass P {}` は固定機能で 1 回描き、空の `technique T {}` は描かない。

## Rust の回帰試験

Linux x64 では Vulkan のアダプターと、このリポジトリのパッチを当てた vkd3d-shader 2.1 を使う。ライブラリーを用意済みなら、先頭のビルドを省いて `MDS_VKD3D_LIB` をそのパスに合わせる。リポジトリのルートから実行する。

```bash
bash tools/vkd3d/build.sh linux-amd64
export MDS_VKD3D_LIB="${TMPDIR:-/tmp}/mds-vkd3d/linux-amd64/lib/libvkd3d-shader.so.1"
cd rust
cargo test --locked -p mds-mme --test shader_messages -- --nocapture
cargo test --locked -p mds-mmert --test fixed --test effect_types --test material_textures -- --nocapture --test-threads=1
```

`SKIP` と出た検査は未実施。GPU 検査は [fixed.fx](../rust/crates/mds-mmert/tests/data/fixed.fx) の技法を選び、[fixed.rs](../rust/crates/mds-mmert/tests/fixed.rs) で描画回数、スキップ理由、wgpu の検証エラーと読み戻した RGBA を確認する。背景は白、画面は 160×90、材質は 1 個。技法を切り替えるたびに描画面と深度を初期化する。

| 確認する操作 | 期待する結果 |
|---|---|
| `Omitted` と `BothNull` | (80,49) はどちらも (115,94,74,255)。`Hidden` は 0 回描画で白のまま |
| `Pixel` と `Vertex` | 前者はトゥーン適用前の拡散色 (143,117,92,255)、後者は VS の色 (64,128,191,255) |
| `Last` | VS による右移動は残る。後から PS を解除したので (80,49) は白、(100,49) は (200,48,104,255) |
| `Ordered` | 2 回描き、2 回目は固定機能の色になる |
| `Screen`、`Culled`、`Projected` | `Draw=Buffer` の頂点を VS が直接返すと画面全体を覆う。固定頂点ではカメラで投影し、`CullMode=None` の場合だけ (80,77) に色が付く |
| `RejectZero` と `AcceptZero` | 同じ PS でもアルファ検査で白と (0,255,0,0) に分かれる |
| `Omitted` にスフィアを設定 | 基本テクスチャの有無により第 2 段と第 1 段を切り替え、乗算と加算を区別する |
| `Highlight`、`LightSum`、`DisableSpec`、`VertexSpec` | 法線を光の方向に傾けて、固定頂点処理の鏡面反射と自作 VS が出力する `COLOR1` を区別する |

技法のない FX、シェーダーへの数値の代入、未定義のテクスチャ、未定義の演算名、範囲外のステージも検査する。Shader Model 3 の片側だけを指定した場合には SAS の警告と、旧形式の非対話出力が止まることを別々に確認する。

## 旧 Win64 版との対照

1. 旧版の実行ファイル、同じ版の `Data`、純正 `d3dx9_43.dll` と `D3DCompiler_43.dll` を比較用フォルダーに置く。`rust` で `cargo build --locked --no-default-features -p mds-app` を実行し、生成した `mds-app` も同じフォルダーに置く。PMM、EMM、FX の相対参照を両版で揃えるため、そこから起動する。
2. 次の例で、リポジトリのルートから比較用フォルダーに 2 入力を用意する。`CASE_DIR` はそのフォルダーの絶対パス。バイナリーのオフセットは同梱の `chain8.pmx` 専用で、長さと元の値を確認してからコピーを変更する。

```bash
python3 - "$CASE_DIR" <<'PY'
from pathlib import Path
import struct, sys
out = Path(sys.argv[1])
src = Path("tests/fixtures/rust")
m = bytearray((src / "chain8.pmx").read_bytes())
assert len(m) == 3115 and m[1053] == 30 and m[1074] == 0
m[1053] = 0  # 輪郭と影を無効化
m[1074] = 255  # 基本テクスチャなし
struct.pack_into("<11f", m, 1009, .8, .56, .24, 1, 0, 0, 0, 5, .06, .11, .21)
(out / "solid8.pmx").write_bytes(m)
p = bytearray((src / "mmegold/post.pmm").read_bytes())
i = p.rfind(bytes.fromhex("0001000000f04100000000"))
assert i > 0 and len(p)-i in (205, 210) and p.count(b"chain8.pmx") == 1
p[i+1] = 0  # グリッド非表示
for name, state in [("01-empty", ""), ("02-null", "VertexShader=NULL; PixelShader=NULL;")]:
    (out / f"{name}.pmm").write_bytes(p.replace(b"chain8.pmx", b"solid8.pmx"))
    (out / f"{name}.emm").write_text(
        "[Info]\nVersion = 3\n[Object]\nPmd0 = solid8.pmx\n"
        f"[Effect]\nDefault = none\nPmd0 = {name}.fx\n")
    (out / f"{name}.fx").write_text(
        'int Count=1; int Plain=-1; technique T <string MmdPass="object"; '
        'string Script="LoopByCount=Count;LoopGetIndex=Plain;Pass=P;LoopEnd=;";>'
        f' {{ pass P {{ {state} }} }}\n')
PY
```

3. 日本語の Wine 環境で両版に同じ 0 フレームを渡す。結果は版ごとに空のフォルダーに分ける。

```bash
cd "$CASE_DIR"
mkdir old current
export WINEDLLOVERRIDES='d3dx9_43,d3dcompiler_43=n'
export MDS_FRAME_DUMP_PICTURE_VIEWPORT=259,95,2552,1383
for name in 01-empty 02-null; do
  xvfb-run -a -s '-screen 0 3072x1728x24' /usr/lib/wine/wine64 MikuDanceStudio.exe --mds-mme-dump "$name.pmm" old 0
  ./mds-app --mds-mme-dump "$name.pmm" "$PWD/current" 0
done
```

4. 各入力で終了値 0、`*-0.mme.txt` の `Plain` が 0、`*-0.png` の寸法が 640×360、(320,198) の RGB が (115,94,74) であることを確認する。ログに `skipped draws` や `wgpu errors` があれば失敗として調べる。負例には `VertexShader=0;` を使う。両版で型エラーとなり、画像も変数ファイルも出ない。

旧版の多重サンプリングと Rust の単一サンプルでは輪郭の被覆が異なる。全画素の RGB 差、アルファ差、内部の代表画素は別々に記録する。`mds-app` の読み戻しは出力時にアルファを 255 にするため、アルファの検査には GPU の描画面を直接読む回帰試験も使う。テクスチャを比較する場合は、PMM と EMM のモデルパスに `.\` を含め、旧版でテクスチャが読み込まれたことを `use_texture` の値で確かめる。
