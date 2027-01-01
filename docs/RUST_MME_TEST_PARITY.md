# MME の旧試験と Rust の対応

固定画像と採取経路の照合条件をまとめた。 [移植後の固定比較と回帰](RUST_RECOVERY_COMPARISONS.md)

旧版は `0c3055369d22b58759e4cc74c2ef8c4d23da263a` の `tests/mme_*.cpp` 14 本（`mme_regression.cpp` を含む）と `tests/embedded_mme_resources_test.cpp` の計 15 本。Rust の通常試験には、これらの C++ 試験や旧版の実行ファイルは要らない。D3DX9 で採取した基準は [MME のプラン](../tests/fixtures/rust/mme/README.md) と [画面・パラメーター](../tests/fixtures/rust/mmegold/README.md) に置いてある。

## 対応表

左列のファイルは旧版の `tests/` 配下。右列の Rust のパスは `rust/crates/` からの相対パスで、`app_mme/` は `mds-app/tests/app_mme/`、`mmert/` は `mds-mmert/tests/` を表す。**一部** の行は同じ観測ができる範囲と残る差を併記した。

| 旧試験 | Rust の確認箇所と観測範囲 |
|---|---|
| `mme_anime_timeline_test.cpp` | `mmert/anime.rs` で再生回数 0、1、2、0x7fffffff、0x80000000、0xffffffff と境界前後・同時刻・巻き戻しを確認。`mmert/texture_value.rs` は旧試験の固定画素を赤上位・下位の 2 通りの DDS として読み、2 行目と余りのゼロまで確認する。 |
| `mme_anime_recovery_test.cpp` | **一部**。`mmert/texture_value.rs` で GIF と APNG の再読み込みによる選択解除、同時刻での再選択、フレーム更新ごとのテクスチャ再利用を GPU から読み戻す。D3D9 のデバイス喪失中の仮想アロケーターへの `E_OUTOFMEMORY` 注入は対象外。 |
| `mme_assignment_graph_test.cpp` | `mmert/host.rs` の `assignments_keep_independent_parent_and_child_targets_until_unbound` で同名の親 3 面と子 3 面、再描画での保持、部分解除時の 6→4、再登録、自己参照を検査。`mmert/control.rs` は world が変わるアクセサリで 11、22、33、44 の移動を与え、`(self)` と `(OffscreenOwner)` を区別する。D3DX のコンパイル済み COM オブジェクトの共有数は比較しない。 |
| `mme_buffer_pass_test.cpp` | `mmert/offscreen.rs` の `draw_buffer_respects_the_hosts_scissor_and_the_turn_size` が、深度 0 の赤い面で [16,48)² だけが緑になることを全画素で確認。中間面が 256×128、160×90 のときも `VIEWPORTPIXELSIZE` は 1024×512、640×360 を保つ。wgpu では各描画パスの終了時にバッファや描画状態の有効範囲が終わる。 |
| `mme_effect_mapping_test.cpp` | `mmert/offscreen.rs` の Ray の行、先頭一致、同名でも別個体の所有者判定、対象別の上書きと材質 7 の表示復帰。`app_mme/menu.rs` で割り当て画面を介した操作も確認。 |
| `mme_host_object_cache_test.cpp` | `app_mme/menu.rs` の `reused_slot_does_not_inherit_the_removed_models_effect_or_turn_overrides` で、削除、二度の更新、同じ枠への再登録、全削除を確認。生き残った個体の効果とオフスクリーン設定は添字変更にも追従する。 |
| `mme_initialization_test.cpp` | `app_mme/menu.rs` で `disabled_effects_retry_pending_initialization_until_the_device_is_ready` を実行し、3 回の初期化失敗、成功後の再試行停止、通常描画の継続、再読み込み後の再初期化を同一デバイスで確認。旧試験の呼び出し列は `IEIEIEIBB`。 |
| `mme_log_test.cpp` | `mds-app/src/ui/mme.rs` で CR、LF、CRLF、空行、末尾行、NUL を照合。`mds-mmert/src/host.rs` でフレーム内の同一通知を一度だけ出し履歴は全部残す。`app_mme/probe.rs` では空の作業フォルダーと既存の `MMEffect.txt` の両方でファイルへの書き込みがないことを検査。 |
| `mme_offscreen_turn_test.cpp` | **一部**。`mmert/offscreen.rs` の `ray_material_map_selects_the_sky_effects_and_hides_its_owner` で実物の `ray.fx` の `MaterialMap` を読み、所有者の非表示と空を描く 2 種類のモデルの子エフェクトを照合。`a_turn_draws_its_objects_into_the_offscreen_target` では小さな `turn.fx` を 2 周させ、描画先のクリアと再描画後の全画素、別の `ScnMap` のマゼンタの保持を確認。下記 Wine 環境では旧版の Ray が最初の描画まで到達しなかった。 |
| `mme_posteffect_message_test.cpp` | **一部**。`mds-mmert/src/exec/snapshot.rs` の `a_failed_allocation_restores_the_input_and_releases_prior_snapshots` はテクスチャの上限超過で `Failed to process post effect:` と詳細を受け取り、次フレームも元の面で描画できることを確認。`Host::draw_posts` は診断を `skipped` に記録する。旧版の HRESULT、日英の切り替え、モーダル属性と重複抑止はこの経路では未検証。 |
| `mme_ray_smoke_test.cpp` | `mds-mme/tests/plans.rs` と `mmert/corpus.rs` で実物の `ray.fx` を旧プランと照合。39 リソース、選択された技法 `DeferredLighting`、中断・再開と 31 回の `Draw=Buffer` が基準。実行できなかったパスは `skipped` として数える。 |
| `mme_regression.cpp` | **一部**。`mds-mmert/src/control.rs` で名前表、同順位、大小文字、符号付き境界を確認。`mmert/control.rs` で単位行列、`mmert/host.rs` で材質分割と通常描画への復帰を確認。D3DXMesh の vtable、属性表の重複 ID、Lock/Unlock と失敗 HRESULT は Rust のメッシュが公開していない。 |
| `mme_shader_message_test.cpp` | `mds-mme/tests/shader_messages.rs` で VS/PS の混在、PS 欠落、一致、技法選択、Script エラーとの順番を確認。`app_mme/probe.rs` で全体と材質だけの計 16 条件を実行する。混在単独では SAS を拒否せず、画面には通知し、非対話の旧形式出力は止める。`app_mme/menu.rs` では混在と Script 不正が重なる場合、確認を一度閉じると次のフレームには出ず、明示的な再読み込みとファイル更新で再度通知されることを検査。D3D9 の `SkipValidation` は未対応。 |
| `mme_snapshot_cache_test.cpp` | **一部**。`mds-mmert/src/exec/snapshot.rs` で 2 枚のカラー面と深度面の再利用、編集・再生時の破棄条件、サイズ変更、形式とクリア状態に応じた借用、確保失敗時の解放と復帰を確認。`mmert/host/post.rs` で退避前後の色と深度、`app_mme/window.rs` でリサイズ前の画像保持を確認。複数の HRESULT の注入と実機での D3D9 Reset は対象外。 |
| `embedded_mme_resources_test.cpp` | **一部**。`app_mme/menu.rs` と `mds-app/tests/ui_coverage.rs` で egui のメニュー、割り当て、ログ、About の操作を検査。Win32 のメニュー、ダイアログ、アイコン群と各画像 ID、RCDATA 117/118、マニフェストの PE 資源検査は旧版固有。 |

## Rust での再現

診断の `--mds-mme-dump`、`--mds-frame-dump`、`--mds-frame-dump-4096` は MME 描画先の RGBA8 を PNG に保存する。表示用の合成と通常の `--frame-dump` では不透明にする。回帰 `diagnostic_png_preserves_the_effect_alpha` はアルファ 0、128、191、255 を同一 RGB で確認する（#360）。

GUI の「画像ファイルに出力」は、MME が有効なときに出力サイズで描画し、PNG では描画先の RGBA を保存する。録画は表示用と独立した MME 描画先を使う。AVI は再生開始時から GIF を評価して BGR24 で保存する。連番 PNG では従来の初回描画のタイミングを保つ。

エフェクト未読込時の `--mds-mme-dump` は、最初の指定コマの PNG と診断テキストを保存して終了値 1 を返す。#369 の Wine 採取記録では `plain`（2、5 コマ）は 0 が1回、1 が6回、`pairmove1`（0 コマ）は 0 が2回、1 が5回だった。各試行の終了値を個別に集計し、診断と出力ファイルの一致を別に記録する。Rust の回帰では新規出力先への再試行でも終了値 1、診断2種類、先頭コマの2ファイルのバイト一致を確認する。

MME の光源投影には Win64 D3DX9 の単精度演算順を使う。影距離 8875、通常距離、動くモデルの固定入力で逆行列と積をそれぞれ照合する。実行時の LP0 は16成分ごとに `abs(差) <= 1e-5 × max(1, abs(旧版値))` で判定する（#354）。

リポジトリのルートから実行する。Linux x64 での例を示す。既に用意した場合は先頭 2 行を省き、`MDS_CORPUS` を `ray-mmd` の親に、`MDS_VKD3D_LIB` をリポジトリのパッチを適用した vkd3d-shader 2.1 の実ファイルに合わせる。Ray の固定コミットは `218a91cd1c53f49850b2772ebbcb98bf258e75b1`。GPU は Vulkan の llvmpipe でも実行できる。

```bash
bash tools/fixtures/fetch_corpus.sh
bash tools/vkd3d/build.sh linux-amd64
export MDS_CORPUS="${TMPDIR:-/tmp}/mds-corpus"
export MDS_VKD3D_LIB="${TMPDIR:-/tmp}/mds-vkd3d/linux-amd64/lib/libvkd3d-shader.so.1"
cd rust
cargo test --locked -p mds-mme -- --nocapture
cargo test --locked -p mds-mmert --lib --test anime --test control --test host \
  --test offscreen --test texture_value --test emm --test material_textures -- --nocapture
cargo test --locked -p mds-app --lib --test app_mme --test ui_coverage --test viewport -- --nocapture
cargo test --locked -p mds-mmert --test effect_types --test corpus -- --nocapture --skip ray_mmd
MDS_MMERT_ONLY='ray.fx' cargo test --locked -p mds-mmert --test corpus ray_mmd -- --nocapture
```

最後の絞り込みはファイル相対パスに `ray.fx` を含む 2 件を選ぶ。全件を調べる場合は環境変数の指定と `ray_mmd` を外す。プランの一致と、GPU が各パスを実行できたかは別々に集計する。`SKIP`、`skipped`、`ignored` や対象 0 件を合格に含めない。アダプター別ハッシュの未採取も成功扱いしない。基準ファイルや許容値の書き換えは不要。

## 旧版の再取得

同じリポジトリから固定コミットを空の別フォルダーに展開する。現行のビルドツリーや作業ファイルを上書きしない。以下は PowerShell で Windows x64 の VS 2022、Conan 2.27.1、Microsoft の DirectX June 2010 ランタイムと、上記の Ray を利用する例。

```powershell
$old = Join-Path $env:TEMP ("mds-mme-old-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $old | Out-Null
git archive --format=tar --output="$old/base.tar" 0c3055369d22b58759e4cc74c2ef8c4d23da263a
tar -xf "$old/base.tar" -C $old
Set-Location $old
$ray = Join-Path $env:MDS_CORPUS 'ray-mmd/ray.fx'
$env:CONAN_HOME = Join-Path $PWD 'out/old-conan'
conan profile detect
$settings = @('--profile:all', 'profiles/x64', '-s', 'compiler.cppstd=17', '-s', 'build_type=Release', '--build=missing', '--lockfile=')
conan create recipes/bullet275 @settings
conan install . @settings --output-folder=out/ci
cmake -S . -B out/ci/build -G "Visual Studio 17 2022" -A x64 -DBUILD_TESTING=ON -DMIKUDANCESTUDIO_DIAG=OFF -DCMAKE_TOOLCHAIN_FILE="$PWD/out/ci/build/generators/conan_toolchain.cmake" -DMIKUDANCESTUDIO_RAY_TEST_EFFECT="$ray"
cmake --build out/ci/build --config Release
ctest --test-dir out/ci/build -C Release -R '^(mme_|embedded_mme_resources)' --output-on-failure
```

旧 HAL 試験の終了 77 は未実施。Linux では初期化とオブジェクトキャッシュだけを次の手順で直接実行できる。

```bash
old=$(mktemp -d)
git archive 0c3055369d22b58759e4cc74c2ef8c4d23da263a | tar -x -C "$old"
cd "$old"
for name in mme_initialization_test mme_host_object_cache_test
do
  clang++ -std=c++17 -I third_party/mmeffect/include "tests/$name.cpp" -o "$old/$name"
  "$old/$name"
done
```

## 実測した差と回帰条件

旧版は上記 2 本を Linux で、残りを MinGW-w64 と Wine の D3D9 HAL で検査した。MinGW 側では旧版の MME 実装を試験ごとにリンクし、ホストの `GetPmdNum` は `src/app/late_ports.cpp` から同じ関数を抜き出した。PE の資源検査とコマンドの測定には別途用意済みの旧 x64 実行ファイルを使用した。実行ファイルの SHA-256 は `e15deb6f5aa7d86af247cf8716f8847f4b7496689a48e79b3071dfca7badba8e`、Microsoft 製 `d3dx9_43.dll` は `84b900dbd7fa978d6e0caee26fc54f2f61d92c9c75d10b35f00e3e82cd1d67b4`。サウンドのない環境では DirectSound 初期化が先に失敗するため、Wine には ALSA の null 出力を使った。

旧版 15 本のうち 14 本は成功。`mme_offscreen_turn_test` は `Ray carrier binding missing` で終了 1 になった。別コピーで同じ呼び出し直後に状態を採取すると、`DeferredLighting` のシェーダーの組み合わせ・世代は適合していたが、`ValidateTechnique` が `0x88760822`（`D3DERR_UNSUPPORTEDTEXTUREFILTER`）を返し、`sceneTechIndex` が −1 になっていた。この条件を飛ばしていない。独立した `mme_ray_smoke_test` は 39 リソース、技法 1 件、31 回のバッファ描画、`hr=0`、`runFailed=0`。

### シェーダーのダイアログと出力

1. 空のディレクトリに `tests/fixtures/rust/` の `chain8.pmx`、`morph4.pmx`、`golden2/floor.x` と `mmegold/` の `control.pmm`、`control.emm`、`control.fx` をコピーする。旧版はアプリケーションと DLL の横で実行し、EMM の `$(mmegold)\control.fx` を `control.fx` に変更する。別の場所の Rust バイナリでは FX の絶対パスを使う。改行と Shift-JIS のバイト列を維持する。
2. 基準の `control.fx`、`ps_3_0` を `ps_2_0` に変えたもの、`PixelShader = compile ps_3_0 PS();` を削ったもの、世代を混在させた上で `pass P0` に `<int Script=1;>` を足したものの 4 通りを用意する。
3. それぞれを EMM の `[Effect]` の `Pmd0` に割り当てて下表の 8 コマンドを実行する。さらに `Pmd0 = none`、`Pmd0[0] = <FX のパス>` に変えて最初の 4 コマンドを繰り返す。毎回空の出力先を使う。`out` は既に存在するディレクトリにする。

| 旧形式の引数 | 元の FX での結果 | 混在・PS なし・混在と Script 不正 |
|---|---|---|
| `--mds-mme-dump control.pmm out 0` | 0、PNG と MME パラメーター | 1、出力なし |
| `--mds-frame-dump control.pmm out 0` | 0、PNG | 1、出力なし |
| `--mds-frame-dump-4096 control.pmm out 0` | 1、PNG 保存後に 4096 角の影マップの検査が失敗 | 1、出力なし |
| `--mds-trace control.pmm out/control.trace 1` | 0、トレース | 1、出力なし |
| `--mds-mesh-dump control.pmm out floor.x` | 0、メッシュ記録 | 1、出力なし |
| `--mds-msaa-probe control.pmm out/report.txt` | 0、サンプル記録 | 1、出力なし |
| `--mds-edge-probe control.pmm out/report.txt 0` | 0、エッジ記録 | 1、出力なし |
| `--mds-ground-probe control.pmm out/report.txt 0` | 0、地面影記録 | 1、出力なし |

上記 48 件で両版の終了コードと生成ファイル名が一致した。比較しているのは出力の有無と種類で、PNG 全画素の一致は別の試験で見る。混在だけで SAS の読み込みや単体コンパイルを失敗させない。`mmert/effect_types.rs` と `app_mme/probe.rs` がこの区別を検査する。

### 実行中のエラーと画素の読み戻し

- `mmegold/post.pmm` と `post.emm` の FX に元の `post.fx`、`Work` を `texture2D` から `texture` に変え `RenderColorTarget0=Work[0];` にしたもの、同じ変更を `Small` に加えたものを用いた。`--mds-mme-dump post.pmm out 0` と `--mds-trace post.pmm out/post.trace 1` の計 6 件はいずれも終了 0。前後の不正な指定は 0 番または 7 番のコマンド、`hr=0x00000001` として一度だけログに残る。再読み込みまで処理を停止し、次フレームでも `VIEWPORTPIXELSIZE` は 640×360。3 通りの `post-0.mme.txt` が両版で一致した。
- 同じ PMM で `app_mme/texture-value.fx` を `post.fx` にコピーする。`A2R10G10B10`、`A2B10G10R10`、`A8R8G8B8`、`A16B16G16R16F`、`A32B32G32R32F` の各 `Format` で出した `post-0.mme.txt` 全文が一致した。2×1 画素を 3 要素に読み、10 ビットの両形式で赤 766/1023、緑 509/1023、青 253/1023、透明度 2/3、余りの 1 要素は全て 0。未対応形式、キューブ、ボリュームは旧版の読み戻し失敗時と同じく 0 にする。wgpu で扱っていない旧 16 ビット整数形式の追加は別途必要。
- 旧プランは小規模 5 件と Ray 515 件の計 520 件が一致。小規模 5 件の GPU 実行は 3 件成功、2 件は基準どおり読み込み時に拒否された。別に、パス名に `ray.fx` を含む 2 件（実物の `ray.fx` と `Time of fog with godray.fx`）の GPU 実行は 2 件とも省略なしで成功した。llvmpipe（LLVM 20.1.2、Vulkan）での `app_mme` の画像試験は既存の判定対象 7 シーンを通過した。判定対象外の Ray の 0、30 フレームは両方とも一致率 0.98724、平均差 1.809 で画像基準に達しなかった。判定対象と許容差は変更していない。

### 標準描画の共用 toon01 とアクセサリー

固定機能で自己影を使わない場合、別ファイルを解決できなかった共用 `toon01.bmp` は組み込みの `toon01.png` を使う。明示的なテクスチャと自己影の暗色はそれぞれの経路を使う。

正の自己影モードでは、深度マップを利用できない場合も影付きアクセサリーに効果側の照明を適用する。影の深度はモード1では線形補間し、モード2では未描画値の寄与が0より大きく1/256未満のときに係数を丸める。 効果側のアクセサリー法線には旧シェーダーと同じくワールドの並進を含める。

効果付き加算モデルの後に標準アクセサリーを描く組合せでは、主画面の暗黙のサンプル数を4点とし、共有色・深度上で合成してから解決する。ウィンドウの明示サンプル数は呼出元に従う。

### 診断 PNG と地面影のアルファ

標準の地面影で透過合成を切った場合は、地面影パスの出力色とアルファを書き込む。地面影で透過合成を指定した場合は従来のRGB合成を使う。通常の効果パスは描画元と描画先のアルファの最大値を引き継ぎ、`SeparateAlphaBlendEnable=false` が指定された場合はRGBと同じ合成を使う。表示の読み戻しでは不透明な出力を維持する。

## セルフシャドウ時の手法とループ変数

`mds-app/tests/app_mme/requested.rs` の `self_shadow_` 試験は、旧 Windows x64 版で採取した `--mds-mme-dump` の変数と画面を調べる。`--mds-mme-dump` は、読み込み時の表示と再生直後の表示を経て 0 フレームを保存する。保存画像だけでは、読み込み中に実行した手法の影響は分からない。`object-ss.fx` は通常の `object` で赤、`object_ss` で緑を描き、それぞれ `Plain` と `Lit` に最終ループ番号を残す。未実行なら −1、2 回のループ後は 1 になる。

Rust の試験には GPU アダプターと `MDS_VKD3D_LIB` が必要。リポジトリの `rust/` から次を実行し、`SKIP` が出ていないことも確認する。

```sh
cargo test --locked -p mds-app --no-default-features --test app_mme self_shadow_ -- --nocapture --test-threads=1
```

旧版で最初の事例を採取するときは、旧アプリと DLL の横に `tests/fixtures/rust/` の `chain8.pmx`、`chain8.pmd`、`golden2/shadow_floor.x`、`golden2/selfshadow.pmm`、`mme/effects/objects.fx` をコピーする。次の `selfshadow.emm` を作成し、空の出力先 `out` に `MikuDanceStudio.exe --mds-mme-dump selfshadow.pmm out 0 30` で出力する。別のディレクトリの Rust 実行物で再現する場合は FX の絶対パスを使う。

```ini
[Info]
Version = 3
[Object]
Pmd0 = chain8.pmx
Pmd1 = chain8.pmd
Acs0 = shadow_floor.x
[Effect]
Default = none
Pmd0 = objects.fx
```

- `selfshadow-0.mme.txt` と `selfshadow-30.mme.txt` で `param Idx - 0 2 1x1x0 1` を確認する。先頭モデルへの割り当てを `Pmd1` に変えても同じ。両モデルとも PMM の `toon` が 1 のときだけ `object_ss` が動く。0 または 2 を読み込んだ場合の `Idx` は 0。
- この入力の輪郭色は PMX と PMD のどちらも `param EdgeColor EDGECOLOR 1 3 1x4x0 0 0 0 1`。PMD はスキニング後も読み込み時の不透明な黒を保つ。PMX の更新後の材質色は `mds-mmert/tests/material_textures.rs` の `sampled_slots_follow_the_draw_snapshot_without_sticking` で確認する。
- 試験では影を切るキーを 2 フレームに置く。0 フレームは緑、2 フレームは赤。読み込み時の編集モードが 0 または 1 なら 0 フレームで `Plain` は既に 1、2 以上なら −1。影の距離はこの手法の選択に影響しない。
- アクセサリーに割り当てた場合は、0 フレームでは保存した影の状態、再生が進んだらキーの値を使う。本体の手法がない場合は標準描画に戻り、輪郭用の手法は独立して選ぶ。
- ウィンドウ試験は編集中、再生中、停止後に描画したテクスチャ、各描画前後の PMM、別名で保存したプロジェクトの再読み込みを照合する。

### 地面影、輪郭、影マップを分けて調べる

`rust/` で次を実行する。`MDS_VKD3D_LIB` にはプロジェクトのパッチを適用した vkd3d-shader を指定する。GPU やライブラリを検出できず `SKIP` が出た場合は未検証とする。

```sh
cargo test --locked -p mds-app --no-default-features --test app_mme requested::shadows -- --nocapture --test-threads=1
```

旧 Win64 と手で照合する場合は、前節のプロジェクトで `objects.fx` の代わりに `rust/crates/mds-app/tests/app_mme/shadows.fx` を指定する。編集モード 2、グリッドなし、地面影あり、両モデルの輪郭の太さ 8 にそろえる。試験の `project` が行う変更と同じ。0 フレームの画像と `.mme.txt` の両方を確認する。

| 割り当て | Ground | Edge | Depth | 画像で確認する箇所 |
| --- | ---: | ---: | ---: | --- |
| Pmd0 | 1 | 1 | 1 | PMX 本体は緑、輪郭は青。床の外に赤い地面影が見える |
| Pmd1 | 1 | 1 | 1 | PMD の輪郭は青。床が先に投影されるため、重なった部分に赤い地面影は出ない |
| Acs0 | 1 | −1 | −1 | 床の投影は赤。モデル用の輪郭と影マップの手法は動かない |

- `Ground` は `shadow`、`Edge` は `edge`、`Depth` は `zplot` で更新される。未実行なら −1、2 回のループ後は 1。PMX の材質フラグ 0x02、0x10、0x04 を順に外すと、対応する値だけ −1 になる。輪郭色のアルファ 0 は両方の影を抑え、拡散色のアルファ 0.98 は影マップだけを抑える。
- 灯りを上に向けると地面影が消える。輪郭の太さ 0、負の太さ、加算合成のいずれも輪郭だけを消す。加算合成でもパスに `DestBlend=InvSrcAlpha` を指定すると白背景に緑のモデルが見える。
- PMX の輪郭色を (0.25, 0.75, 0.5, 0.45) にする。セルフシャドウを有効にした状態では `EDGECOLOR` はこの色で、`GROUNDSHADOWCOLOR` のアルファは 0.65。全体を無効にすると輪郭色は先頭の頂点色 (127, 191, 63, 114) を 255 で割った値、地面影のアルファは 114 / 255 × 0.65 になる。標準の地面影にも頂点のアルファが掛かる。
- `zplot` だけを残し、ピクセルシェーダーの出力を黒と白で切り替える。標準描画の PMD と床で影の面積が変わる。オフスクリーン描画と後処理の `ScriptExternal` では、地面影と輪郭は描画先ごとに、影マップはフレームごとに描く。
- 2 フレームでセルフシャドウを切ると、直前の `matLightViewProj` が残る。モデルより後に影付きの床を描く場合は床の配置が掛かる。この床の拡大率は 4 なので、`LV` の先頭要素は直前の 4 倍になる。床をモデルより先に描く場合は 1 倍になる。

### 読み込み直後だけ表示されるモデルを調べる

`rust/` で前節と同じ描画環境を使い、次の試験を実行する。

```sh
cargo test --locked -p mds-physics --lib the_initial_paint_settles_once_before_model_keys_take_effect
cargo test --locked -p mds-app --no-default-features --test app_mme requested::opening -- --nocapture --test-threads=1
```

旧 Win64 と照合するときは、前節の `Pmd0` 用 FX に `opening.rs` と同じ `VP` と `Visible` を足す。PMM で保存した表示をオンにし、表示キーを 0 フレームでオフ、2 フレームでオンにする。`--mds-mme-dump` に 1 と 5 を指定し、次の点を確認する。

- 物理演算は停止中に一度だけ初期化する。読み込み中には保存した表示で描き、その後に先頭のキーを適用する。1 フレームの画像には緑の本体がなく、`Visible` は 0。読み込み中の描画が設定した `Ground`、`Edge`、`Depth` はいずれも 1 のまま残る。
- 1 フレームの `VP` は旧版の主ウィンドウ内の描画領域に依存する。Rust の診断では `MDS_FRAME_DUMP_PICTURE_VIEWPORT=左,上,右,下` にその領域を指定する。未指定時は出力の 640×360 を使う。投影の縦横比には PMM の出力寸法を使う。5 フレームでは緑の本体が見え、`Visible` は 1、`VP` は録画用の 640×360 になる。
- 保存表示を 0 または 2 にすると、読み込み時には非表示となり、1 フレームでは `Depth` が −1 のままになる。表示キーを 2 にしても読込時にはオフとして扱う。
- `--mds-frame-dump` と `--mds-frame-dump-4096` は読込後に指定フレームだけを描く。`--mds-mme-dump` は再生直後に一度描き、指定外のフレームも毎回描く。描画がないフレームでも物理は進む。MME の割り当てがない場合も、最初に 0 を指定した場合と途中のフレームから指定した場合の同一フレームの姿勢を比較する。

### 描画番号が 0、重複、255 のとき

前節の `requested::opening` と次の試験を実行する。PMM の `selection.combo_index` はモデルの描画番号で、物理演算の順番を表す `display_order` と区別する。

```sh
cargo test --locked -p mds-mmert --test host -- --nocapture --test-threads=1
```

旧 Win64 の `--mds-mme-dump` では、手法が実行されたかを `Depth`、`Ground`、`Edge` で確認する。先頭モデルを表示し、効果を `Pmd0` にだけ割り当てる。PMD の描画番号を 2、床の描画番号を 0 にする。表の「先描き数」はモデルより前に描くアクセサリーの数。

| PMX の描画番号 | 先描き数 | Depth | Ground | Edge | Visible |
| --- | --- | --- | --- | --- | --- |
| 0 | 0 | −1 | −1 | −1 | 1 |
| 0 | 1 | 1 | 1 | 1 | 1 |
| 1、254 | 0 | 1 | 1 | 1 | 1 |
| 2、3 | 0 | −1 | −1 | −1 | 1 |
| 255 | 0 | 1 | −1 | −1 | 1 |

- `ExpGetCurrentObject` がモデルに返す値は、描画番号に先描き数とアクセサリー数の小さい方を加えたもの。0 は対象なし。先描き数 0 で番号 2 は後の PMD、番号 3 は床の登録と重なる。割り当て元の表示を読む `CONTROLOBJECT` は、描画手法が選ばれない場合も更新する。
- 同じ PMX を別スロットに入れ、番号を同じにすると、本体は先頭スロットの形状に最後に登録した物体の効果が掛かる。先頭だけ非表示なら後の本体も描かない。影マップは番号に関係なく各スロットを調べる。
- 同じ床を別名でもう一つ追加し、倍率を 0.4 と 0.25 にする。両方の描画番号が 0 で後の床に効果を割り当てると、`WORLD` の先頭は 2.5、`LV` の先頭は約 −0.082104355。先描き数を 1 にすると本体より後に描いた地面影の投影が残り、`WORLD` の第 2 行先頭が −1.25 になる。
- `a_host_drawn_model_hides_an_effect_model_behind_it` と `an_accessory_effect_hides_only_its_selected_material` では、複製直後の番号が重なる状態を先に検査する。続いて番号を分け、前後の遮蔽と透過を検査する。

## オフスクリーンの先頭段と書き出しの再測定

### オフスクリーン先頭段（#358）

固定 MME ターゲット群の各 PMM に、同じフォルダの EMM、FX と素材を置き、
`mds-app --mds-mme-dump test.pmm out 0` で PNG と診断を採取する。
固定比較は画像一致 189、拒否理由一致 26、画像差 18。プローブの診断文差 17 件は
別集計する。元 FX と参照を保持し、先頭段を読むための診断 FX は別フォルダに置く。

1. 診断コピーの確保済み Work の表示を先頭レベルに切り替える。元の Write を通した
   先頭色と、同じ補間の U、V、頂点で乗算した 3V をそれぞれ RGBA8 へ分割出力する。
   640×360 の表示から各テクセル中心を抜き出して値を復元する。
2. 固定入力の縞では `frac(8*U) > 0.25` が赤／緑、`round(frac(3V)*255)` が青。
   旧 Win64 は測定済みの頂点側 3V、Rust は測定済みの V をピクセル側で 3 倍した値を
   使って元の先頭色を再構成する。マスク試料は `U < 0.5` の両色を選ぶ。
   境界をまたぐ成分と 1 階調の丸め差は、この段階で現れる。
3. 再構成した先頭色から既存と同じ縮小・表示を両側で別々に行う。半分の整数寸法に
   縮小する各軸で、テクセル中心に対応する入力位置を求め、線形重みを 1/256 に丸める。
   8bit の色は `(左*(256-重み)+右*重み+128)/256` の整数除算を使う。
   302、304、306、310、312、401〜403、431〜438、501〜504 の 20 件で
   表示 RGB の残差は双方とも 0。302 と 310 は対照。旧先頭段を投入して縮小段だけを
   Rust で再生した別対照 11 件も一致した。通常出力の未解消 18 件は維持して記録する。

### 静止画の透明と録画（#360）

`cargo test --locked -p mds-app --test app_mme diagnostic_png_preserves_the_effect_alpha` を
指定の vkd3d と Vulkan で実行すると、同じ RGB で診断 PNG の A が 0、128、191、255、
通常の `--frame-dump` の A が 255 になる。実 GUI の「画像ファイルに出力」または
`image.save` で MME の透明な最終色を PNG に保存し、AlphaBlendEnable 無効の静止画で
同じ高さ・中心位置の RGBA を比較する。旧 Win64 影の 280 枚と、そのうち
3×3 一様な A の点は別に集計する。

録画は実 GUI と `video.record` の track／live で、同じ PMM・61 コマ・同じ出力寸法を
指定する。PNG は `ffmpeg` の RGBA、AVI は復号後の RGB で各コマのハッシュを比較し、
PNG の 0 コマの RGBA は個別にも比較する。固定実測では 3 経路の AVI が 61/61 一致。
PNG は track と live が 61/61、GUI と各 agent が 60/61 一致し、0 コマだけ
RGB 31,994 画素、A 0 画素の差。全連番の A は 255。この差は、GUI の PNG 連番が初回描画を
保持する一方、AVI は記録開始時から GIF を評価して BGR24 を書くため、同一条件でも
0 コマで別の RGB が記録され得ることと整合する。
