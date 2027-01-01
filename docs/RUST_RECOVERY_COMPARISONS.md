# 移植後の固定比較と回帰

採用基準と診断を別々に記録する。PMM、EMM、FX、素材、参照PNGとマスクは元の採取物のハッシュを照合し、出力先は各起動で分ける。主画面と画面外、静止と連番、Windows正本と旧Win64の保存対照は混用しない。

## 2027年1月2日（日本時間）の休止時点

開発と検証は休止中。実装側が検証した版は [`41c76297`](https://github.com/geekjapan/MikuDanceStudio-J/tree/41c76297f2903400ecc6cc43de303e43d5ff57a1) で、独立検証は途中、`main` への統合とリリースは未実施。この文書を更新したブランチ先端は文書更新版として扱い、検証版は上記のコミットに固定する。個別の Issue は未解決のまま維持する。新規の Windows 実機検証は今回の対象外。

実装側の Linux 通常試験は2,678件成功、失敗0、既定の除外6件。標準描画4件は使用環境の参照ハッシュがなく、画素一致を確認済みの条件には数えない。Linux amd64 配布物は別領域への復元と10枚の再実行一致を確認済み。配布物の SHA-256 は `a1eec32e487923ed3f5b3cf0ad37f46d6cc7d07fa7c53860d7cc402b9778ca7e`。

| 対象 | 実装側で確認した結果と残差 |
|---|---|
| #352・#353 | 半透明輪郭と Ray は通常判定を通過。Ray は0・30コマとも誤差4以内が212,936 / 212,978画素、平坦部の超過0。輪郭処理は経験的な近似で、別環境での同等性は未確認。 |
| #354〜#357 | 影の数値21,992成分で許容外0。影280枚には旧版とのRGB差177,316画素、A差0。診断の効果列挙順を回帰試験で確認し、広域比較には順序差5件が残る。深度復帰25枚はRGBA一致。 |
| #358・#359・#361・#362 | 描画先233条件は189画像一致、26拒否一致、18画像に差。固定機能にはRGB差115,875画素、関数テクスチャ境界には計10画素差が残る。JPEGは既存の許容6階調以内。 |
| #360 | MME の静止PNGを headless とGUI起動中の各108条件、GUIメニューの固定9枚で確認。旧Windows参照との比較では内部差0、輪郭差は各536画素。GUI連番の先頭とagentのtrack録画にはRGB差31,994画素、A差0。 |
| #363〜#365 | 外部親と保存を確認。固定L2の3本各600コマはバイト一致。初回表示と効果切替の回帰および固定スクリプト54本・341ファイルを照合。 |
| #366〜#369 | 破損出力の拒否、ボーンなしPMXの保持、隣接画像探索を確認。効果未読込時は2条件を各7回実行し、すべて終了値1。旧Wineの終了値の揺れは別に扱う。 |
| #379 | Blender 4.5.9 と 5.2.0 で片面・両面、影、透過と変形PMXの保存・再読込を確認。実PMX比較の計24コマは画素差0。 |

renderer-replay は CPU・GPU の採取、verify と test を実行し、34描画・272サンプルと床の変更2条件を照合した。旧版との床座標差はXZに残る。

### 再開時の確認

1. [Issue #394](https://github.com/geekjapan/MikuDanceStudio-J/issues/394) を起点に、上記コミットと固定入力・参照物のハッシュを確認する。独立検証の記録を同じ版に照合し、19件の残りを実測する。下記の比較手順は維持し、過去の版の合格を引き継がない。
2. #360 は `effect.list` で MME の実有効・無効を確認する。headless とGUI起動中の `image.save` で `effects` の省略・`true`・`false`、フレーム指定の有無を分け、RGBとPNGのアルファを比較する。実GUIの静止保存と録画・連番も個別に照合する。
3. 残差がある条件は個別 Issue の完了条件で再判定し、その結果に基づいて統合可否を判断する。

|件|固定比較の判定と回帰|
|---|---|
|#352|640×360 の `golden2/skin.pmm` の0・30コマ。既存マスク205,206画素でRGB最大成分差4超は各20以下、最大48以下。 `mds-render/tests/golden2.rs` の `skin_` と通常15条件。サンプル深度、輪郭前の本体色、最終解決は別に採取する。|
|#353|固定Rayの0・30コマ、マスク212,978点。RGB差4以内99.5%以上かつ平坦部の超過0。 `app_mme` の `frame_dumps_meet_the_mmegold_rule` で7シーンとRayの数値を読む。プラン515件とGPU実行は画像判定から独立。|
|#354|固定距離8875と通常距離の16成分LV0・LP0を比較。許容は `abs(差) <= 1e-5 × max(1, abs(旧版値))`。 `--mds-mme-dump`、`--mds-edge-probe` と [MME回帰](RUST_MME_TEST_PARITY.md)。|
|#355|280枚の旧Win64参照は `mmert-shadows/old.zip`。先描き数0・1・255、加算有無、白・赤・半透明を色床72枚で比較。RGB差画素、A差、3×3が同色の内部差、診断変数を別に集計する。普通の影画像と、共通ステンシル・透明アクセサリーの `app_mme/shadows.rs`・`mds-mmert/tests/host.rs` を対照とする。|
|#356|所有者行と描画を維持した上で、診断の効果だけをShift_JISバイトで安定整列。区切りを正規化しASCII大小文字を同一視する。 `app_mme/probe.rs` の診断回帰とASCII・CP932の並べ替え対照。|
|#357| `mme-snapshot` の固定25画像と、Draw=Bufferの中間面、解決と復帰の回帰。色と深度を別に確認する。|
|#358|生成テクスチャ233条件の終了と拒否理由、画素RGBA、診断差を区別。先頭ミップ固定と縮小の対照で原因段を分離。テクスチャの補間、丸め、頂点とピクセル側の座標生成を画素と成分ごとに確認する。|
|#359| `16-object-ss` を含む固定機能の180起動。159画像と21拒否の分類、輪郭と内部色を分ける。 `shared-toon` 試料は組み込み `toon01.png` の内部色と境界の残差を別に測る。|
|#360|静止PNGでは画面の不透明化と、MME描画先のRGBA保存を別に比較。 `app_mme/probe.rs` の `diagnostic_png_preserves_the_effect_alpha` は0、128、191、255を区別する。GUIの連番PNGと `video.record` のtrack/liveはフレームを同じ番号のRGBAで比べ、AVIはデコードRGBで比べる。GIF対照の連番0コマに差があっても、全コマのAと静止PNGのAは独立に報告する。 `app_media/record.rs` と `agent_render/video.rs`。|
|#361|旧Win64 D3D9とVulkan llvmpipeのPOINT半精度・ボリュームの縦境界、隣接行の色、コンパイル拒否を比較。境界選択を他GPUやドライバへ一般化しない。|
|#362|D3DX9由来の32×24背景JPEGのRGBA。最大RGB差6、全A255。 `jpeg_decode_stays_within_six_levels_of_d3dx9` と [固定画像](RUST_TEST_PARITY.md)。|
|#363|外部親、地面、物理有無、保存と再読込。位置は絶対差1e-5、剛体は成分ごとの `1e-5 × max(1, abs(旧版値))`。PMM保存は別に全バイトを比べる。 `script_cli/commands.rs` の `outside_parent_bakes_the_physics_pose_before_saving`。|
|#364|Windows採用正本は `tests/fixtures/rust/l2/README.md` の3本×600コマ。表示切替と効果有無を変えた18コマは `swing600-golden-600.trace` の先頭と照合する。旧Win64の別採取は行と成分ごとの許容、最初の差を別記。|
|#365| `windows_script_outputs` のWindows固定保存54本、341ファイルを採用。旧Wineの19行と再測定の区分は下記。|
|#366|即時拒否するジョイントは「a joint has no rigid body」、終了1。元入力、同名の既存出力、後続保存先のセンチネルを確認し、後続手順を実行しない。通知だけで続行する書出し拒否は別の事例。 `script_cli/commands.rs` の `physics_dialog_warnings_stop_unsolicited_edits_and_dangling_links`、`refused_pmd_keeps_inputs_and_leaves_no_scratch_model`。|
|#367|ボーンなしPMXと既存PMMの頂点参照を往復保存で保持する。旧Win64でモデルが消える保存と、不正なボーン親の拒否を区別。 `mds-app/tests/model_load.rs`。|
|#368|元のパス表記のままモデル隣接ディレクトリを基準に素材を解決する。 `picture.bmp` と `./picture.bmp` を対照とし、`bpicture.bmp` を誤探索しないこと、診断 `use_texture`、手法番号、指定画素を別に確認。 `mds-app/tests/asset_paths.rs` と `app_mme/requested.rs`。|
|#369|旧Wineの保存対照は終了値の分布と、PNG・診断の内容を分ける。Rustで各条件を新規出力に反復し、終了1と最初のコマの2ファイルだけの出力を確認。 [MME回帰](RUST_MME_TEST_PARITY.md)。|
|#379|Blender 4.5.9と5.2.0で保存し、自動実行無効で再読込。片面と両面、裏面の影、移動と反転、単一と複数、画像アルファ、Sun・点・面・スポット、単一PMXを比較する。透明上限は8。 `tests/check_interop_msaa.py` と `tests/check_interop_backface_layers.py`。|

## #364の初回記録と比較元

`--mds-trace` は `dump/trace.rs` の `PhysicsScene::new` で停止状態の初回描画を処理してから、再生のフレームステップを準備する。物理の回帰 `the_initial_paint_settles_once_before_model_keys_take_effect` が `world_pass(2, 0.0, true)` を検査する。停止中の `Step(0)` の後に、再配置と1/60秒のサブステップを3回行い、剛体を読み戻す。先頭の表示キーを適用し、通常のフレームステップ前に0コマを記録する。

表示切替と効果有無を変えた4本は、各18コマ・14,400成分でWindows L2とバイト一致。旧Win64の別Wine採取との比較では各57成分が許容外。両参照に同じ相対許容式を適用し、許容区間が重ならない成分は各11件。旧Wineに対する初差は骨が0コマ `bonew 0 7[13]`、剛体が16コマ `rigid 0 6[5]`。両参照の許容区間が最初に離れるのは7コマ `bonew 0 5[14]`。旧Wine保存値の初差は記録時点までを示す。各再配置や読み戻し直前の旧内部値は採取していない。採用ゲートはWindows L2。 [L2の固定参照](../tests/fixtures/rust/l2/README.md)

## #365のWine再測定と採用基準

同じ旧Win64実行物、公式D3DX、同じ設定、同一スクリプトと素材を隔離した新規のWine環境で実行する。各回の終了値、通知と診断、生成集合、バイト差を採取する。EMMの絶対親パスのみ既存の正規化を行う。保存資料では以下の19行はWine・Rustとも終了0。表にある差はWine対Windows保存物の差で、各行とも採用するのはWindowsの `expected`。トレースの有限成分の比較を追加する場合もWindows保存ファイルのバイト判定と別に報告する。 [スクリプトの再現と保護](RUST_SCRIPT_PARITY.md)

|試料|WineでWindowsとの差があった出力|採用するWindows項目|
|---|---|---|
| `b-fixture-01-budget` | `budget.trace`, `manifest.tsv` | `physscen/expected/budget/` の保存出力とマニフェスト |
| `b-fixture-02-loop` | `loop.trace`, `manifest.tsv` | `physscen/expected/loop/` の保存出力とマニフェスト |
| `b-fixture-03-mode` | `manifest.tsv`, `mode.trace` | `physscen/expected/mode/` の保存出力とマニフェスト |
| `b-fixture-04-mode3` | `manifest.tsv`, `mode3.trace` | `physscen/expected/mode3/` の保存出力とマニフェスト |
| `b-fixture-05-negstep` | `manifest.tsv`, `negstep.trace` | `physscen/expected/negstep/` の保存出力とマニフェスト |
| `b-fixture-06-play` | `manifest.tsv`, `play.trace` | `physscen/expected/play/` の保存出力とマニフェスト |
| `b-fixture-07-playsettle` | `manifest.tsv`, `playsettle.trace` | `physscen/expected/playsettle/` の保存出力とマニフェスト |
| `b-fixture-08-reset` | `manifest.tsv`, `reset.trace` | `physscen/expected/reset/` の保存出力とマニフェスト |
| `b-fixture-09-seek` | `manifest.tsv`, `seek.trace` | `physscen/expected/seek/` の保存出力とマニフェスト |
| `b-fixture-10-seeksettle` | `manifest.tsv`, `seeksettle.trace` | `physscen/expected/seeksettle/` の保存出力とマニフェスト |
| `b-fixture-11-step` | `manifest.tsv`, `step.trace` | `physscen/expected/step/` の保存出力とマニフェスト |
| `b-fixture-12-stop` | `manifest.tsv`, `stop.trace` | `physscen/expected/stop/` の保存出力とマニフェスト |
| `b-fixture-13-toggle` | `manifest.tsv`, `toggle.trace` | `physscen/expected/toggle/` の保存出力とマニフェスト |
| `b-fixture-19-motion` | `chain8.vmd`, `manifest.tsv`, `motion.pmm`, `vpd-loaded.pmm` | `script/expected/motion/` の保存出力とマニフェスト |
| `b-fixture-24-multiply-bone` | `manifest.tsv`, `multiplied.pmm`, `multiplied.vmd` | `script2/expected/multiply-bone/` の保存出力とマニフェスト |
| `b-fixture-48-background` | `hidden.pmm`, `loaded.pmm`, `manifest.tsv`, `shown.pmm` | `script4/expected/background/` の保存出力とマニフェスト |
| `b-fixture-49-jointdrag` | `body.pmd`, `joints.pmd`, `manifest.tsv` | `script4/expected/jointdrag/` の保存出力とマニフェスト |
| `b-fixture-51-outsideparent` | `attached.pmm`, `closed.pmm`, `ground.pmm`, `manifest.tsv` | `script4/expected/outsideparent/` の保存出力とマニフェスト |
| `b-fixture-52-physicsdrag` | `cancelled.pmd`, `dragged.pmd`, `manifest.tsv` | `script4/expected/physicsdrag/` の保存出力とマニフェスト |

## SM3のバッファ描画と半精度面

旧プロファイルのバッファ描画では、頂点シェーダーで四隅の実出力を評価する。クリップ位置がビューポート全体を覆い、UVが軸に沿った矩形になる場合に、ピクセル位置からUVを再構成する。幅と高さは描画先の値を使い、成立しない場合は頂点シェーダーの出力を補間する。積和の途中の丸めを分け、旧命令のスカラー正弦は位相、区間、出力を固定小数点で処理する。汎用係数の由来とMITライセンスはシェーダー隣接の文書に記録する。

線形クランプで単一ミップのFP16描画先をサンプリングする場合は、4つの重みを整数量子化し、補間結果を最近接偶数で半精度に丸める。ブレンドなしの単一FP16描画先への書込みはゼロ方向に丸める。POINTや異なるアドレス指定は通常のサンプラーを使う。別の面へ渡すFP16のシーン描画でグリッドを単独で解決するときは、旧版の8標準位置による被覆を使う。

## Draw=Bufferの補間とFP16の対照

SM3の複数回サンプリングや正弦を含むバッファ描画では、画面を覆う矩形と各軸に分離できる補間が確認できた場合に互換の丸めを使う。単一テクセル読み出しと単純な補間しきい値の対照では、既存のグラフィックスパイプラインの補間を維持する。線形クランプの単一ミップFP16読み出しと、ブレンドなしFP16出力の丸めは別に扱う。

外部描画先に単独で入るグリッドの被覆は、実際のFP16面と効果のリソース割り当て基準を比較する。そこから縮小した面は元の被覆で描き、後続パスが拡大する。効果が読み取る表示ビューポートの大きさと、描画先を確保するための大きさを区別する。

未変更のRayの0・30コマは固定マスクと通常の画像判定で比較する。関数名だけを置き換えた対照は追加の確認。影の `qxbpostall`・`qxbpostedit`・`qxbpostplain`、退避・復帰の `08-depth-open`、POINTの半精度とボリュームのテクセル境界を旧画像と同条件で比較する。補間しきい値の回帰は `mds-mmert/tests/targets.rs`。各経路の切替試験は元の固定判定から分離する。

## 半透明輪郭の8サンプル互換近似

ソフトウェア8サンプル出力の半透明輪郭では、本体の各サンプルを通常どおり合成した後、輪郭前に書込み履歴を評価する。2×4画素の完全被覆ブロックだけを対象に、共通の末尾区間に重複書込みがないことを確認し、合成後の色を平均する。輪郭は各サンプル固有の深度と比較して合成する。区画256×128、7群、行順、履歴幅64は経験的校正値であり、旧GPUの内部仕様は未確認。材質や色を決め打ちせず、対象外の描画経路やクリップ境界を横切る場合は既存の描画を使う。

未変更の `skin.pmm` の0・30コマを通常の `golden2` に含める。固定参照、マスク、差4超の上限20点、最大差48は従来どおり。別寸法・平行移動・30コマの変形ポーズも検査する。
