# L2 reference traces

Written on the Windows host `nanoha-lan` (i9-12900K, MSVC 19.44) by the x64
Release app built at `3d53dcd` with `tools/windows/build.ps1`. Each trace
came from

    MikuDanceStudio.exe --mds-trace tests\fixtures\rust\<name>.pmm <out> 600

with the fixture models staged next to the exe (`tools/windows/stage.ps1`).
The format is defined in `src/tools/trace_l2.hpp`. Two runs of each input
gave the same bytes.

| File | Input | sha256 |
|---|---|---|
| `swing600-600.trace` | `../swing600.pmm`, physics mode 2 | `9546bb7fab08847a0952319d36d8d5f52dbe709e6f4801052fd8d13bf6198189` |
| `swing600-nophys-600.trace` | `../swing600-nophys.pmm`, physics mode 0 | `43f154ebcc6aecdb9ccc4f7b96ac7246f3c885fa9fcfff8eeea8370320acc221` |
| `swing600-golden-600.trace` | `../swing600-golden.pmm`, physics mode 2 | `568667dd2122e8844c32844709df08a1a3fcbea21ae57b4ce557dc664d82cb38` |

The physics-off trace gates the pose pipeline (hierarchy, IK, append, morphs)
without Bullet. The physics-on trace adds the rigid bodies.

`swing600-golden-600.trace` came later, from the app built at `298c041` (the
build that wrote `../golden/`), run twice through `tools/windows/runtask.ps1`
in the console session with the same command; both runs gave the same bytes.
Its models stand apart and never touch, unlike those of `swing600.pmm`.

## 初回描画時の表示切替と効果

Rust アプリの実行ファイルで `cargo test --locked -p mds-app --test trace_cli
first_paint_visibility_and_effect_match_the_windows_l2_prefix` を実行する
（作業ディレクトリは `rust/`）。`swing600-golden.pmm` を読み、先頭モデルを読み込み済みにし、
0 コマで非表示、2 コマで再表示にする。元の選択インデックスを使う motion と全モデルの
選択インデックスを 1 始まりに揃えた normalized を生成し、固定採取時の PMM の SHA-256 を
それぞれ照合する。各 PMM で `first-paint-display.fx` を EMM から先頭モデルに割り当てる場合と
EMM がない場合を実行する。診断の相対 FX パスを固定採取と同じように解決するため、
実行ファイルと入力を同じ一時フォルダに配置する。効果ファイルは固定入力 `motion/inputs/display.fx` の行末空白を除いたもの
（原入力 SHA-256 `c14f4459c06cd304c19ab8804e97cca0f947d2a9ca64130c75aa3966e7cf94fb`）。
4 本とも固定 Windows L2 の先頭 18 コマ（各 14,400 成分）にバイト一致を要求する。

`mds-physics` の `the_initial_paint_settles_once_before_model_keys_take_effect` は
初期配置 3 回を含む `world_pass(2, 0.0, true)` が一度だけ行われることを確認する。
`--mds-trace` の 0 コマはこの処理の後で、通常の `step` は 1 コマ目から実行する。
別の Wine 保存値との比較では 4 本で各 57 成分が相対許容値を超過した。
最初の骨の超過は 0 コマ `bonew 0 7[13]`、最初の剛体の超過は 16 コマ
`rigid 0 6[5]`。Wine はこの回帰の期待値に使わない。
