# `--mds-script` の操作と照合手順

Wineで差があった19本の採用基準と再測定条件をまとめた。 [移植後の固定比較と回帰](RUST_RECOVERY_COMPARISONS.md#365のwine再測定と採用基準)

旧 [script_parse.hpp](https://github.com/geekjapan/MikuDanceStudio-J/blob/71cb2391e22196c7fa140c9230370c2a2ccca512/src/tools/script_parse.hpp) の全 116 コマンドを、[Rust の構文定義](../rust/crates/mds-doc/src/script/parse.rs) と突き合わせた。固定語、引数の個数と型が一致する。下の表は旧 [script_mode.cpp](https://github.com/geekjapan/MikuDanceStudio-J/blob/71cb2391e22196c7fa140c9230370c2a2ccca512/src/tools/script_mode.cpp) の `Runner::Run` と、製品の `mds-app --mds-script <script> <out-dir>` の対応を示す。

## 読み方

- 入力は UTF-8。先頭の BOM を取り除き、空白、タブ、改行で区切る。二重引用符で 1 語にまとめられる。最初の語が `#` で始まる行はコメント。固定語が重なる場合は最長一致。例えば `paste different` は `paste` と引数 1 個には分解しない。
- `t` は空でない文字列、`n` は符号と小数点を許す十進数、`i` は符号を許す整数。`f` は 1〜6 桁の数字で 0〜99999、`l` は 0〜3 の 1 桁。`o` は `on` または `off`。
- `b` は `right` または `middle`、`m` は `none`、`shift`、`ctrl` のいずれか。`r` は `rotate` または `move`、`a` は `x`、`y`、`z` のいずれか。記号は左から引数順に 1 個ずつ対応し、`-` は引数なし。
- 旧版は `ScriptOp` と操作先を記載した。`M` はメニュー、`C` はメイン画面のコントロール、`D` はダイアログ内の項目。番号は [menu_commands.h](https://github.com/geekjapan/MikuDanceStudio-J/blob/71cb2391e22196c7fa140c9230370c2a2ccca512/include/mikudancestudio/menu_commands.h)、[panel_controls.hpp](https://github.com/geekjapan/MikuDanceStudio-J/blob/71cb2391e22196c7fa140c9230370c2a2ccca512/include/mikudancestudio/panel_controls.hpp)、[dialogs.rc](https://github.com/geekjapan/MikuDanceStudio-J/blob/71cb2391e22196c7fa140c9230370c2a2ccca512/res/templates/dialog/dialogs.rc) に対応する。
- Rust 欄の「本体」は [mds-app の execute](../rust/crates/mds-app/src/script.rs) が処理する。「文書」は同じ関数から [mds-doc の Runner::step](../rust/crates/mds-doc/src/script.rs) に渡す。実際のファイル処理、物理再生、メッセージ記録は製品のホストを通す。
- 入力例は [tests/fixtures/rust](../tests/fixtures/rust) からの相対パスと行番号。6 組の 54 本に合計 812 行の操作があり、全 116 語を含む。主な操作の失敗例は [製品 CLI の回帰試験](../rust/crates/mds-app/tests/script_cli/commands.rs) にも収めた。

## 共通条件

起動時に指定するスクリプトと出力ディレクトリは、どちらも空文字列を受け付けない。旧版の `PrepareScriptRequest` と同じく、絶対パスに変換し、`..` を取り除いてからファイルとディレクトリの存在を確認する。例えば `missing/../run.txt` は中間の `missing` が存在しなくても `run.txt` として扱う。変換後の長さは UTF-16 で終端を除き 1039 コード単位まで。

構文、保存名、同名への重複保存を全行検査してから実行する。保存名はディレクトリを含まない 1 ファイル名。`manifest.tsv` と `messages.tsv` は予約名で、Rust は大文字小文字が違う綴りやトレースと自動生成 EMM の衝突も保護する。通常の相対入力は実行ファイルの隣、`out/` で始まる入力は出力先から探す。入力ファイルの有無をメニューやボタンの判定より先に確認する。見つからなかった場合は検索元の絶対パスに入力の綴りを付けて表示し、`.\` や `../` も残す。

[controls.rs](../rust/crates/mds-doc/src/script/controls.rs) が再生中のメニューとボタン、カメラとモデルの切替、選択状態を確認する。カメラ画面でも直近のモデル番号は残る。選択モデルを要求する操作と 500 のようなボタンの動作を分けている。複数の欄を操作する場合は旧版が最初に拒否する欄を報告する。操作後の描画は既定で 2 回。モーダル画面を閉じるまで通常の描画を行わない。

[dialogs.rs](../rust/crates/mds-doc/src/script/dialogs.rs) と [physics_dialog.rs](../rust/crates/mds-doc/src/script/physics_dialog.rs) で、実在する欄、有効状態、一覧の番号、通知の種類を確認する。英名編集と物理編集が同時に開いている状態で対象を特定できない `dialog` 行は拒否する。順序と外部親の画面では、直後に続く `dialog` 行だけを画面内で実行し、最後までに閉じる必要がある。

| 番号 | 固定語 | 引数 | 旧版 | Rust | 操作と確認条件 | 入力例 |
|---:|---|---|---|---|---|---|
| 1 | `new` | `-` | `New` M204 | 文書 | 未保存時の確認を了承しシーンと開いている編集画面を初期化 | [script/camera.txt 第53行](../tests/fixtures/rust/script/camera.txt#L53) |
| 2 | `load pmm` | `t` | `LoadPmm` M205 | 文書 | PMM の入力と不足素材への回答。モデル編集画面は開いたまま | [script/camera.txt 第3行](../tests/fixtures/rust/script/camera.txt#L3) |
| 3 | `load model` | `t` | `LoadModel` C435 | 文書 | モデル読込ボタンと入力。スロット追加、既存選択とメニューを更新 | [script/accessory.txt 第3行](../tests/fixtures/rust/script/accessory.txt#L3) |
| 4 | `load vmd` | `t` | `LoadVmd` M209 | 文書 | VMD 入力。モデル名不一致やカメラデータの確認に応答 | [script/camera.txt 第56行](../tests/fixtures/rust/script/camera.txt#L56) |
| 5 | `load vpd` | `t` | `LoadVpd` M202 | 文書 | モデル時のみ。先頭の書式が異なる VPD は無視 | [script/motion.txt 第7行](../tests/fixtures/rust/script/motion.txt#L7) |
| 6 | `load accessory` | `t` | `LoadAccessory` C472 | 文書 | アクセサリ読込ボタンと入力を確認。パスにバックスラッシュが必要 | [script/accessory.txt 第4行](../tests/fixtures/rust/script/accessory.txt#L4) |
| 7 | `load wav` | `t` | `LoadWav` M206 | 文書 | WAV 入力。PCM 形式の識別に失敗したら通知 | [script/accessory.txt 第5行](../tests/fixtures/rust/script/accessory.txt#L5) |
| 8 | `save pmm` | `t` | `SavePmm` M208 | 文書 | PMM 保存後に同名の EMM を確認、変更済み状態を解除 | [script/accessory.txt 第18行](../tests/fixtures/rust/script/accessory.txt#L18) |
| 9 | `save vmd` | `t` | `SaveVmd` M210 | 文書 | 選択中のキーを VMD 化。空の選択と確認通知を検査 | [script/bones.txt 第17行](../tests/fixtures/rust/script/bones.txt#L17) |
| 10 | `save vpd` | `t` | `SaveVpd` M203 | 文書 | モデル時のみ。保存対象のボーンを確認 | [script/bones.txt 第60行](../tests/fixtures/rust/script/bones.txt#L60) |
| 11 | `save pmd` | `t` | `SavePmd` M263 | 文書 | PMD のみ。実行ファイルと同じ場所の入力名を保護 | [script/bones.txt 第63行](../tests/fixtures/rust/script/bones.txt#L63) |
| 12 | `select camera` | `-` | `SelectCamera` C436 | 文書 | モデル一覧の先頭。英名編集中は無効 | [script/accessory.txt 第6行](../tests/fixtures/rust/script/accessory.txt#L6) |
| 13 | `select model` | `t` | `SelectModel` C436 | 文書 | 表示名から行番号を取得し同じコンボ番号のモデルを選択。英語表示の camera/light/accessory は先頭行。英名編集中は無効 | [script/motion.txt 第16行](../tests/fixtures/rust/script/motion.txt#L16) |
| 14 | `select bone` | `t` | `SelectBone` ボーン名 | 文書 | モデル必須。ボーンの和名または英名を照合 | [script/bones.txt 第5行](../tests/fixtures/rust/script/bones.txt#L5) |
| 15 | `select morph` | `lt` | `SelectMorph` C504/509/514/519 | 文書 | モデル必須。レーン別に表情候補の名前を照合 | [script/morphs.txt 第6行](../tests/fixtures/rust/script/morphs.txt#L6) |
| 16 | `select accessory` | `t` | `SelectAccessory` C471 | 文書 | アクセサリ一覧で名前一致 | [script/accessory.txt 第7行](../tests/fixtures/rust/script/accessory.txt#L7) |
| 17 | `frame` | `f` | `Frame` C417 | 文書 | フレーム欄への直接指定。前後移動の履歴処理とは独立 | [script/accessory.txt 第8行](../tests/fixtures/rust/script/accessory.txt#L8) |
| 18 | `bone position` | `nnn` | `BonePosition` C544-546 | 文書 | モデル必須。位置を X、Y、Z の順に反映 | [script/bones.txt 第6行](../tests/fixtures/rust/script/bones.txt#L6) |
| 19 | `bone rotation` | `nnn` | `BoneRotation` C547-549 | 文書 | モデル必須。回転を X、Y、Z の順に反映 | [script/bones.txt 第7行](../tests/fixtures/rust/script/bones.txt#L7) |
| 20 | `morph` | `ln` | `MorphWeight` C506/511/516/521 | 文書 | モデル必須。レーンの選択表情があるときだけ反映 | [script/morphs.txt 第9行](../tests/fixtures/rust/script/morphs.txt#L9) |
| 21 | `camera position` | `nnn` | `CameraPosition` C544-546 | 文書 | 共通の位置欄。モデル時はボーン、カメラ時は親と Z 軸の符号を確認 | [script/camera.txt 第6行](../tests/fixtures/rust/script/camera.txt#L6) |
| 22 | `camera rotation` | `nnn` | `CameraRotation` C547-549 | 文書 | 共通の回転欄。モデル時はボーン、カメラ時の X 回転は符号反転 | [script/camera.txt 第7行](../tests/fixtures/rust/script/camera.txt#L7) |
| 23 | `camera distance` | `n` | `CameraDistance` C550 | 文書 | カメラ時だけ距離を反映 | [script/camera.txt 第8行](../tests/fixtures/rust/script/camera.txt#L8) |
| 24 | `camera fov` | `n` | `CameraFov` C448 | 文書 | 整数として視野角欄を反映 | [script/camera.txt 第9行](../tests/fixtures/rust/script/camera.txt#L9) |
| 25 | `light color` | `nnn` | `LightColor` C461-463 | 文書 | 各成分を 256 で割って反映 | [script/camera.txt 第12行](../tests/fixtures/rust/script/camera.txt#L12) |
| 26 | `light direction` | `nnn` | `LightDirection` C464-466 | 文書 | 各成分を X、Y、Z の順に反映 | [script/camera.txt 第13行](../tests/fixtures/rust/script/camera.txt#L13) |
| 27 | `shadow mode` | `f` | `ShadowMode` C562-564 | 文書 | 0、1、2 のいずれか 1 桁を要求 | [script/camera.txt 第16行](../tests/fixtures/rust/script/camera.txt#L16) |
| 28 | `shadow range` | `n` | `ShadowRange` C561 | 文書 | 表示距離を内部値に変換。フレーム指定と PMM 読込で入力を更新 | [script/camera.txt 第17行](../tests/fixtures/rust/script/camera.txt#L17) |
| 29 | `gravity open` | `-` | `GravityOpen` M266 | 文書 | 重力設定画面を開く | [script/camera.txt 第20行](../tests/fixtures/rust/script/camera.txt#L20) |
| 30 | `gravity magnitude` | `n` | `GravityMagnitude` D709 | 文書 | 重力設定画面の加速度欄 | [script/camera.txt 第21行](../tests/fixtures/rust/script/camera.txt#L21) |
| 31 | `gravity direction` | `nnn` | `GravityDirection` D710-712 | 文書 | 重力設定画面の方向欄 | [script/camera.txt 第22行](../tests/fixtures/rust/script/camera.txt#L22) |
| 32 | `gravity close` | `-` | `GravityClose` D2 | 文書 | 重力設定画面をキャンセルで閉じる | [script/camera.txt 第24行](../tests/fixtures/rust/script/camera.txt#L24) |
| 33 | `accessory position` | `nnn` | `AccessoryPosition` C478-480 | 文書 | アクセサリ位置欄を X、Y、Z の順に反映 | [script/accessory.txt 第9行](../tests/fixtures/rust/script/accessory.txt#L9) |
| 34 | `accessory rotation` | `nnn` | `AccessoryRotation` C481-483 | 文書 | アクセサリ回転欄を X、Y、Z の順に反映 | [script/accessory.txt 第10行](../tests/fixtures/rust/script/accessory.txt#L10) |
| 35 | `accessory scale` | `n` | `AccessoryScale` C484 | 文書 | 倍率欄を反映 | [script/accessory.txt 第11行](../tests/fixtures/rust/script/accessory.txt#L11) |
| 36 | `accessory opacity` | `n` | `AccessoryOpacity` C485 | 文書 | 透明度欄を反映 | [script/accessory.txt 第12行](../tests/fixtures/rust/script/accessory.txt#L12) |
| 37 | `accessory parent` | `tt` | `AccessoryParent` C474/475 | 文書 | ground は先頭。ボーンに - を指定したときだけ 475 の選択を省略 | [script/accessory.txt 第15行](../tests/fixtures/rust/script/accessory.txt#L15) |
| 38 | `register bone` | `-` | `RegisterBone` C500 | 文書 | 直近のモデルスロットがあればカメラ時も登録対象 | [script/bones.txt 第8行](../tests/fixtures/rust/script/bones.txt#L8) |
| 39 | `register morph` | `l` | `RegisterMorph` C525/524/527/526 | 文書 | モデル必須。レーン順の登録先は 525、524、527、526 | [script/morphs.txt 第10行](../tests/fixtures/rust/script/morphs.txt#L10) |
| 40 | `register display` | `-` | `RegisterDisplay` C438 | 文書 | モデル必須。表示・IK・外部親を登録 | [script/bones.txt 第14行](../tests/fixtures/rust/script/bones.txt#L14) |
| 41 | `register camera` | `-` | `RegisterCamera` C452 | 文書 | カメラキーを登録 | [script/camera.txt 第10行](../tests/fixtures/rust/script/camera.txt#L10) |
| 42 | `register light` | `-` | `RegisterLight` C468 | 文書 | 照明キーを登録 | [script/camera.txt 第14行](../tests/fixtures/rust/script/camera.txt#L14) |
| 43 | `register shadow` | `-` | `RegisterShadow` C565 | 文書 | 影のモードと範囲を登録。範囲は入力欄の先頭 7 バイトを読み直す | [script/camera.txt 第18行](../tests/fixtures/rust/script/camera.txt#L18) |
| 44 | `register gravity` | `-` | `RegisterGravity` D1 | 文書 | 重力設定画面の OK で登録 | [script/camera.txt 第23行](../tests/fixtures/rust/script/camera.txt#L23) |
| 45 | `register accessory` | `-` | `RegisterAccessory` C487 | 文書 | 選択中のアクセサリがあれば登録 | [script/accessory.txt 第13行](../tests/fixtures/rust/script/accessory.txt#L13) |
| 46 | `copy` | `-` | `Copy` C420 | 文書 | 選択キーを複写し、貼り付け先の可否を更新 | [script/accessory.txt 第21行](../tests/fixtures/rust/script/accessory.txt#L21) |
| 47 | `paste reverse` | `-` | `PasteReverse` C422 | 文書 | 反転貼り付け用ボタンとキーの種別を確認 | [script/bones.txt 第25行](../tests/fixtures/rust/script/bones.txt#L25) |
| 48 | `paste different` | `-` | `PasteDifferent` M250 | 文書 | コピー、対象切替、再生停止で変わるメニュー 250 を確認 | [script/bones.txt 第31行](../tests/fixtures/rust/script/bones.txt#L31) |
| 49 | `paste` | `-` | `Paste` C421 | 文書 | 通常の貼り付けボタンとキーの種別を確認 | [script/accessory.txt 第23行](../tests/fixtures/rust/script/accessory.txt#L23) |
| 50 | `delete` | `-` | `Delete` C423 | 文書 | 削除ボタンで対象キーを削除 | [script/accessory.txt 第28行](../tests/fixtures/rust/script/accessory.txt#L28) |
| 51 | `line insert bone` | `-` | `InsertBoneLine` M255 | 文書 | モデルのボーン側またはカメラ側に 1 フレーム挿入 | [script/bones.txt 第36行](../tests/fixtures/rust/script/bones.txt#L36) |
| 52 | `line delete bone` | `-` | `DeleteBoneLine` M256 | 文書 | モデルのボーン側またはカメラ側で 1 フレーム削除 | [script/bones.txt 第39行](../tests/fixtures/rust/script/bones.txt#L39) |
| 53 | `line insert morph` | `-` | `InsertMorphLine` M257 | 文書 | モデルの表情側またはカメラ側に 1 フレーム挿入 | [script/camera.txt 第41行](../tests/fixtures/rust/script/camera.txt#L41) |
| 54 | `line delete morph` | `-` | `DeleteMorphLine` M258 | 文書 | モデルの表情側またはカメラ側で 1 フレーム削除 | [script/camera.txt 第45行](../tests/fixtures/rust/script/camera.txt#L45) |
| 55 | `select all bone` | `-` | `SelectAllBone` M217 | 文書 | モデル時に全ボーンキーを選択 | [script/bones.txt 第16行](../tests/fixtures/rust/script/bones.txt#L16) |
| 56 | `select all display` | `-` | `SelectAllDisplay` M218 | 文書 | モデル時に表示・IK・外部親の全キーを選択 | [script/morphs.txt 第42行](../tests/fixtures/rust/script/morphs.txt#L42) |
| 57 | `select all morph` | `-` | `SelectAllMorph` M220 | 文書 | モデル時に全表情キーを選択 | [script/morphs.txt 第22行](../tests/fixtures/rust/script/morphs.txt#L22) |
| 58 | `select all camera` | `-` | `SelectAllCamera` M237 | 文書 | カメラ時に全カメラキーを選択 | [script/camera.txt 第27行](../tests/fixtures/rust/script/camera.txt#L27) |
| 59 | `select all light` | `-` | `SelectAllLight` M238 | 文書 | カメラ時に全照明キーを選択 | [script/camera.txt 第28行](../tests/fixtures/rust/script/camera.txt#L28) |
| 60 | `select all shadow` | `-` | `SelectAllShadow` M239 | 文書 | カメラ時に全セルフ影キーを選択 | [script/camera.txt 第29行](../tests/fixtures/rust/script/camera.txt#L29) |
| 61 | `select all gravity` | `-` | `SelectAllGravity` M240 | 文書 | カメラ時に全重力キーを選択 | [script/camera.txt 第30行](../tests/fixtures/rust/script/camera.txt#L30) |
| 62 | `select all accessory` | `-` | `SelectAllAccessory` M241 | 文書 | カメラ時に全アクセサリキーを選択 | [script/accessory.txt 第20行](../tests/fixtures/rust/script/accessory.txt#L20) |
| 63 | `undo` | `-` | `Undo` C400 | 文書 | ボタン 400 が有効な時点で取り消し | [script/bones.txt 第43行](../tests/fixtures/rust/script/bones.txt#L43) |
| 64 | `redo` | `-` | `Redo` C401 | 文書 | ボタン 401 が有効な時点でやり直し | [script/bones.txt 第45行](../tests/fixtures/rust/script/bones.txt#L45) |
| 65 | `bias` | `nnn` | `CenterBias` M219 | 文書 | モデル時にセンター位置を補正。各値は 7 文字まで | [script2/bias.txt 第6行](../tests/fixtures/rust/script2/bias.txt#L6) |
| 66 | `delete unused` | `-` | `DeleteUnused` M222 | 文書 | モデル時に不要キーを削除し個数を記録 | [script2/unused.txt 第17行](../tests/fixtures/rust/script2/unused.txt#L17) |
| 67 | `shift lip` | `n` | `ShiftLip` M225 | 文書 | モデル時に口のキーを移動。7 文字まで | [script2/lipshift.txt 第6行](../tests/fixtures/rust/script2/lipshift.txt#L6) |
| 68 | `delete lip` | `-` | `DeleteLip` M226 | 文書 | モデル時に口のキーを削除 | [script2/facial.txt 第41行](../tests/fixtures/rust/script2/facial.txt#L41) |
| 69 | `register blink` | `ff` | `RegisterBlink` M227 | 文書 | モデル時に開始・終了欄を確定し、まばたきの登録数を記録 | [script2/blink.txt 第6行](../tests/fixtures/rust/script2/blink.txt#L6) |
| 70 | `delete eye` | `-` | `DeleteEye` M228 | 文書 | モデル時に目のキーを削除 | [script2/facial.txt 第45行](../tests/fixtures/rust/script2/facial.txt#L45) |
| 71 | `register all morph` | `-` | `RegisterAllMorph` M229 | 文書 | モデル時に全表情を登録 | [script2/registerall.txt 第8行](../tests/fixtures/rust/script2/registerall.txt#L8) |
| 72 | `reset morphs` | `-` | `ResetMorphs` M230 | 文書 | モデル時に表情を初期化 | [script2/resetmorphs.txt 第9行](../tests/fixtures/rust/script2/resetmorphs.txt#L9) |
| 73 | `delete eyebrow` | `-` | `DeleteEyebrow` M231 | 文書 | モデル時に眉のキーを削除 | [script2/facial.txt 第49行](../tests/fixtures/rust/script2/facial.txt#L49) |
| 74 | `multiply camera` | `nnnnnnnnnnnnnnnn` | `MultiplyCamera` M242 | 文書 | カメラ時。16 個の倍率・加算値は各 7 文字まで | [script2/multiply-camera.txt 第7行](../tests/fixtures/rust/script2/multiply-camera.txt#L7) |
| 75 | `multiply bone` | `nnnnnnnnnnnn` | `MultiplyBone` M251 | 文書 | モデル時。12 個の倍率・加算値は各 7 文字まで | [script2/multiply-bone.txt 第7行](../tests/fixtures/rust/script2/multiply-bone.txt#L7) |
| 76 | `multiply morph` | `nn` | `MultiplyMorph` M252 | 文書 | モデル時。表情の倍率・加算値は各 7 文字まで | [script2/multiply-morph.txt 第6行](../tests/fixtures/rust/script2/multiply-morph.txt#L6) |
| 77 | `physics frames` | `o` | `PhysicsFrames` M275 | 文書 | モデル時。物理演算 ON/OFF のメニューを確認 | [script2/physicsframes.txt 第6行](../tests/fixtures/rust/script2/physicsframes.txt#L6) |
| 78 | `scale range` | `ffnooo` | `ScaleRange` C424 | 文書 | モデル時に範囲・倍率とボーン、表情、表示の指定を確認 | [script2/range-undo.txt 第7行](../tests/fixtures/rust/script2/range-undo.txt#L7) |
| 79 | `settle` | `f` | `Settle` 専用 | 本体 | 通常操作後の既定 2 回の描画回数を変更。0 も可 | [physscen/budget.txt 第6行](../tests/fixtures/rust/physscen/budget.txt#L6) |
| 80 | `pump` | `ff` | `Pump` 専用 | 本体 | 回数と経過ミリ秒を指定。トレース中は各回を出力 | [physscen/budget.txt 第10行](../tests/fixtures/rust/physscen/budget.txt#L10) |
| 81 | `play` | `ff` | `Play` C409/410/408 | 本体 | 停止中に開始・終了フレームを設定。物理編集時の 408 は無効 | [physscen/budget.txt 第9行](../tests/fixtures/rust/physscen/budget.txt#L9) |
| 82 | `stop` | `-` | `Stop` C408 | 本体 | 再生中だけ停止。物理モードと貼り付け可否を復元 | [physscen/budget.txt 第11行](../tests/fixtures/rust/physscen/budget.txt#L11) |
| 83 | `loop` | `o` | `Loop` C411 | 本体 | ループの指定を再生設定と保存値に反映 | [physscen/loop.txt 第5行](../tests/fixtures/rust/physscen/loop.txt#L5) |
| 84 | `step forward` | `-` | `StepForward` C419 | 文書 | 上端を確認し 1 フレーム進め、表示と履歴を更新 | [physscen/mode3.txt 第10行](../tests/fixtures/rust/physscen/mode3.txt#L10) |
| 85 | `step back` | `-` | `StepBack` C418 | 文書 | 0 を下限に 1 フレーム戻し、表示と履歴を更新 | [physscen/mode3.txt 第12行](../tests/fixtures/rust/physscen/mode3.txt#L12) |
| 86 | `physics reset` | `-` | `PhysicsReset` M268 | 本体 | 物理ワールドを初期化 | [physscen/mode.txt 第23行](../tests/fixtures/rust/physscen/mode.txt#L23) |
| 87 | `physics mode` | `l` | `PhysicsMode` M272/265/269/270 | 本体 | 0〜3 のメニューを選択。再生中の変更は停止またはループで復元 | [physscen/mode.txt 第6行](../tests/fixtures/rust/physscen/mode.txt#L6) |
| 88 | `physics playback toggle` | `-` | `PhysicsPlaybackToggle` M271 | 本体 | 再生中の物理演算設定を切替 | [physscen/mode.txt 第12行](../tests/fixtures/rust/physscen/mode.txt#L12) |
| 89 | `trace` | `t` | `Trace` 専用 | 本体 | 1 本のみ。開始ブロックと pump の各回を記録 | [physscen/budget.txt 第8行](../tests/fixtures/rust/physscen/budget.txt#L8) |
| 90 | `answer file` | `t` | `AnswerFile` 専用 | 本体 | 入力を確認して回答を予約。通常操作後に余った回答はエラー | [script2/pmm1/v1_multi.txt 第4行](../tests/fixtures/rust/script2/pmm1/v1_multi.txt#L4) |
| 91 | `drag` | `fn` | `DragKeys` 専用 | 文書 | 開始列の表示範囲と選択キーを確認。距離は整数のみ | [script3/drag.txt 第24行](../tests/fixtures/rust/script3/drag.txt#L24) |
| 92 | `delete model` | `-` | `DeleteModel` C437 | 文書 | モデル削除の確認が必要。英名編集中は拒否、物理編集画面は閉じる | [script3/deletemodel.txt 第16行](../tests/fixtures/rust/script3/deletemodel.txt#L16) |
| 93 | `camera reference` | `l` | `CameraReference` C412/531 | 文書 | モデル参照またはボーン参照。0 は解除、3 は拒否 | [script3/camref.txt 第7行](../tests/fixtures/rust/script3/camref.txt#L7) |
| 94 | `load lip sync` | `t` | `LoadLipSync` M224 | 本体 | VSQ 入力とモデルを確認。生成テキストを出力へ複写 | [script3/lipsync.txt 第4行](../tests/fixtures/rust/script3/lipsync.txt#L4) |
| 95 | `drop` | `t` | `Drop` 専用 | 本体 | 入力を絶対パスで渡す。拡張子とドロップ時の通知を確認 | [script3/lipsync.txt 第10行](../tests/fixtures/rust/script3/lipsync.txt#L10) |
| 96 | `english open` | `-` | `EnglishOpen` M259 | 文書 | モデル選択中に英名編集を開く | [script3/english.txt 第6行](../tests/fixtures/rust/script3/english.txt#L6) |
| 97 | `physics model open` | `-` | `PhysicsModelOpen` M262 | 文書 | モデル選択中に剛体・ジョイント編集を開く | [script3/pmdedit.txt 第8行](../tests/fixtures/rust/script3/pmdedit.txt#L8) |
| 98 | `dialog text` | `ft` | `DialogText` D | 文書 | 開いている画面の有効な欄に文字を設定 | [script3/english.txt 第7行](../tests/fixtures/rust/script3/english.txt#L7) |
| 99 | `dialog click` | `f` | `DialogClick` D | 文書 | ボタン番号と有効状態を確認。自動チェックやラジオの通知を送る | [script3/pmdedit.txt 第12行](../tests/fixtures/rust/script3/pmdedit.txt#L12) |
| 100 | `dialog select` | `ff` | `DialogSelect` D | 文書 | リストまたはコンボの項目番号を確認 | [script3/english.txt 第9行](../tests/fixtures/rust/script3/english.txt#L9) |
| 101 | `dialog ok` | `-` | `DialogOk` D | 文書 | IDOK を送り、閉じたことを確認。モデル拡張の通知を記録 | [script3/english.txt 第15行](../tests/fixtures/rust/script3/english.txt#L15) |
| 102 | `dialog cancel` | `-` | `DialogCancel` D | 文書 | IDCANCEL を送り、閉じたことを確認。英名はキャンセル時も反映 | [script3/english.txt 第21行](../tests/fixtures/rust/script3/english.txt#L21) |
| 103 | `toon` | `ft` | `Toon` M261 | 文書 | スロットは 1〜10、ファイル名は CP932 で 99 バイトまで | [script3/pmdedit.txt 第6行](../tests/fixtures/rust/script3/pmdedit.txt#L6) |
| 104 | `save pmd refused` | `t` | `SavePmdRefused` M263 | 文書 | 保存せずに拒否通知が出ることを確認。実行ファイル隣の同名を保護 | [script4/pmx263.txt 第5行](../tests/fixtures/rust/script4/pmx263.txt#L5) |
| 105 | `outside parent open` | `-` | `OutsideParentOpen` C442 | 文書 | モデル選択時の外部親。632 の登録では閉じず、キャンセルで終了 | [script4/outsideparent.txt 第8行](../tests/fixtures/rust/script4/outsideparent.txt#L8) |
| 106 | `accessory order open` | `-` | `AccessoryOrderOpen` M249 | 文書 | アクセサリ順。リスト選択、名前、描画境界と 632 の確定 | [script4/accessoryorder.txt 第7行](../tests/fixtures/rust/script4/accessoryorder.txt#L7) |
| 107 | `model draw order open` | `-` | `ModelDrawOrderOpen` M288 | 文書 | モデル描画順。上下移動後 632 で確定 | [script4/modelorder.txt 第8行](../tests/fixtures/rust/script4/modelorder.txt#L8) |
| 108 | `model calc order open` | `-` | `ModelCalcOrderOpen` M289 | 文書 | モデル計算順。上下移動後 632 で確定 | [script4/modelorder.txt 第15行](../tests/fixtures/rust/script4/modelorder.txt#L15) |
| 109 | `view drag` | `bmii` | `ViewDrag` 専用 | 文書 | ボタンと修飾キー、画面上の座標、押下・移動・解放を確認 | [script4/viewoffset.txt 第5行](../tests/fixtures/rust/script4/viewoffset.txt#L5) |
| 110 | `physics drag` | `rami` | `PhysicsDrag` 専用 | 文書 | 物理編集画面の剛体かジョイント、操作、軸、修飾キーを確認 | [script4/jointdrag.txt 第18行](../tests/fixtures/rust/script4/jointdrag.txt#L18) |
| 111 | `load background movie` | `t` | `LoadBackgroundMovie` M213 | 文書 | 背景動画の入力とメニューを確認 | [script4/background.txt 第8行](../tests/fixtures/rust/script4/background.txt#L8) |
| 112 | `load background picture` | `t` | `LoadBackgroundPicture` M232 | 文書 | 背景画像の入力とメニューを確認 | [script4/background.txt 第9行](../tests/fixtures/rust/script4/background.txt#L9) |
| 113 | `toggle background movie` | `-` | `ToggleBackgroundMovie` M216 | 文書 | 背景動画の表示を切替。未読込時は変化なし | [script4/background.txt 第4行](../tests/fixtures/rust/script4/background.txt#L4) |
| 114 | `toggle background picture` | `-` | `ToggleBackgroundPicture` M233 | 文書 | 背景画像の表示を切替。未読込時は変化なし | [script4/background.txt 第5行](../tests/fixtures/rust/script4/background.txt#L5) |
| 115 | `toggle black background` | `-` | `ToggleBlackBackground` M282 | 文書 | 背景色の黒と白を切替 | [script4/background.txt 第6行](../tests/fixtures/rust/script4/background.txt#L6) |
| 116 | `dialog edit` | `ft` | `DialogEdit` D | 文書 | 文字設定後に Enter を送り、欄ごとの確定処理を実行 | [script4/physicsdrag.txt 第9行](../tests/fixtures/rust/script4/physicsdrag.txt#L9) |

## 再現手順

リポジトリ直下で次を実行する。`windows_script_outputs` は 54 本を各組のファイル名順で実行し、Windows 版が記録した `expected` を読み込む。

```sh
cd rust
cargo +1.95.0 test --locked -p mds-doc
cargo +1.95.0 test --locked -p mds-app --test script_cli --test trace_cli
```

旧版を再測定する場合は [スクリプト試料の作り方](../tests/fixtures/rust/script/README.md) と [物理再生の記録条件](../tests/fixtures/rust/physscen/README.md) を参照する。入力を検証専用の実行ファイルと同じディレクトリへ複製し、各スクリプトごとに空の出力ディレクトリを作る。下の例では 2 行目でカメラに切り替えても、3 行目は直近のモデルに対して PMD 保存を試みる。

```text
load model chain8.pmx
select camera
save pmd refused refused.pmd
save pmm after.pmm
```

```powershell
New-Item -ItemType Directory -Path .\result
.\MikuDanceStudio.exe --mds-script .\commands.txt .\result
```

この例では 3 行目の拒否通知が `messages.tsv` に残り、`refused.pmd` は作られず、4 行目で PMM と EMM が保存される。メッセージは `Data/mmconfig.ini` の言語に従う。対照として 3 行目を `select bone センター` に置き換えると、モデル画面での選択が必要なため 3 行目で停止し、4 行目の保存は実行しない。

## 結果の判定と保護

構文検査を通過したら、旧 x64 版と Rust 版で同じファイルを同じ順に実行する。入力ディレクトリは別々の複製を使い、実行ごとに出力先を空にする。先に終了コード、行番号と診断文、作成したファイルの集合を比べる。失敗した場合は後続の明示保存が行われず、既存ファイルが残ることも確認する。

- 保存時の `manifest.tsv` は実行行、ファイル名、SHA-256 の順。各ファイルのハッシュを確認してから、EMM 内の実行ファイルの親パスだけをそろえる。その他のファイルは全バイトを比較する。失敗時は終了値、行、診断、後続操作が走っていないこと、既存ファイルの維持を調べる。
- タイムラインの [drag.rs](../rust/crates/mds-doc/src/script/drag.rs) は指定列に選択キーが表示されることを確認する。空列と未選択列を区別し、範囲外の列では移動しない。`view drag` と `physics drag` の旧版での測定には [ウィンドウ固有の条件](../tests/fixtures/rust/script4/README.md) がある。
- [物理編集のスロット](../rust/crates/mds-doc/src/script/physics_dialog/records.rs) は追加・削除で一覧順と保存順が異なる。確定時にリンクを詰め直し、削除された剛体を参照したままのジョイントは拒否する。旧版で剛体 0 を削除してすぐにジョイントを追加すると、初期値が削除済みの 0 で、両端が `0xffffffff` の PMD を生成し得る。
- PMD 保存の拒否確認が失敗した場合も、実行ファイルの隣に作業用の PMD を残さない。VSQ の拒否で同じ名前の既存テキストを削除しない。既存の作業用ファイルを含むディレクトリで旧版を試さないこと。
- 既存の Windows 版の保存物を合否判定に使う。Wine 上での旧 x64 の再測定では、物理トレースの浮動小数点、姿勢変換、背景表示と画面上のドラッグ結果に Windows 採取物との相違がある。スクリプトからの操作先と通知を対象とし、描画や物理計算本体の差の原因はここでは判定しない。
