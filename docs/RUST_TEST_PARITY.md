# 旧 C++ 試験と Rust の挙動検証

比較元は `52b1d2ed72fe07dc93a8afd43ecf60624bbe265c` に固定した。`tests/*.cpp` のうち `mme_*`、`embedded_mme_resources*`、`bullet_*` を除いた38本と `src/tools/*_test.cpp` の2本が対象。40本には試験用 DLL と x87 の参照実装も含む。ソース数を実行可能な試験数として数えない。

**照合**は対象の振る舞いを Rust で検証するケース、**一部**は残りの観測項目があるケース、**固有**は旧処理系や旧 API に依存するケースを示す。Rust の欄は `rust/crates/` からの相対パス。`app/` は `mds-app/tests/`、`doc/` は `mds-doc/tests/` を表す。

## 固定画像とモデル入力

背景の固定試料 `picture.jpg` は、原寸 32×24 の RGB 各成分を保存済みの D3DX9_43 採取結果と比べ、最大絶対差 6、全画素のアルファ 255 を回帰条件とする。拡大表示の結果は別に計測する（#362）。

ボーン数 0 のモデルと、旧出力に残る頂点のボーン参照は PMM の保存と再読込で保持する。ボーン自体の親参照が不正なモデルは追加を拒否し、編集中のプロジェクトを保持する（#367）。

## 対応表

40本の内訳は照合25本、一部11本、固有4本。旧ソースは比較元のコミットに保存し、現行版では Cargo と Windows の Rust 検証ツールで検査する。

| 比較元 | 範囲 | Rust の検証箇所 | 検証できる挙動と残る差 |
| --- | --- | --- | --- |
| `tests/accessory_drag_test.cpp` | 照合 | `app/ui_viewport/drag_precision.rs` | 位置と回転の全軸、他の軸・カメラを変更しないこと、アクセサリ未選択。 |
| `tests/accessory_selection_test.cpp` | 一部 | `app/ui_timeline/navigation.rs` | スロット0と254、他行の解除、影フラグの保持と前後移動。旧画面の再描画回数は観測しない。 |
| `tests/axis_mesh_test.cpp` | 照合 | `mds-accessory/tests/x_files.rs`、`app/ui_viewport/geometry.rs` | `axis.x` を製品に埋め込み、6材質を D3DX 出力順に各17語で照合。画面では軸の向きと位置、ボーン・ジョイントごとの表示条件も確認する。 |
| `tests/background_hotkeys_test.cpp` | 一部 | `app/ui_model/window.rs`、`app/ui_model/bone.rs` | A・S・D のモードと入力欄の抑止。[48通りの入力](RUST_UI_EVENTS.md)を再生。OS からの配信は未確認。 |
| `tests/bone_binding_test.cpp` | 一部 | `doc/slot_boundaries.rs`、`app/ui_dialog/model_dialogs.rs` | 外部親の解除、対象外のモデル・地面 `-2`・適用区間の保持、ダイアログの確定と取消。全ての空モデルの並びは未照合。 |
| `tests/bone_mirror_paste_test.cpp` | 照合 | `doc/panel.rs` | 左右名の一致と不一致、対になるボーンの選択、反転後の姿勢、履歴の折り返し、空のコピー、存在しない名前の履歴枠。 |
| `tests/bone_pick_test.cpp` | 照合 | `app/ui_viewport/math.rs`、`app/ui_viewport/mouse.rs` | 物理モード0〜3、表示とボーン種別、固定軸の7・8画素境界、重複時の循環と Shift 切替。 |
| `tests/camera_position_test.cpp` | 照合 | `doc/save.rs` | XYZ の一括再生、編集、キー登録、保存、隣接する再生設定。旧構造体の32・64ビット位置は Rust の保存形式に依存しない。 |
| `tests/camera_world_transform_test.cpp` | 一部 | `app/camera_canonical.rs`、`app/ui_viewport/mouse.rs`、`doc/camera_reload.rs` | 親切替、追従、姿勢と手編集の分離、再読込。D3D9 の World・View・ライト設定回数は未照合。 |
| `tests/charset_conv_test.cpp` | 照合 | `mds-doc/src/charset.rs`、`mds-doc/src/charset/windows.rs` | 空入力、起動時の ASCII、CP932 の優先、ロケール 4 枠の順序、全候補の失敗とバッファ不足を確認。[変換条件](RUST_CHARSET.md)と下記の Wine の差を参照。 |
| `tests/d3dx_import_probe.cpp` | 照合 | `tests/d3dx_import_probe.rs`、`tests/check_d3dx_imports.py` | 検証用 PE の直接インポート、移動・拡大・積・転置と回転角。 |
| `tests/dialog_order_arrays_test.cpp` | 一部 | `doc/slot_boundaries.rs`、`app/ui_dialog/model_dialogs.rs` | 欠番を含むモデル99、アクセサリ7・254の独立した並び替え。旧ダイアログ毎の一時配列寿命は未観測。 |
| `tests/drag_precision_test.cpp` | 一部 | `app/ui_viewport/drag_precision.rs`、`mds-app/src/ui/accessory_panel.rs`、`doc/panel.rs` | x64 での12組の上下移動と修飾キー、角度表示とボーン初期化の丸め。画面から到達できない選択状態は後述。 |
| `tests/global_key_registration_test.cpp` | 照合 | `doc/global_registration.rs` | カメラ・照明・影・重力の相対貼り付け、先頭・中間・末尾、重複、1万件満杯での上書き、リンク順。 |
| `tests/incomplete_d3dx_runtime.cpp` | 照合 | `tests/incomplete_d3dx_runtime.rs`、`tests/check_d3dx_loader_failure.py` | Windows CI で欠損 DLL を一時ディレクトリに置き、終了値と main 未到達を確認する。 |
| `tests/input_sequence_test.cpp` | 一部 | `app/ui_model/window.rs` | Ctrl+Z と Enter、P と Enter、X・Enter・A、Ctrl+V と F、Ctrl+V と Ctrl+C、P と F を両到着順で検証。Shift 併用時の優先順位と、録画中の P・F がステータスを変えないことも照合。入力欄とモードの抑止も確認。[15個の入力先](RUST_UI_EVENTS.md)を検証。個別の HWND は区別しない。 |
| `tests/mesh_fallback_test.cpp` | 固有 | `mds-accessory/tests/mesh_dump.rs`、`mds-mmert/tests/host.rs` | メッシュ内容と標準の描画経路を別々に検証する。D3D9 の `MaxVertexIndex` 65535・65536 による切替と HRESULT の伝播は未再現。 |
| `tests/mmd_math_test.cpp` | 固有 | `mds-math/tests/d3dx_vectors.rs`、`mds-crtmath/tests/digests.rs` | x64 の DLL と UCRT を照合。旧 MSVC Win32 の12モード、固定29演算と CPU 依存3演算の全体は未照合。 |
| `tests/mmd_math_x87_reference.cpp` | 固有 | 上記の旧 x86 専用の参照実装 | 同じ CPU の x87 命令との比較が必要。#257 の全入力走査とは別の検証。 |
| `tests/model_frame_seek_test.cpp` | 一部 | `mds-pose/tests/model_frame_seek.rs`、`mds-pose/tests/l2_parity.rs` | 線形補間の880ケースを比較。旧スタブ特有の非線形係数、通知順、内部カーソルを含むメモリ全体のハッシュは別記。 |
| `tests/model_initialization_test.cpp` | 照合 | `mds-kinect/tests/model_initialization.rs` | 回転17組、23関節と30履歴、全690組の Y の `-999`、空の記録。 |
| `tests/model_key_reduction_test.cpp` | 照合 | `mds-ops/tests/ops/unused.rs` | ボーン60万、モーフ2万、表示千件の終端で前後比較。非有限値と符号付きゼロ、補間と物理、2本目の IK と外部親も確認。 |
| `tests/model_key_selection_test.cpp` | 照合 | `app/ui_physics/rows.rs` | 物理有効フレームの選択、モーフ・IK・外部親と連結情報の保持、カメラ側の選択保持。 |
| `tests/model_lifetime_test.cpp` | 照合 | `app/model_load.rs`、`app/editor.rs`、`app/ui_model/model.rs` | 空・途中で切れた PMX、同名の破損データ、範囲外の頂点を拒否して選択・物理・保存内容を保つ。同名の別モデルを読み込み、片方を削除できる。 |
| `tests/morph_navigation_test.cpp` | 照合 | `app/ui_timeline/navigation.rs` | 表示順と内部番号が逆のモーフで、単一・複数・未選択・モーフなしの前後移動。 |
| `tests/option_dialog_test.cpp` | 一部 | `app/ui_dialog/forms.rs`、`app/ui_dialog/replay.rs`、`doc/slot_boundaries.rs` | 重力 XYZ への個別入力、他軸保持、全ゼロの補正、モデルの描画順・計算順。旧トラックバーのメッセージ列は未再現。 |
| `tests/physics_gizmo_reset_test.cpp` | 固有 | `app/ui_physics/bodies.rs` | 剛体表示位置は確認。D3D9 のデバイス消失、リセットをまたぐ物理表示用バッファの破棄・再作成は未検証。 |
| `tests/physics_scene_dispose_test.cpp` | 照合 | `app/model_load.rs`、`app/editor.rs`、`mds-bullet-core/tests/mmd_step_clock.rs`、`mds-physics/tests/physscen.rs` | 空・実モデルの反復差し替え、旧剛体と半端な経過時間を引き継がないこと、再開後の出力を確認。 |
| `tests/pmd_skinning_test.cpp` | 照合 | `mds-skin/tests/pmd_skinning.rs` | 全4099頂点、ウェイト0〜100、法線・UV・輪郭・色の各出力を連続8回確認。 |
| `tests/pmm_display_group_save_test.cpp` | 照合 | `doc/save.rs` | グループ数0・1・255、全バイト値の真偽化と後続フィールドの位置、元配列の保持。 |
| `tests/pmm_playback_options_test.cpp` | 照合 | `doc/save.rs` | カメラ基準値0・1・2・255を含む12バイトを保存し、読込後の再生オプションまで確認。 |
| `tests/pmx_buffer_failure_test.cpp` | 一部 | `app/model_load/gpu.rs`、`mds-app/src/ui/file.rs`、`mds-formats/tests/truncation.rs` | wgpu の上限で頂点・索引の確保失敗、日英の通知文、作業保持と再試行を確認。輪郭と索引転送の失敗は検証用コピーで個別に発生させた。 |
| `tests/skeleton_tracking_test.cpp` | 照合 | `mds-kinect/src/joints.rs`、`mds-kinect/src/register.rs`、`mds-kinect/tests/pose_oracle.rs` | 関節対応、消失値、履歴シフトと平滑化の上下限、記録からの反映。 |
| `tests/timeline_selection_test.cpp` | 照合 | `mds-doc/src/timeline.rs`、`doc/slot_boundaries.rs` | 選択バイトの非ゼロ判定、符号付きフレーム順、空集合、全1万件と最終アクセサリの選択解除。 |
| `tests/trace_format_test.cpp` | 照合 | `mds-pose/tests/trace_format.rs`、`mds-physics/tests/l2_parity.rs`、`app/trace_cli.rs` | ±0、非正規化数、最大値、非有限値、20万語の表記と復号、実際の L2 出力。 |
| `tests/ui_protocol_test.cpp` | 一部 | `app/ui_timeline/main.rs`、`app/app_media/audio.rs` | 3行×3列と空範囲、再生停止・シーク。旧固定長のヒット配列と DirectSound の停止通知プロトコルは対象外。 |
| `tests/undo_frame_test.cpp` | 照合 | `doc/panel.rs`、`app/ui_model/window.rs` | 空のキー操作でも47フレーム目へ戻り、履歴末尾をまたいで再実行し、同一入力内で登録できる。 |
| `tests/wave_data_chunk_test.cpp` | 照合 | `mds-media/tests/wav_dump.rs` | PCM 本文の直前で終わる有効なヘッダーと、不完全な `data`・短い長さ・負の長さ。 |
| `src/tools/frame_dump_args_test.cpp` | 照合 | `mds-app/src/dump.rs`、`app/frame_dump.rs`、`app/mesh_cli.rs`、`app/trace_cli.rs`、`app/render_probes.rs` | フレーム指定・重複・上限・出力保護、MSAA・輪郭・影、入力パスの UTF-16 長境界。 |
| `src/tools/script_parse_test.cpp` | 照合 | `doc/script.rs`、`mds-doc/src/script/parse.rs`、`app/script_cli.rs`、`doc/model_dialogs.rs` | スクリプト全体の構文、引用符と行番号、異常時の保存抑止、PMD・PMX の英語名と物理ダイアログ。 |

## 旧版と異なった動作

- アクセサリの初期角 `0.1f` で上下差が3のとき、X 回転は旧 x64 の `0x3e23d70a` に対し Rust が `0x3e23d708` だった。角度編集の逆変換で使用する円周率を保存側と統一し、表示では除算と乗算を単精度でそれぞれ丸めた。1000ラジアンの表示は `57295.7891` となる。
- Ctrl+Z と Enter の同時入力では、旧版は現在の99フレーム目から47フレーム目へ戻して登録した。Rust は Ctrl 修飾の Enter を取りこぼしていた。P と Enter の同時入力では、旧版は再生開始時に登録を抑止し、停止時には登録した。Rust は到着順に依存し再生直後にエラーを返す場合があった。1回の egui 入力で貼り付け、再生切替、復元、登録、ボーン選択を処理する順序をそろえ、再生切替後の状態で登録可否を判断する。Alt+Enter は全画面の操作として残す。

## モデル読込の失敗と物理の差し替え

旧 `src/model/add_model.cpp` はモデルを読み込めた時だけ選択と変更フラグを更新し、失敗時に仮のスロットを解放する。`src/model/pmx_load.cpp` は本体、輪郭、索引の順でバッファを作り、索引の書き込みを始める。旧試験はこの4段階で失敗を返し、書き込みは PMX の索引幅 2 と 4 の両方を試す。通知は失敗ごとに 1 回で、タイトルは日本語で「ファイル読込」「ファイル読込2」「CreateIndexBuffer」「pIndBuf->Lock」、英語では最初の2つが「open file」になる。

Rust では次の範囲を検証する。

- 変更前の Rust `2073ccb1929b19ed0e78881a0d0d9da315b55992` は、同名の壊れたデータを拒否した後、次の正常なモデル追加時にそのデータで既存モデルの物理を再構築していた。現在は文書内の各モデルを使う。異なる内容の同名モデルの区別は編集中の文書内に限る。PMM に保存するモデルの参照は従来どおりファイルパスである。
- モデルの追加は新しい文書・メッシュ・物理シーンが揃い、ウィンドウでは描画用バッファも準備できた時に確定する。範囲外の頂点を拒否しても元の選択と変更フラグが保たれ、修正した同じファイルを読み込める。モデル追加時には作業中の文書の複製が一時的に必要になる。
- `WindowViewport` で使うデバイスの `max_buffer_size` を 65,536 バイトに制限する。2,049 頂点の本体は 65,568 バイト、16,386 個の索引は 65,544 バイトで失敗し、2,048 頂点は上限ちょうどで成功する。標準描画器の本体は 32 バイト、輪郭は 16 バイト、索引は PMX 内の幅にかかわらず 4 バイト。旧 D3D9 が使う追加 UV ごとの頂点幅や索引幅とは異なる。
- パネルからの追加失敗では保存バイト列、選択、剛体の記録、編集履歴の取り消しと再実行を検査する。PMX・PMM のドロップでも作業を保持する。PMM 指定での起動時に 2 体目が失敗した場合は、元の PMM を保存先に持たない空シーンへ戻す。描画器だけを直接使う場合も、失敗したバッファを次の描画で再利用しない。
- `swing600-golden.pmm` の 25 剛体について、1/120 秒を 2 回与えて 1 回分の更新が起きることを確認する。半端な 1/120 秒を残してシーンを差し替える操作を 2 回繰り返し、それぞれ最初の 1/120 秒では初期姿勢のまま、次の 1/120 秒で姿勢が変わることを検査する。Rust では文書・物理シーン単位で所有するため、旧ポインタの解放後の値、16 バイト境界への配置、旧 Bullet のデストラクタ順は検査対象に含めない。

リポジトリのルートから、Linux の Vulkan アダプターを使って次のように確認できる。`SKIP: no wgpu adapter` が出た場合は描画関連の検証を完了扱いにしない。

```sh
cd rust
CXX=false WGPU_BACKEND=vulkan cargo +1.95.0 test --locked -p mds-app --test model_load -- --test-threads=1 --nocapture
CXX=false cargo +1.95.0 test --locked -p mds-app --lib ui::file::model_failure_matches_the_pmx_dialogs -- --exact
CXX=false cargo +1.95.0 test --locked -p mds-bullet-core --test mmd_step_clock
```

本体が同じ上限を通れば半分のサイズの輪郭も通る。輪郭と索引転送の追加検証では、`git archive HEAD` を別ディレクトリに展開した。コピーの `Renderer::prepare` で 2,039 頂点の時だけ輪郭サイズを 65,540 バイトにし、2,040 頂点の時だけ索引の `Queue::write_buffer` の書込開始位置を 0 から 4 バイトに変えた。`chain8.pmx` の頂点を各個数まで複製し、転送では `globals[2]` に 2 と 4 を指定して書き出した。旧版の `Lock` に対応する段階は wgpu での索引転送である。本体、輪郭、索引の両幅、転送の両幅を日英で試し、計12件とも失敗箇所で止まり、通知が1回に限られ、同名の上限内モデルで再描画できた。通知は OS の表示直前に引数を記録した。これは llvmpipe で実際に起こした検証エラーへの対応であり、物理メモリ枯渇、デバイス喪失、MME 独自の描画資源は測定していない。

## Rust の再現方法

通常の回帰試験は下記の Rust 側だけで実行できる。依存パッケージがローカルに揃っている場合は `--offline` を追加できる。アプリの描画試験には Vulkan などの動作するアダプターが必要で、今回の Linux 計測では Mesa llvmpipe と vkd3d-shader を使った。FFmpeg を使うメディア試験も含む。

```sh
cd rust
cargo test --locked --no-fail-fast \
  -p mds-pose -p mds-doc -p mds-kinect -p mds-accessory \
  -p mds-ops -p mds-skin -p mds-scene -p mds-trace -p mds-formats \
  -p mds-edit -p mds-media -p mds-physics -p mds-math -p mds-app
cargo fmt --all -- --check
cargo clippy --locked --tests --no-deps -p mds-app -p mds-doc -p mds-ops \
  -p mds-skin -p mds-kinect -p mds-media -p mds-pose -p mds-accessory -- -D warnings
```

個別に追う場合は次のコマンドで絞り込める。

```sh
cargo test --locked -p mds-app --test ui_model window::
cargo test --locked -p mds-app --test ui_viewport drag_precision::
cargo test --locked -p mds-doc --test global_registration --test slot_boundaries --test save
cargo test --locked -p mds-pose --test model_frame_seek --test trace_format
cargo test --locked -p mds-skin --test pmd_skinning
cargo test --locked -p mds-mmert --test host
```

初回の Linux 検証では上の14クレートで953件成功、失敗0件。既定で除外される `full_sweep` と `a_file_over_one_gibibyte_reads_back` の2件はこの集計に含めない。続けて物理キー選択と反転貼り付けに各1件を加え、該当する2本のテストバイナリの50件全てが成功した。`mds-mmert` の `host` は別に5件成功。再実行分を重複計上しない合計は960件となる。変更した8クレートの Clippy とワークスペースの整形検査も通過した。

同時押しの追加比較では、旧版で Ctrl+Shift+Z と Enter が復元後の 47 フレームに登録されることを確認した。Ctrl+Shift+V と F については、旧版が貼り付けと別フレームへの貼り付けをこの順に指示した（`WM_COMMAND` の 421、250）。Rust では 8 本を貼り付けた後に次のダイアログが開いた。クリップボードが空の Ctrl+V と Ctrl+C は、旧版の V、C の順で処理すると Rust の登録は 0 本になった。Rust ではキーの到着順を両方試した。修正前に失敗した 4 件を含め、修正後の `cargo test --locked -p mds-app --test ui_model --test ui_timeline` は 91 件成功。P と F の同時押しでは旧版の実際の再生処理と確認画面で、再生開始時も `408`、`250` の順で指示され、コピー済み 8 本で `paste to difference flame` が開くことを確認した。Rust で再生開始・停止時の両順、OK と取り消しを試験した。メニューによる貼り付けと録画中の F は引き続き抑止する。ボーンとアクセサリのどちらも確認前に貼り付けない。

アクセサリの角度は通常値と丸めの境界を合わせた 129 件で、旧版の UCRT と同じ設定で生成した文字列と一致した。

## 旧版の独立した再計測

以下は期待値の由来を確認する際の手順。Rust の実行結果から期待値を作り直さない。既存の作業ツリーを切り替えず、別ディレクトリに展開した固定コミットを使う。最初の3本は Linux でも動く。

```sh
set -eu
ref=52b1d2ed72fe07dc93a8afd43ecf60624bbe265c
old=$(mktemp -d)
git archive "$ref" | tar -x -C "$old"
cd "$old"
for src in tests/trace_format_test.cpp src/tools/frame_dump_args_test.cpp src/tools/script_parse_test.cpp
do
  clang++ -std=c++17 -O2 -Wall -Wextra -I src/tools "$src" -o run-old
  ./run-old
done
```

Windows x64 の基準は同じコミットの `.github/workflows/windows-build.yml` にある VS 2022、Conan 2.27.1、Release、旧 DirectX ランタイム。別展開したルートで以下のように準備する。`d3dx9_43.dll` が使える環境で実行する。全試験の起動には対象外の MME・Bullet も含まれるので、必要なら `ctest -N` に表示される試験名を `-R` で選ぶ。

```powershell
$env:CONAN_HOME = Join-Path $PWD 'out/old-conan'
conan profile detect
$settings = @('--profile:all', 'profiles/x64', '-s', 'compiler.cppstd=17', '-s', 'build_type=Release', '--build=missing', '--lockfile=')
conan create recipes/bullet275 @settings
conan install . @settings --output-folder=out/ci
cmake -S . -B out/ci/build -G "Visual Studio 17 2022" -A x64 -DCMAKE_TOOLCHAIN_FILE="$PWD/out/ci/build/generators/conan_toolchain.cmake" -DBUILD_TESTING=ON -DMIKUDANCESTUDIO_DIAG=OFF
cmake --build out/ci/build --config Release
ctest --test-dir out/ci/build -C Release --output-on-failure
```

今回の旧版実測では上記の単体3本と、MinGW x64 で生成した34本を Microsoft の `d3dx9_43.dll`、Wine64、Xvfb で実行した。通常の37本中35本が成功した。入力2本と PMX の失敗注入では試験に必要な製品ソースをリンクし、到達しない外部参照には終了コード91の停止処理を置いた。そこへの到達はなかった。物理関係には同じコミットの Bullet 2.75 を使用した。次の環境差を結果に含める。

- `charset_conv_test` では候補4文字のうち `Ğ` だけが Windows 期待値 `0x47` に対し Wine では `0xd0` だった。他の3文字は `a3 e0 da` で一致した。
- `pmx_buffer_failure_test` では Wine がダイアログの先頭の `Static` として本文のないアイコンを返した。別展開の試験側だけで `Static` を順に調べて空でない本文を読むと、5ケースのメッセージとバッファ作成順は全て一致した。元試験の失敗とは区別する。
- `incomplete_d3dx_runtime.cpp` は単独試験ではなく意図的に欠損させた DLL。Wine ではプローブの `main` に到達し、欠損した `D3DXMatrixTranslation` の呼び出し時に異常終了した。Windows のローダーによる起動拒否の証拠にはならない。
- `mmd_math_test.cpp` と `mmd_math_x87_reference.cpp` から成る試験は `MSVC AND CMAKE_SIZEOF_VOID_P EQUAL 4` の場合だけ生成される。今回の x64 環境では実行していない。

## 採取値を再現する際の注意

`FNV-1a 64` の初期値は `0xcbf29ce484222325`。各バイトを XOR してから `1099511628211` を掛け、下位64ビットだけを残す。

1. **L2 の数値表記**では旧 `tests/trace_format_test.cpp` の `TestRoundTrip` が作る各 `FromBits(state)` を `Hex` で文字列化し、改行 LF を1個付けてハッシュへ渡す。初期値は12345、各回の更新は `state = state * 1664525u + 1013904223u` の符号なし32ビット演算。20万行に非有限値の `<none>` が804行、全体が3,122,140バイト、ハッシュは `d6a17af43b1900ad`。有限値は個別に復号後のビットも確認する。
2. **モデルのシーク**では旧 `tests/model_frame_seek_test.cpp` のままの880件は `76B2F2F248828717`。この値はスタブへの補間要求と通知を含む。Rust と共通の出力を得るため、別コピーで曲線代用関数の `return fraction * (channel == 3 ? 0.875f : 0.75f);` だけを `return fraction;` に変え、`Capture(result);` の位置で下記の値を実行順に採取する。Rust は制御点を全てゼロにした線形補間を使う。
   - 各ボーンの `trans[3]`、`rotQuat[4]`、`ikWorkingPos[3]`、`ikWorkingQuat[4]`、`rigidIdx`、`physicsDisabled`。
   - 有効な各モーフの `value`、各セレクタの `windowStart`、`windowEnd`、`linkedModel`、`linkedBone`、最後に IK チェーン0・1の `enabled`。
   - 浮動小数点は `f32` のビット列、整数は符号なし32ビットへの変換で、全てリトルエンディアンの4バイトとする。構成ごとにハッシュを初期化し、5モード×11フレームを連結する。構成0〜14では各60語、構成15では各58語、合計52,690語。採取時は全語を直接比較して一致を確認し、回帰試験では16個のハッシュで検出する。元試験のハッシュと直接比較できない。
3. **軸メッシュ**では旧 `tests/axis_mesh_test.cpp` の `D3DXLoadMeshFromXInMemory` が返す `expected[i].MatD3D` を `memcmp` の直前で採取する。Diffuse、Ambient、Specular、Emissive の各 RGBA と Power の順で、材質ごとに17個の `f32` ビットを比較する。構造体の末尾にあるファイル名ポインタは含めない。
4. **ドラッグとスキニング**では `tests/drag_precision_test.cpp` の x64 SSE の表と `tests/pmd_skinning_test.cpp` の入力・期待式を使う。ドラッグの上下差 `16777217` は egui が始点と終点を `f32` で扱うため、始点を奇数にして終点が正確に表現できるようにした。旧スキニングの試験は OpenMP のスレッド数1と4で実行した。

### 操作軸と物理編集の追試

`rust/` で `cargo test --locked -p mds-accessory --test x_files`、次に `cargo test --locked -p mds-app --test ui_viewport --test ui_physics --test ui_dialog` を実行する。

1. `chain8.pmd` のボーンを選び、右下の回転と移動の各3ボタンに順にポインターを重ねる。操作軸は選択中のボーンの位置に現れ、押したままボタンから離れても表示が続く。ボタン外で離すと消える。
2. ボーンを回転し、L キーで座標系を切り替える。ローカルではボーンと一緒に軸が回り、グローバルでは位置だけがボーンに従う。固定軸のボーンではどちらの座標系でも表示しない。
3. 「物理演算編集」を開き、タイトルをドラッグして表示領域を空ける。剛体の位置を変えると赤い線が移動する。「ジョイント」で選んだ接続の両端は淡い赤、ほかの剛体は黄緑で表示される。キャンセルして、編集内容とプレビューが残らないことを確かめる。

表示用の三角形は中心の深度が遠い順に描く。旧 D3D9 の画素単位の深度判定とは重なり方に差が出る。軸は編集画面のみに描き、フレーム出力には含めない。

## スクリプトと描画の追加検査

#253 のスクリプト解析と #256 の描画計測を含む。リポジトリ直下から実行する。描画試験には GPU またはソフトウェアアダプターが必要になる。

```sh
cd rust
cargo test --locked -p mds-doc --test script --test model_dialogs
cargo test --locked -p mds-app --test script_cli --test ui_dialog --test render_probes -- --test-threads=1
```

#257 の UCRT のホスト計算、Windows DLL の計測、カメラ再読込の比較は `tools/oracle/math.md` と `tests/fixtures/rust/camera-reload/README.md` を参照する。

## エージェントの編集の無作為な並び

人の操作、2 つのエージェントの編集と取り消しを 4〜12 手混ぜ、最後にエージェントの編集をすべて取り消して、エージェントが来なかった場面と比べる。並びは番号ごとに固定で、通常の `cargo test` は最初の 200 通りを行う。`mds-doc` の `retarget`、`take_back`、`history`、`value`、`scope` か、`mds-app` の `transact`、`revision` を変えたときは、`rust/` で全数を行う。リリースビルドで合わせて約 14 分かかる。

```sh
MDS_RANDOM_ORDERS=8000 cargo test --release --locked -p mds-app --test transact random_orders -- --nocapture
```

2026 年 12 月の結果は、一致 4,132、違い 24、取り消しを断った例 1,793、比べられない例 2,051、キーの消失と異常終了 0。一致がこれを下回るか、違いか断った例がこれを超えるか、キーの消失か異常終了があれば失敗する。違った並びは手順ごとに表示する。違いの 18 件は、エージェントの姿勢が画面にある間に人がフレームを移したときに、GUI がその姿勢を Undo に積むことによる余分な 1 回である。

エージェントが人のモデルを消し、別のモデルに入れ替えることもある 8,000 通りも、同じ命令で行う。結果は、一致 2,491、違い 21、断った例 2,569、比べられない例 2,919、キーの消失と異常終了 0。一致がこれを下回るか、違いか断った例がこれを超えるか、キーの消失か異常終了があれば失敗する。モデルがない間に人がフレームかモードを変えたか、入れ替わったモデルを操作した並びは、比べられない例に数える。違いの 5 件は、エージェントの姿勢が載ったモデルを別のエージェントが消し、姿勢、モデルの順に取り消したときに、その姿勢が戻る例である。

取り消した後の Ctrl+Z と Ctrl+X は、`rings` の 2 つの無作為な試験が調べる。1 つは人の Undo の列が満杯になる並びで、列の端まで戻し、やり直して、手順ごとに画面の値とキーを複製と比べる。もう 1 つはエージェントもキーを登録し、途中でも取り消して、キーのつながりを手順ごとに調べる。通常は 200 通りずつ行う。`mds-doc` の `history` か `take_back` を変えたときは、次も行う。リリースビルドで約 4 分かかる。違いが 1 つでもあれば失敗する。

```sh
MDS_RANDOM_ORDERS=3000 cargo test --release --locked -p mds-app --test transact rings::random -- --nocapture
```

2026 年 12 月の結果は、前者が 3,000 通りのうち比べられた 1,363 通りで違い 0（残りは取り消しを断った例）、後者が取り消し 1,749 回でつながりの壊れ 0。前者は、エージェントが動かしたボーンに残る未登録の印を比べない。2 つの接続が編集した並びでは、最も古い手順が 2 つまで少なくてもよい。

## 残っている検証と製品上の課題

- **文字変換**では CP932 で表せない入力に対し Windows の候補1250、1254、1255、1256の優先順位と切り詰めを確認する必要がある。Wine の1文字の差を新しい期待値として採用しない。
- **入力とダイアログ**では最小化中や背景にある画面へのキー配信、固有の入力欄での抑止、フォーカス移動、複数のダイアログの同時操作を実ウィンドウで確認する必要がある。ドラッグ位置と角度について、旧版にはカメラ選択と座標系の値が一致しない内部状態から直接ハンドラを呼ぶ試験もある。Rust 側では画面から到達できる組合せを検証した。
- **描画と復旧**では軸の表示、描画デバイスの再初期化、GPU の実メモリ枯渇やデバイス喪失時の復旧、OS のダイアログ表示を実機で確認する必要がある。D3D9 の API 呼出回数や不完全 DLL に関する旧試験の成功だけでは判断できない。
- **再生と音声**ではシーク時の非線形補間と補間要求の順序、オーディオ出力が稼働している状態での停止通知を追加で確認する余地がある。旧ポインタや固定長配列と同じ配置は Rust 側の検証条件に含めていない。
- **x86** の FPU 制御語と同一 CPU 上の x87 参照演算への一致は未検証。今回の x64 SSE の一致からは結論を出さない。
