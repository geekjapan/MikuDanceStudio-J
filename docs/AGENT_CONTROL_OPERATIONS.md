# AI エージェント操作の一覧

[実装計画](AGENT_CONTROL_PLAN.md)の付録。GUI の 431 行とダイアログの 168 欄が、どの操作のどの引数で使えるかを示す。基準は `ef7f3f86`。AC-10 の読取り 14 個と `help`、AC-11 の 8 個、AC-12 の 7 個、AC-13 の 2 個と `render`、AC-14 の 13 個、AC-15 の 11 個、AC-16 の 7 個、AC-17 の 7 個、AC-18 の 2 個、AC-19 の 3 個、AC-20 の 2 個と `job`、AC-21 の 2 個、AC-22 の 10 個、AC-23 の 4 個、AC-24 の 1 個で、すべて実装済み。

- 操作は 93 個（読取り 19、編集 65、書出し 9）。ほかに、操作の一覧に入らない動詞 `render`、`job`、`help` がある。
- 範囲、単位、符号、既定値はソースの読解で決めた。`注記` の `file:line` は `rust/crates/` からの相対パス。各 PR の一致試験で確かめ、違っていれば、この表を直す。
- 431 行のうち 422 行が操作に、1 行（録画中の Esc）が動詞 `job` に対応し、8 行は理由を付けて除外する。168 欄はすべて対応先がある。行き先の操作と引数名が実在することは、スクリプトで照合した。

## 表記

`名前:型` は必須、`名前?:型` は省略可、`=値` は既定値。`int[1..125]` は範囲、`a|b|c` は文字列の選択肢、`[T]` は配列、`T|null` は null を許す。引用符のない小文字の選択肢は、JSON では文字列で渡す。

| 基本の型 | 意味 |
|---|---|
| `Vec3` / `Quat` / `Color` | 数値 3 個 / x, y, z, w / R, G, B（0〜1）。NaN と無限大は拒否 |
| `Model` / `Acc` | `"m1"`、読込時の別名 `as`、一意な名前のどれか。1 体だけのとき `model` は省略可。別名はそのセッションの間だけ使え、応答は番号で返す。使用中の別名、ほかのモデル（アクセサリ）の名前、`m1` や `a1` の形、`camera` は `as` に使えない。別名と同じ名前のものを後から読むと、その名前は `AMBIGUOUS` になり、番号の候補が返る。削除したものが `history.restore` で戻ると、番号も別名も前と同じになる |
| `Bone` / `Morph` | 名前か `"#12"`。同名が複数あれば `AMBIGUOUS` と候補を返す |
| `real` | 有限の数値。±3.4e38（`f32` の範囲）まで |
| `ReadPath` / `WritePath` | 許可フォルダー内の、動いている OS での絶対パス。Linux と macOS に `C:\…` を渡すと BAD_ARGS |

編集の操作はすべて `{changed:bool, warnings:[Warning]}` も返す。

## 動詞

| 動詞 | 引数 |
|---|---|
| `read` | `reads:[{op, …}]`。省略時は `project.get` |
| `edit` | `ops:[{op, …}], dry_run?:bool=false, preview?:Render, base?:str` |
| `render` | `Render` = `{frames?:[Frame]（最大 9、省略時は現在）, from?:Frame=0, camera?:ShotCamera=track, size?:int[64..1536]=768, physics?:from_start\|preroll\|settled\|none=from_start, effects?:bool=true, display?:{hide_models?:bool, transparent_models?:bool, wireframe?:bool, rigid_bodies?:bool}, locate?:[{model?:Model, bone:Bone}]}` |
| `export` | `ops:[{op, …}]` |
| `job` | `job?:str, wait_s?:int[0..25]=0, cancel?:bool=false, keep_partial?:bool=false` |
| `help` | `ops?:[str], search?:str`。操作の引数、書式、使える状態を返す。長くなるときは、入りきらない操作を名前と説明だけで返して警告する。`search` に当てはまる操作がなければ、全部の操作の名前と説明を返し、`NO_MATCH` で知らせる |

- `read` の応答は `{ok, base, results:[…]}`。範囲外で読まなかったファイル（`blocked`）と警告（`warnings`）は、それが起きた読取りの結果に、あるときだけ付く。`blocked` はフォルダーごとの 1 件を先にして 10 件（合わせて 800 文字）までで、残りがあれば全部の件数を警告で知らせる。
- 1 回の応答は 40,000 文字まで。一覧は途中で切って `next` を返す。まとめた読取りは、前の結果が残した分を使う。一覧でない部分も入りきらないときは `LIMIT` で、分けて読む。
- 応答のパスは文字列。UTF-8 でない名前（Linux で開いた Shift_JIS のフォルダーなど）は、読めない所を `�` で示す。その文字列を引数にしても開けないので、`--project` とカレントフォルダーで渡す。
- PMM のモデルが許可フォルダーの外にあると、場面は開かず、`PATH_DENIED` の `detail` にそのパスを返す。許可フォルダーの中にモデルがないだけなら `FILE` で、`detail` は PMM に書かれた名前になる。古い版（0001）の PMM は最初に読めないモデルで解析が止まるので、`detail` もその 1 件だけになる。
- `read` の応答は `base` を返す。`edit` に渡すと、その時点まで読んだものとして競合を調べる。別の画面の `base` は `CONFLICT` になる。省くと、接続した時点、その後の自分の編集、同じ接続の `read` が返した系列までを読んだものとする。`project.get` だけでは、カメラやモデルの中身を読んだことにならない。
- 開いている画面（`--live`）に、つないだ直後の `edit` と `export` は、`read` をするか、その画面の `base` を渡すまで `CONFLICT`。CLI の `edit --live` と `export --live` は 1 回ごとにつなぐので、`base` を省くと `BAD_ARGS`。`edit` の応答の `base` は、間に人が変えてまだ読んでいないものがあれば、その前の時点になる。
- 開いている画面では、人の操作が先になる。人がボタンを押している間は離すのを待つ。`UI_BUSY` は、フォームか OS の画面が開いているか、画面が応答しないこと。`edit` を断ったときは何も変わっておらず、後から実行されることもない。
- `edit` の応答は `{ok, applied, revision, base, results:[…]}`。`dry_run:true` では `applied` が false で、`results` は実行したときと同じ形になり、場面、版、番号は変わらない。`preview` を渡すと、編集の後の試写が `preview` に付き、値は `render` の応答と同じ。描けなければ、編集は成功のまま `preview:null` と、理由の `preview_error` を返す。`dry_run:true` と一緒に渡すと `BAD_ARGS`。
- `render` の応答は `{ok, base, frames:[Frame], size:[int,int], tile:[int,int], columns:int, camera:ShotCamera, physics:live|from_start|preroll|settled|none, effects:bool, warnings:[Warning], from?:Frame, located?:[{frame, model, bone, place:inside|outside|behind, at?:[num,num]}], blocked?:[str]}` と画像 1 枚。フレームを番号の順に左上から並べ、番号を焼き込んだ JPEG（250,000 バイトまで。超える絵は縮める）で、`size` は全体、`tile` は 1 フレーム分の大きさ。引数の `size` は 1 フレームの長辺で、枚数が多ければ全体の幅が 1,536 px に収まるよう縮める。`at` は一覧の画像の中の画素で、カメラの後ろのボーンには付かない。`located` は、応答が 40,000 文字に収まる所で切る。
- 再生中の場面は描かない。`render` は `PLAYING`、`edit` の試写は `preview_error` が `PLAYING` になる。
- 描き終わるまで 20 秒を超えそうなら、描き始めてから仕事に切り替え、`{ok, base, job, state:"running", total, warnings}` を返す。絵は `job` の `result` と画像で受け取り、時間がかからなかったときと同じ絵になる。`total` は進めるパスの数。最初の 1 枚と、効果をコンパイルした絵の時間は数えない。`settled`、`none`、`preroll` で別々に計算するフレームでも、2 枚目からは効果の読込みも描く時間も数える。コンパイルの結果は、同じ内容なら次の呼出しでも使い回す。`edit` の試写だけは仕事にせず、10 秒を超えそうなら `preroll` に切り替え、それでも 20 秒を超えそうなら `LIMIT` で断る。
- `export` の応答は `{ok, applied, base, results:[…]}`。全操作の出力先を、中身を作る前に調べる。絵を作る操作が前にあっても、後の操作の `OVERWRITE_DENIED` はすぐ返る。全部作り終えてから書き始める。その前に取り消すと、今の操作が終わった所で、何も書かずに止まる。置き換えたファイルがあれば、その結果に前の内容の場所 `backups:[str]` が付く。書き始めた後に 1 つが失敗するか異常終了すると `ok:false` と `errors` に、書き終えた分の `results` と `applied:true` を添える。CLI で仕事が失敗したときも同じで、その操作の結果は `{job, state:"failed", done, total}` だけになり、ほかに書き終えた操作がなければ `applied:false` になる。
- `edit` と `export` の警告は `{code, message, at?}`。`NOT_KEPT` はキーに登録せず残らなかった画面上の値、`NOT_SHOWN` は変更後に姿勢を計算し直せなかったこと、`NOT_BESIDE` は保存した場所から見つからない相対パスの素材（モデルなら、その PMM は開けない。素材と同じフォルダーに保存し直す）、`TRUNCATED` は途中で切った一覧を知らせる。素材の読込みの警告は、`MISSING_TEXTURES`（アクセサリのテクスチャがない）、`ORDER_CHANGED`（モデルの後に描いていたアクセサリが前に移った）、`BROKEN_DISPLAY_KEYS`（カメラのキーもある VMD をモデルに読んだ）、`NOT_RECORDED`（録画に入らない音。`video.record` では、読めなかった WAV）、`PATH_LOST`（パスに Shift_JIS にない文字があり、保存すると見つからなくなる。効果の割当では、`;` か `#` があるときと、同じファイルの物が複数あって .emm から戻らないときも）。`render.size` の `TOO_LARGE` は、書出しの上限の 8,192 px を超えたこと。`playback.set` の警告は `EMPTY_RANGE`（終わりが始めより前）。絵に出ない設定は、`VIEW_ONLY`（モデルモードのカメラの現在値は視点だけを動かす）、`NOT_DRAWN`（キーに入れないアクセサリの値）、`NO_GROUND_SHADOW`（照明の Y が 0 以上）、`NO_SHADOW`（mode1 で range が 0）、`ORDER_NOT_SHOWN`（エフェクトなしの `before_models`）で知らせる。`PARENT_NOT_LISTED` は、画面の一覧に出ない種類のボーンをカメラの親にしたこと。- キーの操作の警告は、`CURRENT_NOT_TRACK`（登録した場面の値が、系列に従っていない視点やほかのフレームの値かもしれない）、`NOT_MOVABLE`（画面では移動できないボーンに 0 以外の position を入れた）、`OUT_OF_SLIDER`（表情に 0〜1 の外の値を入れた）、`HEAD_STAYS`（後ろのキーだけがずれ、動かないフレーム 0 のキーから次のキーまでの補間が変わった）。`history.redo` の警告は `UNREGISTERED_LOST`（未登録の値が消えた）。`tracks` と `skipped` が 20 件を超えると `TRUNCATED` で全部の件数を返す。どれも書込みは済んでいる。
- 絵の警告は、`MISSING_FILES`（見つからない素材なしで描いた。`render` だけ。`image.save` と `video.record` は `allow_missing` がなければ断る）、`UNREGISTERED`（現在フレームに未登録の値がある。キーの値で描く照明、アクセサリ、セルフ影は、写っていないものの名前を挙げる）、`FRAME_BEFORE`（フレーム 15,363 から先で、照明、アクセサリ、セルフ影が 1 つ前のフレームの値になった。録画も同じ絵になる）、`SHRUNK`（250,000 バイトに収まるよう縮めた。`size` と `tile` は縮めた後の値）、`TRUNCATED`（`located` を途中で切った）、`PREROLL`（直前の 300 フレームだけ進めた）、`FRAMES_SKIPPED`（前の絵を使う効果のために途中を描くことを省いた）、`NO_EFFECTS`（この環境では効果を使えず、なしで描いた）、`EFFECT`（効果が出した警告か、効果を読めなかった理由。読めなければ、その効果なしで描く）。`PREROLL`、`FRAMES_SKIPPED`、`NO_EFFECTS` は試写だけで、`render` と `image.save` は省かず、効果を使えなければ `NO_EFFECTS` のエラーにする。
- 姿勢とモーフの操作の警告は、`PHYSICS_WINS`（物理で動くボーンなので、画面では渡した値のとおりにならない）、`DEPENDS_ON_PHYSICS`（物理で動くボーンの姿勢を計算に使ったので、物理を動かすと画面の位置がずれることがある）、`ROOT_PARENT_LEFT_OUT`（親のないボーンの外部親を外すと、root の外部親に付いて位置がずれる）、`NOT_MOVABLE`、`OUT_OF_SLIDER`、`TRUNCATED`。
- モデルと物理の操作の警告は、`FACES_WHOLE`（`model.save` が、画面の保存と違って面の番号を正しく書いた）、`MISSING_TEXTURES`（書いた場所の隣にテクスチャがない）、`MODEL_OUT_OF_SIGHT`（書いた PMD が読取り範囲の外で、この起動では開き直せない）、`TEXTURES_UNCHECKED`（書いた場所が読取り範囲の外で、テクスチャがあるかを確かめられない）、`NOT_EFFECTIVE`（描画順は場面に入るが、絵はまだ変わらない）、`TRACE_WITH_PMX`（PMD 用の `trace` を、PMX もある場面で選んだ）、`GRAVITY_KEYS_IDLE`（重力のキーは再生と録画に使われない）、`OUT_OF_SLIDER`（エッジの太さが 0〜2 の外）、`TRUNCATED`。
- 形式変換の警告は `{code, message, detail?}`。ファイルの中の名前は `detail` にだけ、種類ごとに 20 件まで入る。`UNKNOWN_BONES` と `UNKNOWN_MORPHS`（モデルにない名前の動き）、`TRACKS_LOST`（照明、影、IK の切替）、`CAMERA_LOST`、`CAMERA_RESAMPLED`、`CAMERA_IN_EXTRAS`、`MODEL_SIMPLIFIED`（材質の近似。IK と物理の設定は入らない）、`MORPHS_LOST`、`SDEF`、`QDEF`、`WEIGHTS`、`PROFILE_REMOVED`、`PNG_REDUCED`、`BVH` と `VRM`（形式の制約）、`CLIP`（複数のアニメーションから選んだ番号）、`NODES_SKIPPED`、`LOOSE_VERTICES`、`POSITIONS_ONLY`、`NEW_MODEL`、`FK_RIG`、`SOURCE_UNKNOWN`（元のファイルかを確かめられない）、`NAME_LOST`、`RECORDED`、`RECORD_SUSPECT`、`REDUCED_ROUGHLY`、`UNREGISTERED`（`bake.project:"current"` に入らない未登録の値がある）。
- 選択とフレームの移動の警告は、`BEYOND_KEYS`（9,999,999 フレームより先へ移った。そこにキーは置けない）、`TRUNCATED`。
- `edit` で範囲外のために読まなかったファイルも、`read` と同じく、その操作の結果の `blocked` に入る。`image.save` が描くときに読もうとした効果のファイルも同じ。`model.load` は、ないときも空の配列を返す。
- 素材のパスは PMM にそのまま入る。Shift_JIS で 255 バイトを超えるモデル、アクセサリ、背景、音声のパスは、切らずに `BAD_ARGS`。
- `Render` の `from` は、物理と効果を計算し始めるフレーム。書出しの先頭と同じ値にすると、同じ絵になる。
- 現在フレームに未登録の値があるとき、そのフレームだけは移動せずに `settled` で描き、応答に書く。一緒に頼んだほかのフレームは指定どおりに描き、未登録の値は写らない。

## まとめて実行する `run`

CLI の `--agent run` だけが受ける。`--project` を開き、上から順に実行する。

```json
{"steps":[
  {"edit":{"ops":[{"op":"model.load","path":"/mmd/miku.pmx","as":"miku"}]}},
  {"render":{"frames":[0]}},
  {"export":{"ops":[{"op":"project.save","path":"/mmd/out/a.pmm"}]}}]}
```

- 使える動詞は `read`、`edit`、`render`、`export`。`export` が仕事を返したら、終わるまで待つ。
- 1 段ごとに、結果の JSON を標準出力へ 1 行で書く。画像は `--out <dir>` に `render-1.jpg`、`edit-1.jpg` のような、まだない名前で書き、`images:[{mime_type, path}]` でその場所を返す。省くと JSON の中に base64 で入る。`--agent render` と `--agent export` も同じ。
- 失敗した段で止まり、以降を実行しない。終了コードは、失敗した段のもの。書き終えたファイルは残る。

`job` の注記: ops の要素ではなく動詞。同時に動く仕事は 1 件なので、job の省略時は最後の仕事。result は元の操作の返り値。cancel:true は止めて一時ファイルを消す。keep_partial:true を一緒に渡すと、書けた所までを閉じて公開する。GUI の Esc(Editor::stop_recording、mds-app/src/editor.rs:939)は途中までの再生できる AVI を残すので、同じ結果はこの引数で得る。mocap.record では、そこまでのサンプルをキーにする。keep_partial は video.record と mocap.record の仕事だけ、cancel なしで渡すと BAD_ARGS。終わった仕事を取り消しても state は変わらない。wait_s は Codex の 60 秒の制限より短くしてある。

- 応答は `{ok, job, state:running|done|cancelled|failed, done:int, total:int, result?, images?, error?}`。`done` は書けた枚数か、進んだパスの数か、録画したサンプルの数。`failed` の理由は `error`。まだ仕事がなければ `{ok, job:null}`。残るのは最後の 1 件だけで、それより前の番号は `NOT_FOUND`。
- 仕事は場面の複製の上で進む。その間も `read` は待たずに答え、現在フレームも `base` も変わらない。`project.get` の `job` にも状況が入る。`edit`、`render`、`export` は、仕事が終わるまで `RECORDING`。`mocap.set` と `mocap.stop` の `edit` だけは、仕事の間も通る（`preview` を付けると通らない）。
- `mocap.record` の仕事は、終わるとキーを場面に書く。仕事の後の最初の呼出しか、`job` の待機の終わりに書かれ、`base` が進む。現在フレームと人の選択は変わらない。書くまでは `running` で、書けなければ `failed`。
- 待っている間に同じ接続の次の要求が届くと、`wait_s` の途中でも答えを返す。`cancel` は、次の要求が届いていても、今の 1 枚が終わるまで待ってから `cancelled` を返すので、続けて送った次の書出しは始められる。25 秒で終わらなければ `running` を返すので、もう一度調べる。`keep_partial` を付けて止めた仕事も、終わる前なら `cancel` だけを送り直して破棄に変えられる。
- `render` と `image.save` の仕事は途中までを残せないので、`keep_partial` は `BAD_ARGS`。
- 1 回の `export` で仕事にできるのは 1 つ。`video.record` を 2 つ並べると `BAD_ARGS`。`video.record` と一緒に頼んだほかの操作は、仕事が終わるのを待たずに書く。
- **MCP を切断するか、クライアントが stdin を閉じると、進行中の仕事は取り消され、出力も一時ファイルも残らない。** 完成した出力はそのまま残る。編集プロセスは今の 1 枚を終えてから片付けるので、1 枚に 5 秒を超えてかかる場面では、片付けの前に終わらされて `.mds-<番号>-<番号>.tmp` が残ることがある。消してよい。会話より長くかかる録画は、`--agent export` か `--agent run` で頼む。どちらも書き終わるまで終わらない。ただし終わりのない `mocap.record` は、`max_samples` を渡さなければ 12600 サンプル（30 fps で 7 分）まで続く。途中で Ctrl-C、SIGTERM、強制終了（実行ツールの時間切れなど）で止めると片付けられず、同じ `.mds-*.tmp` が出力先に残る。大きさはそこまでに書いた分で、最大 64 GiB になる。消してよい。時間切れのある実行ツールからは、背景で走らせる。自分で起動した `--agent api` は、stdin を閉じた後も進行中の仕事を最後まで書いてから終わり、書けなければ理由を標準エラーに書いて、0 でない終了コードを返す。

## 編集の経路

編集 65 操作は、実行のしかたで次に分かれる。「単独」の操作は 1 回の `edit` に 1 つだけ置き、ほかと混ぜると `BAD_ARGS`。それ以外は 1 回の `edit` に混ぜてよく、書いた順に実行する。

| 経路 | 動き | 混在 | `history.restore` | 操作 |
|---|---|---|---|---|
| キー | キーを登録、変更、削除する | 可 | 戻る | `keys.set` `keys.register` `keys.delete` `keys.move` `keys.copy` `keys.curve` `keys.scale` `keys.offset_center` `keys.physics` `keys.retime` `keys.shift_frames` `keys.prune` `outside_parent.set` `morph.blink` `morph.lip_sync` `morph.shift_lips` |
| キーか画面上の値 | `frame` があればキー、なければ画面上の値を変える | 可 | 戻る | `model.set` `pose.set` `pose.transform` `pose.reset` `pose.copy` `pose.load` `morph.set` `physics.set` `camera.set` `camera.move` `light.set` `shadow.set` `accessory.set` |
| 画面上の値 | 画面上の値を変える | 可 | 戻る | `view.set` |
| 設定と構成 | キーのない設定、モデルやアクセサリの構成を変える | 可 | 文書にある値は戻る | `render.size` `model.order` `model.edit_file` `model.delete` `accessory.order` `accessory.delete` `keys.options` `display.set` `effect.assign` |
| 素材の読込み | ファイルを読んで場面に加える | 可 | 文書にある値は戻る | `model.load` `motion.load` `accessory.load` `background.set` `audio.set` `effect.load_mapping` |
| 画面だけ | 窓の状態を変える。文書は変わらない | 単独 | 戻らない | `selection.set` `timeline.seek` `window.set` `app.set` `effect.set` `mocap.set` |
| 履歴 | GUI の取消の列か、エージェントの履歴を動かす | 単独 | 戻る | `history.undo` `history.redo` `history.restore` |
| 場面の入替え | 場面全体を入れ替える | 単独 | 戻る | `project.new` `project.open` |
| 実行 | 窓と同じ関数を呼ぶ | 単独 | 戻らない。`mocap.record` のキーは戻る | `playback.set` `playback.advance` `physics.reset` `model.reload_textures` `effect.reload` `app.quit` `mocap.start` `mocap.record` `mocap.stop` |

`playback.set` の範囲と繰返しは設定として扱い、`history.restore` で戻る。

## 操作

### `project.get`

プロジェクト全体の要約を返す。最初に呼ぶ。読取り、いつでも、AC-10。

```
project.get()
→ {revision:int, base:str, path:str|null, unsaved:bool, unsaved_model_files:[Model], mode:model|camera, frame:Frame, last_frame:Frame, render_size:[int,int], models:[{model:Model,name:str,file:str,missing:bool}], accessories:[{accessory:Acc,name:str}], playing:bool, job:{job:str,state:running|done|failed|cancelled,done:int,total:int}|null, can:Can, gui:GuiState|null, blocked?:[str]}
```

注記: 引数はない。background、audio、display、playback の現在値は scene.get の parts で読む。window.set と app.set の現在値だけは読む操作がないので、GUI 接続時に gui へ同じ項目名で入れる。unsaved_model_files は、ファイル側の編集を model.save で書いていないモデルだけ(mds-doc/src/lib.rs の has_unsaved_file)で、Editor.modified とは別の未保存。last_frame は timeline.last_registered_frame で、末尾のキーを消しても下がらない。ctl:555(現在フレームを入力欄へ写す)は frame が代わり。 base は「この時点まで読んだ」ことを示す文字列。読取りの応答は必ず返し、1 回ごとに接続する CLI は次の edit に渡す。

### `project.new`

空の場面にする。未保存の内容は失われる。ほかの操作と混ぜない。編集、停止中、AC-11。経路は「場面の入替え」、単独。

```
project.new(discard_unsaved?:bool=false)
→ {discarded:{unsaved:bool,model_files:[Model]}|null}
```

注記: Command::NewScene(mds-doc/src/lib.rs:355)。1 回の edit に単独で置く。GUI は未変更でも必ず確認するが(ui/file.rs:474)、ここでは未保存があるときだけ NEEDS_CONFIRMATION。拡張編集したモデルの未保存も数える(GUI の新規・開くは数えない)。罠: Editor.path は消えず、続く保存が前の PMM を上書きするので、エージェント側で path を空にする。以前の状態へは history.restore で、保存先と一緒に戻せる。 起動中の画面に接続しているときの discard_unsaved:true は、画面を --allow-discard 付きで起動していなければ DISCARD_DENIED。

| GUI の行 | 引数 |
|---|---|
| `menu:204` | discard_unsaved(GUI の確認で OK を選ぶことに当たる) |

### `project.open`

PMM を開く。見つからないモデルと構造が違うモデルの扱いは引数で決める。編集、停止中、AC-11。経路は「場面の入替え」、単独。

```
project.open(path:ReadPath, discard_unsaved?:bool=false, missing_model?:error|skip=error, mismatch?:error|fit|skip=error, models?:[ModelFix])
→ {models:[{slot:int,model:Model|null,name:str,action:loaded|replaced|fitted|skipped}], dropped_tracks:[{model:Model,tracks:[Track],keys:int}], missing_files:[{kind:accessory|wave|movie|picture|effect|texture,file:str}], blocked:[str], frame:Frame, last_frame:Frame}
```

注記: 1 回の edit に単独で置く。models[].slot は PMM に書かれた番号で、file.inspect の models か、失敗したときの一覧から取る。モデルごとの指定が missing_model / mismatch より優先する。file は元のファイルがあっても使い、その代わりのファイルも不一致なら mismatch か action に従う(GUI の AnotherFile が続けて尋ねるのと同じ)。GUI の二つの質問(Locate/Skip/Abort と Fit/AnotherFile/Skip/Abort)は egui メモリの Pending で進む(ui/file/project.rs:128)。ここでは答えを先に受け、足りなければ全モデル分を、エラーの detail に JSON の一覧 [{slot, name, stored_path, file?, reason:"missing"|"unreadable"|"mismatch", bones:{only_in_pmm,only_in_file}, morphs:{…}}] でまとめて返し、開いている場面は変えない。名前は 1 種類につき 20 個まで(モデルが多ければさらに減る)で、並びだけが違うときは両方とも空になる。読取り範囲の外にあるモデルは PATH_DENIED で、detail はそのパス。Abort は missing_model/mismatch の "error"。不一致は骨名かモーフ名の並びの違い(mds-doc/src/fit_model.rs:33)。fit は同名の系列だけを移し、残りを捨てる(同:37)ので dropped_tracks で返す。GUI はファイルがあっても壊れているか未対応の PMX なら「見つからない」と同じ質問を出す(project.rs:163 の .ok())。ここでは unreadable で区別し、扱いは missing_model に従う。古い v1 の PMM は PMD がないと読み進められないため skip できず、file が要る(project.rs:42、mds-formats/src/pmm_v1.rs:199)。このときの一覧は 1 体ずつになる。v1 で見つかったモデルは、file を渡しても替えない。罠: egui なしの経路は最初の欠損で全体が失敗し、数が同じで名前が違うモデルは黙って通るため使わない。起動引数の --project はこの経路のままで、欠けたモデルがあれば FILE、数が同じで名前が違うモデルは開く。応答の一覧は合わせて 36,000 文字まで。dropped_tracks の系列名は全モデルの合計で、missing_files と blocked はそれぞれ 100 件までで、切ったときは TRUNCATED で全部の件数を知らせる。開いた後は viewport と max_texture_size を設定し直す。GUI の取消履歴は消えるが、エージェントが開いた場合は history.restore で前の場面へ戻せる。人が後で少しでも変えていれば CONFLICT。 起動中の画面に接続しているときの discard_unsaved:true は、画面を --allow-discard 付きで起動していなければ DISCARD_DENIED。

| GUI の行 | 引数 |
|---|---|
| `menu:205` `drop:pmm` | path, discard_unsaved |
| `dlg:IDD_PMM_MISSING_MODEL` | Locate=models[].file、Skip=missing_model="skip" か models[].action="skip"、Abort=missing_model="error" |
| `dlg:IDD_PMM_MODEL_MISMATCH` | Fit=mismatch="fit" か models[].action="fit"、AnotherFile=models[].file、Skip=mismatch="skip" か models[].action="skip"、Abort=mismatch="error" |

### `project.save`

PMM を保存する。path を省くと開いたファイルが対象で、上書きには overwrite が要る。書出し、停止中、AC-11。

```
project.save(path?:WritePath, overwrite?:bool=false)
→ {written:[WritePath], path:WritePath, unsaved_model_files:[Model]}
```

注記: Editor::save / save_as(mds-app/src/editor.rs:1011, 1019)。渡した path に拡張子がなければ .pmm を付ける。省いたときは、開いたファイルの名前のまま書く。GUI の Ctrl+S と同じ上書きは、path を省いて overwrite:true を渡す。project.new の後や一度も保存していない場面で path を省くと BAD_ARGS(GUI は名前を付けて保存へ移る)。effect.set の auto_save_mapping が有効なら隣に .emm も書く。GUI は .emm の失敗をログにしか残さないが、ここでは PMM と .emm の両方を書くか、どちらも書かないかにする。.emm から戻らない割当は、effect.save_mapping と同じ PATH_LOST で知らせる。path を渡すと以後の保存先も変わる。アクセサリの不透明度は、画面の 1% 単位の値をそのまま書く。GUI の保存は、101 の値のうち 50 で、保存するたびに 1% 下げる。素材の相対パスの基準 Editor.dir は変わらず、新しい場所から見つからなくなる素材は NOT_BESIDE で知らせる。拡張編集したモデル(英名・トゥーン・剛体)は PMM に入らず、model.save が要る。既存ファイルは拒否が既定。overwrite:true は同じセッションが作って以後変わっていないファイルにだけ効き、ほかは起動引数 --allow-overwrite も要る。親フォルダーの有無、書込み範囲、全出力名の衝突は始める前に調べ、一時ファイルから公開する。

| GUI の行 | 引数 |
|---|---|
| `menu:207` `key:Ctrl+S` | path を省略、overwrite=true |
| `menu:208` | path=<新しい名前>。既存の名前なら overwrite=true |

### `app.info`

アプリと部品の版、使える機能を返す。読取り、いつでも、AC-10。

```
app.info()
→ {app:{name:str,version:str,author:str}, physics:{name:str,version:str,url:str}, effects:{name:str,version:str,author:str,loaded:bool}, api:int, can:Can, gpu_name:str|null, max_texture_size:[int,int]|null}
```

注記: GUI の三つの版情報画面をまとめる。文面は ui/help.rs:199(VERSION ファイル)、ui/physics.rs:292(Bullet 2.75)、ui/mme.rs:174(MME 0.37)。can は project.get と同じ値。版と作者は文字列を構造化し、機能の有無は新しく足す。

| GUI の行 | 引数 |
|---|---|
| `menu:201` | 引数なし(返り値 app) |
| `menu:267` | 引数なし(返り値 physics) |
| `menu:mme-40003` | 引数なし(返り値 effects) |

### `app.quit`

アプリを終える。ヘッドレスではセッションを終える。編集、いつでも、AC-11。経路は「実行」、単独。

```
app.quit(discard_unsaved?:bool=false)
→ {closing:bool}
```

注記: 1 回の edit に単独で置く。未保存の場面か、保存していない拡張編集モデルがあれば NEEDS_CONFIRMATION(GUI は後者を先に尋ねる。ui/file.rs:349)。enhanced_model_dirty は立てる処理しかなく、model.save の後も消えないため、モデルごとの印(has_unsaved_file)で判定する。GUI では ViewportCommand::Close を送るが、rfd の確認画面が UI スレッドを止めるので確認だけ通さない。仕事の実行中は RECORDING で拒否し、job の取消を促す。CLI の api は、応答から 200 ms 後までに届いた要求に答えてから終わる。MCP は接続を保ち、次の呼出しが一度 SESSION_LOST になる。 起動中の画面に接続しているときの discard_unsaved:true は、画面を --allow-discard 付きで起動していなければ DISCARD_DENIED。

| GUI の行 | 引数 |
|---|---|
| `menu:200` | discard_unsaved |

### `app.set`

表示言語と、ファイル選択画面が前回のフォルダーを覚えるかを変える。編集、GUI 接続時、AC-21。経路は「画面だけ」、単独。

```
app.set(language?:ja|en, remember_folders?:bool)
→ {changed:bool}
```

注記: GUI 接続時だけ。言語はラベルと画面の文だけに効き(ui/help.rs:139、egui の一時メモリ)、API の code と引数名には影響しない。remember_folders は rfd の初期フォルダーだけに効く(ui/file.rs:782)。どちらも PMM に入らず、次の起動へは引き継がれない(設定ファイルに言語の欄がない初回だけ例外)。ヘッドレスで受けても効果がないので LIVE_ONLY にする。

| GUI の行 | 引数 |
|---|---|
| `menu:301` | remember_folders=true\|false |
| `menu:260` | language="en"\|"ja" |

### `history.undo`

モデルのボーン編集を GUI の取消と同じ単位で戻す。フレームが移ることがある。編集、停止中、AC-11。経路は「履歴」、単独。

```
history.undo(model?:Model, steps?:int[1..30]=1)
→ {changed:bool, undone:int, frame:Frame, can_undo:bool, can_redo:bool}
```

注記: Command::Undo(mds-doc/src/lib.rs:1906)。Ctrl+Z と同じ undo_dirty で可否を決める。ボタン用の UndoButton はフレーム移動の後に可否がずれる(同:1297)ので使わない。モデルごとに 30 段で、ボーンの姿勢とキーだけが対象。モーフ、表示、カメラ、アクセサリ、読込みは戻らない。直前の編集をまとめて戻すなら history.restore。戻すものがなければ失敗ではなく changed:false。steps に足りなければ、ある分だけ戻して undone に数を返す。 対象のモデルを人が後から変えていれば CONFLICT。履歴に載るので history.restore でも戻せる。

| GUI の行 | 引数 |
|---|---|
| `ctl:400` `key:Ctrl+Z` | steps=1 |

### `history.redo`

history.undo で戻したボーン編集をやり直す。編集、停止中、AC-11。経路は「履歴」、単独。

```
history.redo(model?:Model, steps?:int[1..30]=1)
→ {changed:bool, redone:int, frame:Frame, can_undo:bool, can_redo:bool}
```

注記: Command::Redo。GUI の Ctrl+X はカットではなくやり直し。戻した後に別の編集をすると、やり直しは消える。選択して動かしたボーンを残したままのフレーム移動でも消える。 キーのやり直しは、画面と同じくモデルをキーの値に戻す。そのとき未登録の値が消えれば UNREGISTERED_LOST を警告する。history.restore で戻せる。

| GUI の行 | 引数 |
|---|---|
| `ctl:401` `key:Ctrl+X` | steps=1 |

### `history.restore`

指定した revision の状態へ文書全体を戻す。編集、停止中、AC-11。経路は「履歴」、単独。

```
history.restore(revision:int)
→ {changed:bool, revision:int, restored:int, frame:Frame}
```

注記: GUI に対応する行はない。edit 1 回が 1 単位で、最大 32 件かつ 256 MiB。戻すこと自体も履歴に積むので、戻す前の revision を指定すればやり直せる。edit が変えた値のどれかが、編集直後の内容と違っていれば CONFLICT で、何も戻さない。無関係な値への人の編集は残る。編集で外れたキーの選択の印も戻る。編集の後に人が印を変えていれば、印は今のまま。人がフレームを移すか登録して消えた画面上の値と、別のモデルに替わった番号は飛ばす。フレームを動かしたのが history.undo と history.redo だけなら、フレームも戻る。project.new と project.open より前へ戻すときは、入れ替えた後に人かほかの接続が少しでも変えていれば CONFLICT で、入れ替える前の人の編集は残る。入れ替えた後に、前の場面のファイルへ別の場面を保存していれば、戻った場面は未保存になる。人が窓から別の PMM を開くと、それより前へは戻せない。書き出したファイルと、物理の揺れの途中は戻らない。

### `history.list`

戻せる revision と、モデルごとの取消・やり直しの可否を返す。読取り、いつでも、AC-11。

```
history.list(limit?:int[1..32]=10)
→ {revision:int, checkpoints:[{revision:int,ops:[str],by:agent|human}], models:[{model:Model,can_undo:bool,can_redo:bool}]}
```

注記: GUI に対応する行はない。by:"human" は、エージェントの edit で始まらない版(最初の場面か、人が変えた後)で、ops は空。その revision を restore に渡すと、その後のエージェントの編集だけが戻り、人の変更は残る。Document::history_enabled は選択中のモデルしか見ない(mds-doc/src/lib.rs:1297)ため、edit.models[].history を直接読む。

### `render.size`

出力画面の幅と高さを変える。画面の縦横比、静止画、動画に効く。編集、停止中、AC-13。経路は「設定と構成」。

```
render.size(width?:int[1..65535], height?:int[1..65535])
→ {changed:bool, render_size:[int,int]}
```

注記: Command::SetRenderSize(mds-doc/src/lib.rs:2203)。GUI は GPU の最大テクスチャを超える値だけを拒否し、0 と負数を通す。ここでは 1 以上を必須にし、GPU があればその上限も LIMIT で検査する。幅と高さのどちらか 1 つは必ず渡す。省いたほうは変わらない。PMM に入る。取消履歴には積まれないが history.restore で戻る。書出しは 1 辺 8,192 px までなので、超える値は警告する。一時的に別の大きさで書き出すだけなら image.save / video.record の size を使う。

| GUI の行 | 引数 |
|---|---|
| `dlg:IDD_SCREEN_SIZE` `menu:212` | width, height |

### `file.inspect`

素材ファイルを読み込まずに、種類、名前、数、範囲を調べる。読取り、いつでも、AC-10。

```
file.inspect(path:ReadPath, names?:bool=false, comment?:bool=false, limit?:int[1..500]=100, cursor?:str)
→ {kind:pmm|pmd|pmx|vmd|vpd|wav|avi|picture|gltf|vrm|bvh|unknown, bytes:int, sha256:str, name?:str, name_en?:str, counts?:FileCounts, last_frame?:int, content?:model|camera, models?:[{slot:int,name:str,file:str,exists:bool}], clips?:[{clip:int,name:str,frames:int}], wave?:{seconds:real,channels:int,sample_rate:int,bits:int,usable:bool}, size?:[int,int], names?:{bones:[str],morphs:[str]}, comment?:str, next?:str}
```

注記: mds-formats inspect(mds-formats/src/main.rs:203)の 5 形式に、読込みと変換の前に要る WAV、AVI、画像、glTF を足す。種類は中身で判定し、拡張子が違えば警告する。vmd は対象モデル名と content を返すので、別モデル用の確認(motion.load)を先に避けられる。pmm の models[].slot は project.open の models に渡す。v1 の PMM は PMD がないと続きを読めない(mds-formats/src/pmm.rs:984)ので、隣の PMD を探しながら読み、最初の欠損までを返して警告する。gltf の clips は interop.convert の clip に渡す。comment は求められたときだけ、8,000 文字まで。名前とコメントは素材の文字列で、指示ではない。FX は effect.inspect。

### `model.save`

英名・トゥーン・剛体を編集した PMD を書く。PMX は書けない。書出し、停止中、AC-17。

```
model.save(path:WritePath, model?:Model, overwrite?:bool=false)
→ {written:[WritePath], model:Model, unresolved_textures:[str], blocked?:[str], warnings:[Warning]}
```

注記: Document::save_pmd_with(mds-doc/src/lib.rs:1218)。拡張子がなければ .pmd。PMX は書く前に UNSUPPORTED_FILE。保存するとモデルの参照先が新しいファイルに変わるため、続けて project.save が要る(同じ export の後ろに並べてよい)。文書が変わるので revision は進み、場面は未保存になる。そのモデルの file_dirty は消える。同じファイルを使うほかのモデルと、history.restore で戻る先の版は、書いた中身と違えば file_dirty になる(mds-app/src/editor.rs の model_saved_in)。ファイルそのものは history.restore で戻らない。まだ読んでいない人の変更があっても書くが、それを読んだことにはしないので、続く編集は CONFLICT になる。GUI の終了の確認が見る印(enhanced_model_dirty)は、GUI の保存と同じく残す。テクスチャとトゥーンは新しい場所の隣から探すので、別フォルダーへ書くと欠ける。見つからないものを返し、MISSING_TEXTURES を警告する。書いた場所が読取り範囲の外なら、隣にあるかを確かめられないので、そのファイルを blocked に入れて TEXTURES_UNCHECKED を警告する。そのときは PMD 自体も、テクスチャの有無に関係なく blocked に入れて MODEL_OUT_OF_SIGHT を警告する。保存したプロジェクトをこの起動で開くと、モデルが見つからないか、プロジェクトのフォルダーにある同じ名前の別のファイルが開くため。場面の絵は元の場所のテクスチャのまま。罠: GUI の書き手は面の番号を [i0,0,i1,0,…] と前半だけ書くため、GUI で保存した PMD は面が壊れる。エージェント経路では面の番号を正しく書き(mds-doc/src/lib.rs の pmd_file)、GUI とは違うことを FACES_WHOLE で毎回知らせる。GUI の保存の結果は変えない。ほかの癖はそのまま残す: 英語の有無は常に 1、末尾の余分なデータは捨て、表情 0 番の座標で頂点を置き換える(開いているモデルも同じ値に変わる。pose_file.rs:142)。既存ファイルは拒否が既定。overwrite:true は同じセッションが作って以後変わっていないファイルにだけ効き、ほかは起動引数 --allow-overwrite も要る。親フォルダーの有無、書込み範囲、全出力名の衝突は始める前に調べ、一時ファイルから公開する。

| GUI の行 | 引数 |
|---|---|
| `menu:263` | path, model |

### `model.get`

モデル 1 体の状態(表示、IK、外部親、描画順、欠損)と、求めれば英名、トゥーン、表示枠を返す。読取り、いつでも、AC-10。

```
model.get(model?:Model, include?:[ik|outside_parents|english|toons|groups]=[ik,outside_parents], limit?:int[1..500]=100, cursor?:str)
→ {model:Model, name:str, name_en:str, path:str, format:pmd|pmx|null, missing:bool, bones:int, morphs:int, visible:bool, shadow:bool, additive:bool, edge_thickness:real, draw_index:int, calculate_index:int, last_frame:Frame, ik?:[IkSwitch], outside_parents?:[{bone:Bone|root, parent:OutsideParent}], english?:EnglishNames, toons?:[ToonFile], groups?:[{group:str, name:str, bones:int}], file_dirty:bool, next?:str}
```

注記: IK の一覧は ctl:443 の代わり(mds-app/src/ui/model_panel.rs:293)。outside_parents は、今どこかに付いているものだけ。付けられるのは "root" と、種別が移動か IK のボーン(mds-pose/src/model.rs:752、bone.list の outside_parent)。path は解決した絶対パスで、file.inspect に渡せる。model.save か GUI の保存の後は、同じ名前のファイルを探さずに書いた場所を返し、読取り範囲の外なら blocked にも入れる(mds-doc/src/lib.rs の saved_to)。範囲の外は file.inspect で読めない。english は mds-doc/src/pmd_edit.rs:69、モデル英名は PMM 側の値が正。file_dirty は、そのモデルのファイル側に、model.save で書かないと消える編集があることを示す(mds-doc/src/lib.rs の has_unsaved_file)。このセッションの保存でファイルの中身が場面と違うものになったときも付く。PMX は書けないので、編集すると付いたままになる。ik、outside_parents、english、toons は model.set、outside_parent.set、model.edit_file にそのまま渡せる形。groups の group は "#番号"。ファイル欠損時は missing:true で、IK 名などは返せる分だけ返す。limit は english の bones、morphs、groups と、表示枠の groups を合わせて数える。comment は最初の 1 回だけ、8,000 文字まで。切ったときは TRUNCATED を警告するので、model.edit_file に渡さない

| GUI の行 | 引数 |
|---|---|
| `ctl:443` | include=[ik] で一覧。以後は IkSwitch.bone / chain で直接指す |

### `model.load`

PMD か PMX を読み込み、モデルを 1 体足す。編集、停止中、AC-12。経路は「素材の読込み」。

```
model.load(path:ReadPath, as?:str)
→ {model:Model, name:str, format:pmd|pmx, bones:int, morphs:int, bodies:int, joints:int, missing_textures:[str], blocked:[str]}
```

注記: 空きスロット 0..254 の最小を使う(mds-doc/src/lib.rs LoadModel の分岐)。番号は削除後に再利用されるので返り値の model を使う。形式は先頭 3 バイト "Pmd" で決まり、拡張子は見ない(mds-doc/src/lib.rs:2414)。path は PMM にそのまま入るので実行側が絶対パスにする。GUI の副作用(読んだモデルの選択、カメラモードを抜ける、編集道具が選択に戻る)は元に戻す。エージェントの経路では物理の世界を作り直さず、足したモデルの剛体だけを加える(GUI は作り直す)。GPU の大きさ検査は GUI 接続時だけ行う(mds-app/src/ui/model_panel.rs:226 の prepare)。rfd を開く load_dialog は使わない。blocked は読込み範囲の外を指していて開かなかった参照。GUI の Undo では戻らず history.restore で戻す

| GUI の行 | 引数 |
|---|---|
| `drop:pmd` `drop:pmx` `ctl:435` | path |

### `model.delete`

モデルをキーごと削除し、それを親にしていたものを切り離す。編集、停止中、AC-12。経路は「設定と構成」。

```
model.delete(model:Model)
→ {deleted:Model, detached:{outside_parents:int, camera:bool, accessories:[Acc]}}
```

注記: 1 体だけでも model は必須(取り違え防止)。GUI の確認と同じ内容を返り値で示す。このモデルを親にする外部親とカメラは「なし」になり(地面ではない: mds-doc/src/delete_model.rs:59,72)、アクセサリは地面に戻る。キーの中の親も同じように書き換わる。描画順と計算順は詰まる。コマンドはカメラモードへ切り替えるので実行側が元のモードに戻す。GUI の Undo では戻らない。history.restore で戻す

| GUI の行 | 引数 |
|---|---|
| `ctl:437` | model |

### `model.set`

モデルの表示、IK、影、加算合成、エッジの太さを変える。編集、停止中、AC-17。経路は「キーか画面上の値」。

```
model.set(model?:Model, visible?:bool, ik?:[IkSwitch], shadow?:bool, additive?:bool, edge_thickness?:real, frame?:Frame)
→ {updated:[str], keys?:KeyCount, unregistered?:[str]}
```

注記: updated は値が変わった項目の名前で、IK は "ik:<ボーン>"。frame が効くのは visible と ik だけ。表示キーとして登録し、指定していない表示、IK、外部親はそのフレームでのキーの値を入れる(1 個のキーが全部を持つ: mds-doc/src/model.rs:321)。shadow、additive、edge_thickness はキーにならずすぐ全フレームに効く。これらだけを frame 付きで送ると誤り。frame を省いた visible と ik は次の seek で消えるので unregistered に入れる。全部の IK を切り替えるなら model.get の ik を全部渡す(GUI にも一括の切替はない)。edge_thickness はスライダー 0..2 で 0.01 刻み(mds-app/src/ui/view.rs:268)、打込み欄は負の値も 2 を超える値も通る(mds-app/src/ui/dialog.rs:1132、mds-doc/src/lib.rs の SetEdgeScale に検査なし)ので受けて、0..2 の外は OUT_OF_SLIDER で警告。shadow と additive は PMM に保存されるのに modified が立たない(mds-doc/src/lib.rs の marks_modified に SetModelFlag がない)ため実行側が立てる。表示キーは 1 モデル 1,000 個まで

| GUI の行 | 引数 |
|---|---|
| `dlg:IDD_EDGE_THICKNESS` `menu:253` | edge_thickness |
| `ctl:439` | visible |
| `ctl:440` | shadow |
| `ctl:441` | additive |
| `ctl:444` | ik[].enabled=true |
| `ctl:445` | ik[].enabled=false |

### `model.order`

モデルの描画順か計算順を、全モデルを並べた配列で決める。編集、停止中、AC-17。経路は「設定と構成」。

```
model.order(draw?:[Model], calculate?:[Model])
→ {draw:[Model], calculate:[Model]}
```

注記: 少なくとも一方が必須。各配列は全モデルをちょうど 1 回ずつ含む(mds-doc/src/order.rs:14)。先頭が先。描画順のコマンドはカメラモードへ切り替え、視点のずれと未登録のカメラ系の値を捨てる(mds-doc/src/lib.rs SetModelDrawOrder)ので、実行側が控えて戻す。calculate は外部親の評価順。「上」「下」ボタンの隣同士の入替えは、並べ替えた配列を渡して表す。どちらも modified が立たないので実行側が立てる。現在の順は返り値と model.get の draw_index、calculate_index(どちらも 0 が先頭)で読む。draw は PMM に入るが、このアプリはまだ読み込んだ順に描くので NOT_EFFECTIVE を警告する

| GUI の行 | 引数 |
|---|---|
| `dlg:IDD_MODEL_DRAW_ORDER` `menu:288` | draw |
| `dlg:IDD_MODEL_CALCULATE_ORDER` `menu:289` | calculate |

### `model.edit_file`

モデルファイル側の英名、トゥーン、剛体、ジョイントを変える。PMD だけ model.save で保存できる。編集、停止中、AC-17。経路は「設定と構成」。

```
model.edit_file(model?:Model, english?:EnglishNames, toons?:[ToonFile], bodies?:[BodyEdit], joints?:[JointEdit])
→ {counts:{english:int, toons:int, bodies_added:int, bodies_updated:int, bodies_deleted:int, joints_added:int, joints_updated:int, joints_deleted:int, joints_removed_with_body:int}, added:{bodies:[Body], joints:[Joint]}, saveable:bool}
```

注記: 少なくとも一つの項目が必須。counts は中身が変わったものだけを数え、今と同じ値なら 0 で changed:false。全項目を先に検査し、一つでも誤りなら何も変えない(現行は途中まで残る)。順序は、剛体の追加と更新(配列順)→ ジョイントの追加と更新(配列順)→ ジョイントの削除 → 剛体の削除。番号は最後まで呼出し前のもの。同じ呼出しで足したものは名前で指し、最後の番号は added で返す。同じ呼出しで消す剛体やジョイントを変えるのは、順番によらず誤り。足すか変えるジョイントが、消す剛体につながったままになるのも誤り。同じ呼出しで別の剛体へつなぎ替えたジョイントは、元の剛体を消しても残る。剛体を消すと、つながるジョイントも消えて残りの番号が詰まる(mds-app/src/ui/dialog.rs:3147 の 706)ので、次の呼出しの前に physics.get で読み直す。追加の初期値は剛体が BODY_n、bone=#0、球、半径 2、質量 1、減衰 0.5 / 0.5、反発 0、摩擦 0.5、group=1、mode=bone、no_collide_groups=[]\(同 new_body)、ジョイントは JOINT_n、body_a と body_b が #0、残りは全部 0(同 new_joint)。剛体が 1 個もなければジョイントは足せない。大きさは 0.1 以上(同 read_clamped)、y 角度制限は -90 と 90 を含まない(同 read_y_limit)。GUI は範囲外を 0.1 や ±80 に黙って直すが、ここでは BAD_ARGS。質量は Enter では 0.1 以上に直るが OK では直らない(同 read_body_box)ので 0 以上を受ける。no_collide_groups は画面の数字の並びそのもの。物理では mask のビットが立つと衝突する(mds-physics/src/lib.rs:245、mds-bullet-core/src/character.rs:155)ので、内部は !ビット。position は PMD も PMX もボーン相対で、bone=null のときはボーン #0 が基準(mds-doc/src/pmd_edit.rs:114)。bone を変えても position の数値は変わらない。英名: 日本語名は変えられない。モーフ #0 は PMD も PMX も変更不可、PMX では表示枠にモーフが 1 個もないとモーフ英名を変えられない(同 set_english_name)。固定の表示枠(PMX は先頭の 2 枠)も変更不可。長さを超えた文字と Shift-JIS にない文字は、GUI では切れるか ? になるが、ここでは BAD_ARGS。今の値と同じなら調べずに残すので、PMX の長い英名も、読んだまま渡せる。PMM と同じモデル英名が長さか文字で入らなければ、ファイルの英名と違っていても残す。モデル英名だけは PMM にも入る。トゥーンは PMD だけで、既定名以外はモデルの隣にある必要がある(mds-app/src/ui/dialog.rs:2625)。GUI は見つかった分だけ書くが、ここでは全部をやめる。既定名に戻す null は GUI のコマンドが読み飛ばすので、別の入口(mds-doc/src/retarget.rs の set_toons)で書く。PMX の toons は UNSUPPORTED_FILE。トゥーンの見え方はメッシュの作り直しまで変わらないので実行側が作り直す。形を変えて使う大きさの数が増え、前の値が 0.1 未満なら size も要る。PMX: GUI の「モデル拡張」メニューは PMD だけ有効(mds-app/src/ui/help.rs の can_enhance)だが、ダイアログとコマンドは PMX も扱う。変更はこのセッションだけで保存手段がない(saveable:false)。PMX で行を消すときは EditState.physics_sources を渡さないと、英名とジョイントの種類が別の行に付く。PMD の剛体番号は現行コマンドが検査しないので実行側で検査する。enhanced_model_dirty を立てる。GUI の物理ダイアログが開いている間(physics_scratch が Some)は UI_BUSY。物理世界を作り直す。GUI の Undo では戻らない

| GUI の行 | 引数 |
|---|---|
| `menu:259` `dlg:IDD_ENGLISH_NAMES` | english |
| `menu:261` `dlg:IDD_TOON_TEXTURE` | toons |
| `menu:262` `dlg:IDD_PHYSICS_MODEL` | bodies / joints |
| `mouse:record-drag` | bodies[].position / rotation_deg / size(Shift+移動)、joints[].position / rotation_deg |

### `model.reload_textures`

全モデルと全アクセサリのテクスチャをファイルから読み直す。編集、いつでも、AC-17。経路は「実行」、単独。

```
model.reload_textures()
→ {reloaded:int, failed:[{file:str, reason:str}], missing:[str], blocked?:[str]}
```

注記: 対象は常に全部(mds-app/src/scene.rs:229)。文書は変わらない。復号できないファイルはそのテクスチャが空になり、GUI は最初の 1 件だけ表示するが、ここでは全部返す。見つからないファイルは現行では報告されないので missing を足す。reloaded は絵の読めたファイルの数(モデルごとに数える)。failed と missing は 100 件までで、超えると TRUNCATED。範囲外で読まなかったものは blocked。録画中は RECORDING

| GUI の行 | 引数 |
|---|---|
| `menu:278` | (引数なし) |

### `outside_parent.set`

1 本のボーンを、指定フレームから他モデルのボーンか地面に追従させる(外部親)。編集、停止中、AC-15。経路は「キー」。

```
outside_parent.set(model?:Model, bone:Bone|root, parent:OutsideParent, frame:Frame, write?:both|link|pose)
→ {bone:Bone|root, parent:OutsideParent, frame:Frame, keys:{display:int, bone:int}, relative:{position:Vec3, rotation_deg:Vec3}|null}
```

注記: frame は必須。登録しない設定が GUI にもコマンドにもない。write は 2 つのボタンに対応する: link=「外親登録」(表示キー。mds-doc/src/outside_parent.rs:119)、pose=「ﾌﾚｰﾑ登録」(見た目の位置を保つ相対姿勢をボーンキーに登録。同 :33)、both=pose の後に link。省略時は both、bone="root" だけは link で、both か pose を渡すと誤り(root に pose は使えない: mds-app/src/ui/dialog.rs op_body)。"root" は画面の「ルート」で、root という名前のボーンは "#12" の形で指す。bone は "root" か、種別が移動か IK のボーンだけ(mds-pose/src/model.rs:752)。親のボーンは種別 7 と 9 以外(mds-app/src/ui/bone_panel.rs:205)。コマンドはどちらも検査しないので実行側で検査する。RegisterOutsideParents は全ボーン分の記録を求めるため、そのフレームのキーの値を読んで 1 件だけ差し替える。表示と IK も同じキーに入るので、同様にキーの値を使う。複数のボーンをまとめて変えるなら、同じ frame で操作を並べる(GUI の「外親登録」1 回と同じキーになる)。relative は画面の自動計算欄で、書かずに見るには edit の dry_run を使う。pose は、予備の場面でそのフレームの姿勢を求めて計算する。計算順が後のモデルに付いているものは、画面では前のパスの行列を読むので、行列が動かなくなるまで姿勢を求め直す(mds-doc/src/panel.rs posed_scene)。物理は計算しないので、親か子が物理で動くボーンかその下にあるときは `DEPENDS_ON_PHYSICS` で警告する。上へたどるときは、そのフレームの外部親（ほかのモデルのもの、root のものも）を通り、付け替える前の親も、外した後に付くものも見る。relative は write が link でも返す。ボーンのキーの曲線は、「自動補間」を入れたボタンと同じ。親が自分自身のモデルでも GUI は許す。relative は root では null。剛体付きで物理 ON のボーンは、現行の登録が相対姿勢ではなく物理の姿勢をキーに入れる(mds-edit/src/register.rs の bone_pose)ので、実行側は計算した値を直接書く。解除は parent:null。見た目を保って解除するなら write は both のまま。ただし、ファイル上の親がないボーン（全ての親や、PMD のセンター）は、外すと root の外部親に付く。relative は画面と同じ式で、root の外部親を含まないので、root がボーンに付いていると位置がずれ、`ROOT_PARENT_LEFT_OUT` で警告する。その場に残すなら parent:"ground"、root と一緒に動かすなら root と同じ付け先を渡す

| GUI の行 | 引数 |
|---|---|
| `dlg:IDD_OUTSIDE_PARENT` `ctl:442` | bone, parent, frame, write=link(外親登録) / pose(ﾌﾚｰﾑ登録) |

### `motion.save`

モデルのキー、またはカメラ・照明・影のキーを VMD に書く。書出し、停止中、AC-20。

```
motion.save(path:WritePath, content:model|camera, model?:Model, select?:Select, overwrite?:bool=false)
→ {written:[WritePath], keys:{bone:int, morph:int, display:int, camera:int, light:int, shadow:int}, first_frame:Frame, last_frame:Frame, truncated_names:[str], skipped_tracks:[Track], warnings:[Warning]}
```

注記: mds-doc/src/vmd_save.rs:42。拡張子がなければ .vmd。一つの VMD にはモデルかカメラ側のどちらかしか入らない。GUI はモードで決めるので content を必須にした。select の省略時は content の全キー。model は content:"model" のときだけ受ける。"selected" は画面で印を付けたキー。content と違う種類の系列は BAD_ARGS、accessory と gravity は VMD に入らず BAD_ARGS。罠: フレームは選んだキーの最小フレームが 0 になるようずれる。select.from ではなく実際に見つかった最小で、元の位置は first_frame に返す。該当するキーがなければ NOT_FOUND(現行の関数は空の VMD を正常に返す)。骨とモーフの名前は CP932 の 15 バイトで切れ、同じ名前になることがあるので truncated_names で警告する。truncated_names は骨とモーフの系列を画面と同じ書き方で返し、NAMES_CUT を警告する。skipped_tracks は、選んだ系列のうち範囲にキーがなかったもの。どちらも 20 件までで、超えると TRUNCATED で全部の件数を返す。キーの印は複製した文書に付けるので、画面の印は変わらない。既存ファイルは拒否が既定。overwrite:true は同じセッションが作って以後変わっていないファイルにだけ効き、ほかは起動引数 --allow-overwrite も要る。親フォルダーの有無、書込み範囲、全出力名の衝突は始める前に調べ、一時ファイルから公開する。

| GUI の行 | 引数 |
|---|---|
| `menu:210` | path, content, model, select="selected" |

### `motion.load`

VMD をモデルかカメラに読み込み、キーを足す。編集、停止中、AC-12。経路は「素材の読込み」。

```
motion.load(path:ReadPath, model?:Model|camera, at_frame?:Frame=0, allow_name_mismatch?:bool=false)
→ {target:Model|camera, keys:{bone:int, morph:int, display:int, camera:int, light:int, shadow:int}, unmatched_bones:[str], unmatched_morphs:[str], first_frame:Frame, last_frame:Frame}
```

注記: model を省くと、カメラ用の VMD(モデル名が「カメラ・照明」)なら camera、それ以外はモデルが 1 体のときそのモデル。camera にモデル用の VMD を渡すと、GUI は名前を確かめず、中のカメラ・照明・影だけを読む(0 件でも成功)。ここでは 0 件なら NOT_FOUND。モデルに読んで、名前の合うキーも表示キーもないときも同じ。モデルにカメラ用を渡すと誤り(mds-doc/src/lib.rs:1254)。別モデル用の VMD は NEEDS_CONFIRMATION で、allow_name_mismatch:true で通す。GUI の比較は 30〜50 バイト目を読むが旧形式 VMD の名前は 10 バイトなので、Vmd で読んだ名前で比べる。at_frame はずらす量で、省略時の 0 はファイルのまま。GUI で現在フレームに読んだ結果と同じにするなら、そのフレームを渡す。ずらした後に Frame の上限を超えるキーがあれば LIMIT。GUI のモデル側は現在フレームを足す(mds-doc/src/model.rs:566)が、カメラ側は足さない(mds-doc/src/global.rs:673)ので camera で 0 以外は誤り。同じフレームのキーは置き換え、他は残る。名前は 15 バイトで照合する。カメラの読込みはカメラの親を「なし」にする。カメラ付き VMD をモデルに読むと、IK 区間の位置がずれて表示キーが壊れうる(mds-doc/src/model.rs の vmd_ik の注記)ので警告し、keys.display はファイルの数ではなく、実際に登録した数を返す。読み違えたフレームが 0〜9999999 の外になるときは、at_frame を変えても直らないので UNSUPPORTED_FILE(path)で断る。keys は、名前の合ったキーを系列とフレームの組で数えた数。非有限のモーフ値は 0 になる。読み込むボーン、カメラ、照明、セルフ影のキーに非有限の値があれば UNSUPPORTED_FILE で断る(GUI はそのまま読み、姿勢や表示が壊れる)。GUI と同じ登録を使う。系列ごとにフレームの索引を持ってまとめて登録するので、20 万キーでも 1 秒かからない。

| GUI の行 | 引数 |
|---|---|
| `menu:209` `drop:vmd` | path, model(カメラモードなら "camera"), at_frame=GUI の現在フレーム |

### `bone.list`

ボーンの一覧(番号、名前、親、できる操作)を返す。読取り、いつでも、AC-10。

```
bone.list(model?:Model, names?:[str], only?:edited|keyed|movable|ik|physics|outside_parent, detail?:bool=false, limit?:int[1..500]=100, cursor?:str)
→ {model:Model, bones:[{index:int, name:str, track:Track, name_en?:str, pmm_name?:str, parent:int|null, movable:bool, ik:bool, physics:bool, visible:bool, group:str|null, rest_position?:Vec3, fixed_axis?:Vec3, local_axes?:[Vec3], append?:{bone:Bone, ratio:real, rotation:bool, translation:bool}, outside_parent?:bool, can_be_parent?:bool}], total:int, next?:str}
```

注記: names は * を使える。PMM 側の名前は 19 バイトで切れるので、違うときだけ pmm_name を付ける。track はそのまま keys.get などの tracks に渡せる形で、同名があるとき、名前が @ や # で始まるか * を含むとき、名前が空か root のときは "bone:#番号" になる。edited は現在値が現在フレームのキーの評価値と 0.0001 より違うボーンで、`@unregistered` と同じ(bone_pose.flags[1] はフレームを移っても残るので使わない)、physics は計算対象の剛体が付くボーン(mds-pose/src/model.rs:365)。構造は mds-app/src/ui/viewport.rs:281 の rig と同じ元から読むが、選択中以外のモデルも読む。rest_position 以降は detail:true のときだけ。outside_parent は外部親を受けられるボーン(種別が移動か IK)、can_be_parent は外部親やカメラの親に選べるボーン(種別 7 と 9 以外: mds-app/src/ui/bone_panel.rs:205)。姿勢の値は pose.get

### `pose.save`

ボーンの姿勢を VPD に書く。書出し、停止中、AC-15。

```
pose.save(path:WritePath, model?:Model, bones?:[Bone]|selected, frame?:Frame, overwrite?:bool=false)
→ {written:[WritePath], bones:int, frame:Frame, from_physics:[Bone]}
```

注記: Document::save_pose(mds-doc/src/lib.rs:1203)と pose_file.rs:82。拡張子がなければ .vpd。bones の省略時は全ボーン、"selected" は GUI と同じく選択中だけ。空なら NOT_FOUND。frame は書き出す姿勢を選ぶだけで、キーは登録しない。省略時は今の姿勢で、登録していない変更も入る。frame を渡すと写しの上でそのフレームへ移り、物理を静定させて書く。物理で動くボーンは、物理モードが 2 以上だとシミュレーション結果を書く(pose_file.rs:96)。frame を省いたときは、画面で最後に求めた物理の姿勢を書く。モーフは VPD に入らない。値は VPD の形式のまま(四元数と MMD 単位)。選択は変えない。from_physics は、物理の姿勢を書いたボーン。既存ファイルは拒否が既定。overwrite:true は同じセッションが作って以後変わっていないファイルにだけ効き、ほかは起動引数 --allow-overwrite も要る。親フォルダーの有無、書込み範囲、全出力名の衝突は始める前に調べ、一時ファイルから公開する。

| GUI の行 | 引数 |
|---|---|
| `menu:203` | path, model, bones="selected" |

### `pose.get`

ボーンの姿勢を返す。既定は初期姿勢と違うボーンだけ。読取り、いつでも、AC-10。

```
pose.get(source:edited|keyed|displayed, model?:Model, bones?:[Bone]|changed|all=changed, frame?:Frame, world?:bool=false, limit?:int[1..500]=100, cursor?:str)
→ {model:Model, source:edited|keyed|displayed, frame:Frame, poses:[{bone:Bone, index:int, position:Vec3, rotation_deg:Vec3, rotation_quat:Quat, unregistered?:bool, world_position?:Vec3}], stale?:bool, total:int, next?:str}
```

注記: edited=編集中の値、keyed=frame のキーから求めた値(frame 必須。状態は変えない: mds-scene/src/frame.rs:519)、displayed=IK、付与、物理を含む画面の姿勢。frame は keyed 以外では誤り。displayed は seek 直後に古いことがあり、その場合 stale:true(読取りのために物理を進めない)。後の順番のモデルや物理後変形のボーンに付いたモデルも、開いた直後と編集の直後から付いた位置にある(画面はもう 1 回の更新で追い付く)。再生中と、先頭から進める描画と録画の途中では、画面と同じく 1 フレーム遅れて付いていく。world は displayed だけ。返した行を pose.set に戻すときは rotation_deg と rotation_quat の片方だけを残す。position は回転専用のボーンでも 0 とは限らない(編集も登録もでき、画面にも効く)。画面の数値欄は通常 edited だが、トレースモード(mode=trace)の剛体付きボーンでは物理の姿勢(mds-doc/src/lib.rs の selected_bone_readout)で、これは displayed に当たる

### `pose.set`

ボーンの位置と角度を数値で決める。複数ボーンを一度に送れる。編集、停止中、AC-15。経路は「キーか画面上の値」。

```
pose.set(bones:[BonePose], model?:Model, frame?:Frame)
→ {bones:int, keys?:KeyCount, unregistered?:[Bone]}
```

注記: 指定しない成分と null の軸は元の値を保つ。元の値は、frame があればそのフレームのキーの値、なければ編集中の値。回転の一部の軸だけを渡すと、残りの軸は元の回転を度に直した値を使い、四元数を作り直す(mds-app/src/ui/dialog.rs:1356 の apply_bone_fields。角度の換算は :1267,:1291)。回転を何も渡さなければ四元数は 1 ビットも変わらない。同じボーンを 2 回書くと誤り。position はどのボーンにも効く: 画面の欄と「登録」ボタンは移動できないボーンの位置も受けてキーに入れ(mds-edit/src/register.rs の bone_pose)、姿勢の計算も使う(mds-pose/src/pose.rs の finish_local)。罠: 貼付けと VMD 用の書き手 register_bone_key は、種別が 2 を超えるボーンの位置を捨て(同 :282)、捩れ軸が固定のボーンの回転を軸へ投影する(同 :252)。「登録」ボタンはどちらもしない。GUI と同じにするには、frame を渡したときも「登録」ボタンと同じ値を書き、移動できないボーンの 0 以外の位置は警告に留める。rotation_quat は長さ 1±0.001 ならそのまま使い、外れていれば正規化し、0 に近ければ誤り。画面に出ている角度と同じ値を渡した軸は、触っていない欄と同じ扱い。位置も四元数も今と同じボーンは変更に数えない(GUI は編集済みの印を付ける)。ほかの姿勢の操作も同じ。物理で動くボーン(剛体あり、物理 ON)は、値を登録しても画面では物理が勝つので `PHYSICS_WINS` で警告する。「登録」ボタンのコマンドは物理の姿勢を書くので使わず、渡した値をキーに直接書く。物理を切るのは keys.physics。全件を検査してから書く。bones は書いたボーンの数。keys の replaced は、値が変わったキーだけを数える。補間は新規キーが linear、既存キーは保つ。曲線も決めるなら keys.set、画面の自動補間で登録するなら frame を省いて keys.register。画面のカメラ欄(ctl:537〜542、544〜549)は、モデルモードでは選択ボーンのこの値を変える(mds-app/src/ui/camera_panel.rs:239,265)。物理モードが trace のとき、その欄だけは残りの軸を物理の姿勢から取る(mds-doc/src/lib.rs BoneReadoutEdit)

| GUI の行 | 引数 |
|---|---|
| `dlg:IDD_BONE_NUMERIC_INPUT` | bones[].position, bones[].rotation_deg |
| `mouse:bone-drag` | bones[].position / rotation_deg / rotation_quat(ドラッグ後の値。相対量で送るなら pose.transform) |
| `menu:300` | bones[].position, bones[].rotation_deg(モデルモード。カメラモードは camera.set) |
| `ctl:537` | bones[].position=[0,null,null]\(モデルモード。カメラモードは camera.set) |
| `ctl:538` | bones[].position=[null,0,null]\(モデルモード。カメラモードは camera.set) |
| `ctl:539` | bones[].position=[null,null,0]\(モデルモード。カメラモードは camera.set) |
| `ctl:540` | bones[].rotation_deg=[0,null,null]\(モデルモード。カメラモードは camera.set) |
| `ctl:541` | bones[].rotation_deg=[null,0,null]\(モデルモード。カメラモードは camera.set) |
| `ctl:542` | bones[].rotation_deg=[null,null,0]\(モデルモード。カメラモードは camera.set) |
| `ctl:544` | bones[].position=[値,null,null]\(モデルモード。カメラモードは camera.set) |
| `ctl:545` | bones[].position=[null,値,null]\(モデルモード。カメラモードは camera.set) |
| `ctl:546` | bones[].position=[null,null,値]\(モデルモード。カメラモードは camera.set) |
| `ctl:547` | bones[].rotation_deg=[値,null,null]\(モデルモード。カメラモードは camera.set) |
| `ctl:548` | bones[].rotation_deg=[null,値,null]\(モデルモード。カメラモードは camera.set) |
| `ctl:549` | bones[].rotation_deg=[null,null,値]\(モデルモード。カメラモードは camera.set) |
| `ctl:537` | bones=[{bone, position}]\(X を 0 に、残りの軸は pose.get の値。モデルモードの選択ボーン) |
| `ctl:540` | bones=[{bone, rotation_deg}]\(X を 0 に、残りの軸は pose.get の値。モデルモードの選択ボーン) |
| `ctl:544` | bones=[{bone, position}]\(X を v に、残りの軸は pose.get の値。モデルモードの選択ボーン) |
| `ctl:547` | bones=[{bone, rotation_deg}]\(X を v に、残りの軸は pose.get の値。モデルモードの選択ボーン) |
| `ctl:538` | bones=[{bone, position}]\(Y を 0 に、残りの軸は pose.get の値。モデルモードの選択ボーン) |
| `ctl:541` | bones=[{bone, rotation_deg}]\(Y を 0 に、残りの軸は pose.get の値。モデルモードの選択ボーン) |
| `ctl:545` | bones=[{bone, position}]\(Y を v に、残りの軸は pose.get の値。モデルモードの選択ボーン) |
| `ctl:548` | bones=[{bone, rotation_deg}]\(Y を v に、残りの軸は pose.get の値。モデルモードの選択ボーン) |
| `ctl:539` | bones=[{bone, position}]\(Z を 0 に、残りの軸は pose.get の値。モデルモードの選択ボーン) |
| `ctl:542` | bones=[{bone, rotation_deg}]\(Z を 0 に、残りの軸は pose.get の値。モデルモードの選択ボーン) |
| `ctl:546` | bones=[{bone, position}]\(Z を v に、残りの軸は pose.get の値。モデルモードの選択ボーン) |
| `ctl:549` | bones=[{bone, rotation_deg}]\(Z を v に、残りの軸は pose.get の値。モデルモードの選択ボーン) |

### `pose.transform`

ボーンを今の姿勢から相対的に回すか動かす。画面のハンドルの代わり。編集、停止中、AC-15。経路は「キーか画面上の値」。

```
pose.transform(bones:[Bone], rotate?:Rotation, move?:Translation, pivot?:Bone, model?:Model, frame?:Frame)
→ {poses:[BonePose], skipped:[{bone:Bone, reason:not_move_or_ik|parent_in_bones}], keys?:KeyCount, unregistered?:[Bone]}
```

注記: rotate か move のどちらか一方。pivot は GUI の「選択ボーン」に当たり、bones に含まれるものだけ。rotate は pivot(既定は bones の先頭)が種別に関係なく必ず回り、残りのうち移動か IK 種別で、直接の親が bones にないものが pivot を中心に回って移動する(mds-app/src/ui/viewport.rs:665,342)。それ以外は黙って飛ばされるので skipped で返す。move も同じ条件のボーンだけが動く(同 :814)。local の軸は PMX のローカル軸、なければ腕・ひじ・手首・指はボーンの向き、ほかは単位軸(同 :602)で、pivot の軸を全体に使う。捩れ軸固定のボーンは axis を無視する。画面のドラッグは 1 px が約 0.57 度(0.01 rad)と 0.05 単位で、Shift と Ctrl は刻みだけを変える。ローカル軸の回転に座標系の切替(ローカル / グローバル)は効かず、常に local(同 mode 4〜6)。視点の移動と回転はカメラの傾き(Z 角)を見ないので、GUI と同じ結果には view_deg の Z を 0 にする。視点の軸は隠れた現在のカメラではなく view_deg で渡す。GUI の画面 X 軸回転は cos(縦角) を使う癖があり(同 rotate の mode 2)、縦角と横角の絶対値が違うと軸の長さが 1 でなくなり、横に回した画面では軸の奥行きの符号も逆になる。ここでは正しい単位軸を使うので、GUI と一致するのは縦角も横角も 0 のとき。view_deg の Z は画面を傾けた分だけ軸も回す。角度は rotation_deg の同じ軸が増える向きが正で、捩れ軸固定のボーンではその軸まわりの右ねじが正。使う軸の長さがモデルで 0 なら BAD_ARGS(GUI は、回転にならない四元数を入れる)。行列は予備の場面で求める。物理は計算せず、frame を渡すと物理で動く前の姿勢、省くと画面で物理が最後に動かした姿勢を使う(物理で動くボーンか、外部親も含めてその下なら `DEPENDS_ON_PHYSICS` で警告する)。poses は変えた後の姿勢で、先頭 100 件まで。相対操作なので再送すると 2 回効く。再送してよい形にしたいなら pose.set

| GUI の行 | 引数 |
|---|---|
| `mouse:tool-rotate-gizmo-x` | rotate={axis:y, space:view}(横のハンドルは画面の縦軸まわり) |
| `mouse:tool-rotate-gizmo-y` | rotate={axis:x, space:view}(縦のハンドルは画面の横軸まわり) |
| `mouse:tool-rotate-gizmo-ring` | rotate={axis:z, space:view} |
| `mouse:tool-move-gizmo-horizontal` | move={delta:[x,0,0], space:view} |
| `mouse:tool-move-gizmo-vertical` | move={delta:[0,y,0], space:view} |
| `mouse:tool-move-gizmo-plane` | move={delta:[x,y,0], space:view} |
| `mouse:tool-model-local-rotate-x` | rotate={axis:x, space:local}(物理ダイアログ中は model.edit_file の bodies / joints の rotation_deg[0]) |
| `mouse:tool-model-local-rotate-y` | rotate={axis:y, space:local}(物理ダイアログ中は model.edit_file の bodies / joints の rotation_deg[1]) |
| `mouse:tool-model-local-rotate-z` | rotate={axis:z, space:local}(物理ダイアログ中は model.edit_file の bodies / joints の rotation_deg[2]) |
| `mouse:tool-model-local-translate-x` | move={delta:[x,0,0], space:local\|global}(物理ダイアログ中は model.edit_file の bodies / joints の position[0]、Shift で bodies の size[0]) |
| `mouse:tool-model-local-translate-y` | move={delta:[0,y,0], space:local\|global}(物理ダイアログ中は model.edit_file の bodies / joints の position[1]、Shift で bodies の size[1]) |
| `mouse:tool-model-local-translate-z` | move={delta:[0,0,z], space:local\|global}(物理ダイアログ中は model.edit_file の bodies / joints の position[2]、Shift で bodies の size[2]) |

### `pose.reset`

ボーンの姿勢を初期化する。角度だけを 0 にすることもできる。編集、停止中、AC-15。経路は「キーか画面上の値」。

```
pose.reset(bones:[Bone]|all, what?:pose|rotation=pose, model?:Model, frame?:Frame)
→ {bones:int, keys?:KeyCount, unregistered?:[Bone]}
```

注記: what=pose は「初期化」ボタン(mds-doc/src/panel.rs:181): 親のあるボーンは位置も角度も 0。ボーン #0 は Y と角度だけが 0 になり X と Z は残る。親のない他のボーンは #0 に付いた位置と角度になり、結果が直前の角度に依存するので 1 回目と 2 回目で変わりうる。完全な 0 が要るなら pose.set。ボーン #0 は変わっても編集済みの印が付かない(同 :209)ので、unregistered はキーの値との比較で決める。frame を渡すと、挙げたボーン全部をそのフレームに登録する。what=rotation は menu:302 で、位置を残して角度だけ 0。物理は初期化しない(physics.reset)

| GUI の行 | 引数 |
|---|---|
| `menu:302` | what=rotation(モデルモード。カメラモードは camera.set) |
| `ctl:495` | bones, what=pose |

### `pose.copy`

姿勢を別のフレーム、別のモデル、左右反対側へ写す。クリップボードは使わない。編集、停止中、AC-15。経路は「キーか画面上の値」。

```
pose.copy(bones:[Bone]|all, model?:Model, from_frame?:Frame, to_model?:Model, mirror?:bool=false, frame?:Frame)
→ {copied:int, unmatched:[str], mirrored_onto_itself:[Bone], keys?:KeyCount, unregistered?:[Bone]}
```

注記: model と from_frame が写し元(from_frame を省くと編集中の値)、to_model(既定は model)と frame が写し先。同じモデルでは同じ番号のボーンへ、別のモデルでは同じ名前の最初の 1 本へ写す(GUI は同じモデルでも名前で引き、同名は後のものが残る: mds-doc/src/panel.rs:327)。mirror は「左」と「右」を入れ替えた名前へ写し、位置 X と、内部の回転 Y、Z を反転する(画面の角度でも Y と Z が反転)。相手は「左」「右」より後ろの文字だけで探し、最初に合う 1 本を使う(同 :630)ので、前に付く文字が違うボーンに当たることがある。写し元の名前が to_model になければ、反対側があっても unmatched。左右のないボーンは自分自身へ反転して写す。反対側が見つからない場合も自分自身に写る。GUI のコピー内容は変えない。写し元の 2 本以上が同じボーンに当たれば、先のものを写し、後のものは unmatched に入れる。unmatched は写し元の名前で、同名が複数なら "#12" の形。写す値は編集中(または from_frame のキー)のローカル姿勢で、物理の揺れは含まない

| GUI の行 | 引数 |
|---|---|
| `ctl:496` | bones, model, from_frame(写し元) |
| `ctl:497` | to_model, frame(写し先), mirror=false |
| `ctl:498` | mirror=true |

### `pose.load`

VPD の姿勢をモデルに当てる。編集、停止中、AC-15。経路は「キーか画面上の値」。

```
pose.load(path:ReadPath, model?:Model, frame?:Frame)
→ {matched:int, unmatched_bones:[str], file_model_name:str, keys?:KeyCount, unregistered?:[Bone]}
```

注記: 同名のボーンすべてに当てる(mds-doc/src/pose_file.rs:26)。VPD にないボーンはそのまま。matched は VPD の行のうち、同名のボーンがあった数。捩れ軸固定のボーンも、ファイルの回転をそのまま使う。画面は角度を縮める(同 :59)。ファイルのモデル名が違っても GUI は確認しない。画面がカメラモードでも読み込む(GUI は何もしない)。数でない値があれば UNSUPPORTED_FILE。剛体の付いたボーンは、VPD に書かれた値をそのままキーにする。GUI は物理の計算結果を登録するため、待ち時間で値が変わる。

| GUI の行 | 引数 |
|---|---|
| `menu:202` `drop:vpd` | path |

### `morph.list`

モーフの一覧(番号、名前、区分、現在値)を返す。読取り、いつでも、AC-10。

```
morph.list(model?:Model, names?:[str], category?:eyebrow|eye|lip|other, nonzero?:bool=false, limit?:int[1..500]=100, cursor?:str)
→ {model:Model, morphs:[{index:int, name:str, track:Track, name_en?:str, category:base|eyebrow|eye|lip|other, kind:group|vertex|bone|uv|extra_uv|material|flip|impulse, value:real, keyed:bool}], total:int, next?:str}
```

注記: category は画面の 4 区分(パネル 1..4: mds-app/src/ui/morph_panel.rs:82)。0 は base で、PMD の #0 はどの区分にも出ず編集できない。track の形は bone.list と同じ。kind は PMX の種類で PMD は vertex。uv は種類 3、extra_uv は 4〜7。GUI のリップ関係のメニューは category ではなく kind を見る(morph.shift_lips を参照)

### `morph.set`

モーフの値を決める。全部を 0 に戻してから決めることもできる。編集、停止中、AC-15。経路は「キーか画面上の値」。

```
morph.set(values:[MorphWeight], reset_others?:bool=false, model?:Model, frame?:Frame)
→ {morphs:int, keys?:KeyCount, unregistered?:[Morph]}
```

注記: reset_others:true は、書いていない全モーフを 0 にする。values:[] と合わせると「全ての表情リセット」(mds-ops/src/facial.rs:159)。frame を渡すと、書いたモーフと 0 にしたモーフを登録する。reset_others なしの values:[] は誤り。PMD の #0 は土台なので誤り(スライダーは無視し、キーにもならない: mds-app/src/ui/morph_panel.rs:125。打込み欄 :135 には同じ検査がないが、#0 は画面のどの一覧にも出ない)。範囲外の値は打込み欄と同じく受け(同 :135)、`OUT_OF_SLIDER` で警告する。同じモーフを 2 回書くと誤り。GUI の履歴には入らない。モーフキーは 1 モデル 20,000 個まで。画面の一覧は同名のモーフの最初の 1 個しか選べない(同 :107)が、ここでは "#12" で残りも指せる

| GUI の行 | 引数 |
|---|---|
| `menu:230` | values=[], reset_others=true |
| `ctl:505` | values[].morph(区分「まゆ」のもの), values[].value(スライダーの 0..100 を 100 で割った値) |
| `ctl:506` | values[].morph(区分「まゆ」のもの), values[].value(打込み欄と同じ値) |
| `ctl:510` | values[].morph(区分「目」のもの), values[].value(スライダーの 0..100 を 100 で割った値) |
| `ctl:511` | values[].morph(区分「目」のもの), values[].value(打込み欄と同じ値) |
| `ctl:515` | values[].morph(区分「口」のもの), values[].value(スライダーの 0..100 を 100 で割った値) |
| `ctl:516` | values[].morph(区分「口」のもの), values[].value(打込み欄と同じ値) |
| `ctl:520` | values[].morph(区分「その他」のもの), values[].value(スライダーの 0..100 を 100 で割った値) |
| `ctl:521` | values[].morph(区分「その他」のもの), values[].value(打込み欄と同じ値) |

### `morph.blink`

「まばたき」モーフに乱数でまばたきのキーを登録する。編集、停止中、AC-15。経路は「キー」。

```
morph.blink(from:Frame, to:Frame, seed?:int[0..4294967295], model?:Model)
→ {blinks:int, added:int, replaced:int, first_frame:Frame|null, last_frame:Frame|null, seed:int|null}
```

注記: from < to が必要(GUI は 0 回で成功)。名前が正確に「まばたき」のモーフがなければ NOT_FOUND(mds-ops/src/blink.rs:43)。1 回は 0、+2 で 1、+3 で 1、+6 で 0 の 4 キー。最後の 1 回は to を越えることがある(最大でおよそ +235)。seed を渡すと乱数を seed、間隔の状態を 0 にするので同じ結果になる。省くと文書の乱数の続き(GUI と同じ)で毎回変わり、再現できないので seed:null を返す。再現したいなら渡す。seed:1 は起動直後の GUI の 1 回目と同じ列(乱数の初期値 1、間隔 0: mds-ops/src/blink.rs の MsvcRand)。既存のまばたきキーは消さない。GUI は現在値を 0 にするが、ここでは画面の値はキーに従う。最後のキーが Frame の上限を超えるなら LIMIT。seed を渡した後も、GUI の乱数の続きは変わらない。1 回も入らなければ first_frame と last_frame は null。乱数の状態は重力のノイズと別(mds-doc/src/lib.rs EditState.rand)

| GUI の行 | 引数 |
|---|---|
| `menu:227` `dlg:IDD_REGISTER_BLINKING` | from, to |

### `morph.lip_sync`

VSQ の歌詞から口の形のキーを登録する。編集、停止中、AC-15。経路は「キー」。

```
morph.lip_sync(path:ReadPath, model?:Model)
→ {added:int, replaced:int, by_morph:{あ:int, い:int, う:int, お:int}, dropped:int, last_frame:Frame|null, log:str, log_truncated:bool}
```

注記: 使うモーフは「あ」「い」「う」「お」の 4 つで「え」はない(mds-vsq/src/lib.rs:45)。一つでもなければ NOT_FOUND。SysEx を含む VSQ と解析できない VSQ は UNSUPPORTED_FILE。位置は VSQ の時刻どおりで、ずらすなら morph.shift_lips。GUI は VSQ の隣に .txt を書くが、edit は書かずに log で返す(長ければ 8,000 文字で切る)。GUI は現在フレームを曲の終わりへ動かしキーの印を消すが、ここではどちらも変えない。同じフレームに 2 回出る値は、GUI と同じく最後のものが残り、by_morph はその後のキーの数。時刻 0 の音符はフレーム -2 が符号なしの 4294967294 として登録される(mds-doc/src/lip_sync.rs:17)ため、負のフレームは登録せず dropped に数える

| GUI の行 | 引数 |
|---|---|
| `menu:224` `drop:vsq` | path |

### `morph.shift_lips`

口のモーフのキー全部を指定フレームだけ前後にずらす。編集、停止中、AC-15。経路は「キー」。

```
morph.shift_lips(frames:int[-9999999..9999999], pick?:category|kind_uv=category, model?:Model)
→ {moved:int, deleted:int, morphs:[Morph], reason?:str}
```

注記: 正で後ろへ。0 なら changed:false。選んだ種類のモーフは全部が対象で、選択は見ない。移動後のフレームが 0 以下になるキーは消え、Frame の上限を超えるなら LIMIT(GUI は i32 で回り込む)。フレーム 0 の先頭キーは動かない(mds-ops/src/facial.rs:34)。注意: GUI の機能は「口」の区分ではなく PMX のモーフ種類 3(UV モーフ)を動かす(mds-ops/src/lib.rs:85)。普通のモデルと全 PMD では何も動かない。pick=category は画面の「口」区分を動かす本来の意味、kind_uv は GUI と同じ対象。対象が 0 個なら changed:false と理由を返す。category は新しい処理で、選んだ系列だけなら keys.move でも同じことができる。GUI の実装は消した後のキーに古い前リンクを残すので category では残さない

| GUI の行 | 引数 |
|---|---|
| `menu:225` `dlg:IDD_FRAME_SHIFT` | frames, pick=kind_uv(GUI と同じ対象) / category(口の区分) |

### `physics.get`

物理の設定と重力、求めればモデルの剛体、ジョイント、現在位置を返す。読取り、いつでも、AC-10。

```
physics.get(include?:[settings|bodies|joints|live]=[settings], model?:Model, names?:[str], limit?:int[1..500]=100, cursor?:str)
→ {settings?:{mode:off|always|on_off|trace, playback_on_off:bool, floor:bool, floor_effective:bool, gravity:Gravity, gravity_live:Gravity, settle_pending:bool, engine:str}, bodies?:[BodyState], joints?:[JointState], live?:[{body:Body, position:Vec3, rotation_quat:Quat}], total?:int, next?:str}
```

注記: model は bodies、joints、live のときだけ要り、settings だけなら渡すと誤り。bodies と joints には do と copy_from と at_bone は付かず、ほかの項目は全部入る。body と joint は "#番号"。model.edit_file にそのまま渡せる形(mds-doc/src/pmd_edit.rs:139)。名前は Shift-JIS 19 バイトに切れたもの。live は世界座標(mds-physics/src/lib.rs:613)で、形状番号が 2 を超える剛体は返らない。floor と floor_effective は PMM を開いた直後に食い違うことがある(同 :546)。gravity は文書の値、gravity_live は計算中の値。物理を進めない

### `physics.set`

物理演算のモード、床、重力を変える。frame を渡すと重力キーを登録する。編集、いつでも、AC-17。経路は「キーか画面上の値」。

```
physics.set(mode?:off|always|on_off|trace, playback_on_off?:bool, floor?:bool, gravity?:Gravity, frame?:Frame)
→ {updated:[str], gravity?:Gravity, keys?:KeyCount, unregistered?:[str]}
```

注記: updated は変わった項目の名前。frame は gravity と一緒のときだけ使え、書かない重力の項目はそのフレームのキーの値。重力のキーは再生にも録画にも使われないので GRAVITY_KEYS_IDLE を警告する。剛体が落ち着いたかは次に時刻が進むまで決まらないので返さず、physics.get の settle_pending で読む。mode、floor、playback_on_off はキーにならずすぐ効く。mode の番号は off=0、always=1、on_off=2、trace=3(mds-doc/src/lib.rs SetPhysicsMode)。trace は停止中だけで、GUI は選択中のモデルが PMX だと断る(mds-app/src/ui/physics.rs:330)。ここでは選択に依らず、PMD が 1 体もなければ誤り、PMX が混ざれば TRACE_WITH_PMX を警告する。playback_on_off は「再生時は常にオン/オフモード」で、次の再生開始から効き PMM に保存されない(mds-physics/src/lib.rs:88,396)。floor は床との衝突で、絵には出ない。重力は既定 9.8、[0,-1,0]、noise 10、ノイズなし(mds-doc/src/new_scene.rs:88)。計算では 10 倍して使う。noise_enabled のときは 0.5 秒ごとに強さを 乱数(0..10)×noise + acceleration に変え、10 倍しない。向きも正規化せず、各成分に ±0.1 の乱数を足す(mds-physics/src/lib.rs:562)。noise:0 で有効にすると重力が 1/10 になる。向き 0 は GUI では Y=+0.1(上向き)に変わる(mds-doc/src/lib.rs SetGravityChannel)ため、null の軸を埋めた結果が [0,0,0] なら誤りにする。noise は整数。文書の重力は実行中の物理に届かない(コピーは世界を作るときだけ: 同 :185)ので、実行側が PhysicsScene へ渡す。frame を省いた重力は、場面の値は次の seek でキーの値に戻るが、物理の世界には次の変更まで残る。床と mode は modified が立たないので実行側が立てる。「登録」ボタンは画面の値をそのまま登録するので、同じことは gravity と frame を一緒に渡すか、gravity だけを送った後の keys.register(tracks:["gravity"])。mode=trace は再生中 PLAYING、ほかは再生中も効く(mds-app/src/ui/physics.rs:41)。録画中は RECORDING playback_on_off は文書にない値なので、history.restore では戻らない。

| GUI の行 | 引数 |
|---|---|
| `dlg:IDD_GRAVITY` | gravity。「登録」は frame |
| `menu:269` | mode=on_off |
| `menu:265` | mode=always |
| `menu:270` | mode=trace |
| `menu:272` | mode=off |
| `menu:271` | playback_on_off |
| `menu:266` | gravity, frame |
| `menu:285` | floor |

### `physics.reset`

剛体を今のボーン位置へ戻し、揺れを落ち着かせる。編集、いつでも、AC-17。経路は「実行」、単独。

```
physics.reset()
→ {settled:bool, pumps:int, reason?:str}
```

注記: 対象は全モデル。Editor::reset_physics(mds-app/src/editor.rs:773)は予約だけで次の pump で動くため、停止中は実行側が 1 回 pump して settled:true を返す。mode=off と再生中は予約だけをして、pumps:0、settled:false と理由を返す。録画中は RECORDING。文書は変わらない

| GUI の行 | 引数 |
|---|---|
| `menu:268` | (引数なし) |

### `keys.get`

系列とフレーム範囲を指定してキーの値と補間曲線を読む。読取り、いつでも、AC-10。

```
keys.get(model?:Model, select:Select, curves?:nonlinear|all|none=nonlinear, quat?:bool=false, limit?:int[1..1000]=100, cursor?:str)
→ {tracks:[{track:Track, model?:Model, keys:[KeyValue]}], matched:int, next?:str}
```

注記: 返した track と keys は keys.set にそのまま送れる。curves=nonlinear は linear の軸を省く。別のキーへ上書きで写すときは all を使う(省いた軸は既存キーの曲線が残るため)。quat=true は rotation_deg の代わりに rotation_quat を返す(X=±90 度付近で往復の誤差を避ける)。移動できないボーンの position、剛体のないボーンの physics は返さない。外部親は付いているものだけを返し、curves=all なら null も含めて全部返す。physics の絞り込みは剛体付きボーンのキーだけを残す。並びは系列、フレームの順で、limit はキー件数。走査は KeyPool::track(rust/crates/mds-formats/src/key_pool.rs)。符号の直し: カメラ X 回転と距離は反転、親ありカメラの Z は反転(rust/crates/mds-app/src/ui/camera_panel.rs:300-320)、ボーンの Y・Z 回転は反転(同 331-353)、アクセサリはそのまま。CameraKey.eye は位置、target は回転(ラジアン)、perspective=1 は平行投影、allocated は選択印。

### `keys.set`

値を指定してキーを登録・更新する。現在フレームも選択も変えない。編集、停止中、AC-14。経路は「キー」。

```
keys.set(model?:Model, track:Track, keys:[KeyValue])
→ KeyEdit
```

注記: 既存キーは渡した項目だけを変える。新規キーで省いた項目は、そのフレームでの評価値(evaluate_scene_frame, rust/crates/mds-scene/src/frame.rs:519)で埋めるので、{frame:30} だけなら frame 30 の絵は変わらない。ただし linear でない曲線の区間に挿すと、前後の途中の動きは変わる(前半が linear になり、後半は元の曲線が短い区間に掛かる)。曲線の省略は新規なら linear、既存ならそのままで、隣のキーの曲線は変えない("auto" を除く)。"auto" は、フレーム順に 1 キーずつ登録したときと同じ曲線になる。隣のキーのうち、同じ呼出しで曲線を渡したものは変えない。同じ frame の重複、型や単位の誤りは書く前に全件返す。名前が見つからない、または系列に合わない誤りは最初の 1 件を返す。モデルファイルがなければ FILE。空き不足は先に数えて LIMIT(本体は途中まで書いて失敗する)。書込みの規則は画面の「登録」ボタンに合わせる: どのボーンの position も受け、回転を軸へ投影しない(移動できないボーンの 0 以外の position は警告)。剛体付きボーンにも、渡した値がそのままキーに入る。画面の登録ボタンと違い、物理の計算後の姿勢には置き換わらない。対象は番号で決める(本体の名前検索は同名の最初に当たる)。罠: (1) 挿入時の max_frame 更新は本体がずれるので frame で更新し直す。(2) FOV は整数。(3) 不透明度は (percent+0.5)/100 で渡す(rust/crates/mds-doc/src/save.rs:40)。(4) PMD の表情 0 番は BAD_ARGS。画面の取消(30 段)に積むのはボーンだけ。全体の取消は history.restore。カメラの parent だけを変えたときは、画面に出る position の値を保つ(Z は親の有無で保存符号が逆なので書き直す)。未登録の現在値は残す。{frame} だけを既存キーに渡しても何も変わらず changed:false。

### `keys.register`

今の未登録の値を、現在フレームのキーとして登録する。編集、停止中、AC-14。経路は「キー」。

```
keys.register(model?:Model, tracks:[Track|TrackGlob]|unregistered, physics?:bool=true, curve?:auto|linear|keep=auto)
→ KeyEdit + {frame:int}
```

注記: pose.set や camera.set を frame なしで使った後の確定用。値が分かっているなら keys.set を使う。frame 引数はない。値は現在フレームのものしかなく、移動すると失われる(rust/crates/mds-doc/src/lib.rs:1576)。"unregistered" は現在値がキーの評価値と違うボーン、表情、表示。編集の印(bone_pose.flags[1])は、フレームを移して値がキーに戻った後も残るため、判定には使わない。場面の系列は、カメラモードかカメラ追従オンのときだけ含める。モデルモードで追従オフだとカメラの現在値は編集用の視点で、アクセサリの現在値はフレーム移動で更新されない(rust/crates/mds-doc/src/refresh.rs:364-380)ため、違いがあっても編集とは限らない。その状態で場面の系列を名前で指定すると CURRENT_NOT_TRACK を警告する。physics は剛体付きボーンのキーを物理 ON にするか(画面の「物理」499 に当たる)。curve: auto はボーンの自動補間、カメラは linear。linear は両方 linear。画面の自動補間 OFF は、ボーンでは linear(rust/crates/mds-edit/src/register.rs:512-518)、カメラでは keep に当たる(rust/crates/mds-doc/src/global.rs:228-236)。keep は置き換えるキーの曲線を残し、新規キーは linear。カメラの auto は、画面の自動補間 ON と同じく linear。画面の 499・530 の設定は読まない。罠: 物理で動くボーンは計算後の姿勢が入る。pump 前だと四元数 0 が入る(rust/crates/mds-doc/src/model.rs:214)ので、先に物理を確定させる。display は表示・全 IK・全外部親をまとめて登録する。カメラ系の登録は本体が場面側の印を全部消すので戻す。重力キーは動作中の物理へ届かない(rust/crates/mds-physics/src/lib.rs:185)。

| GUI の行 | 引数 |
|---|---|
| `menu:229` `key:H` | tracks=["morph:*"] |
| `key:Enter@camera-mode` | tracks=["camera"\|"light"\|"shadow"\|"gravity"\|"accessory:…"] |
| `mouse:timeline-name-rect-click` | tracks=[その行の系列]。見出し行の + は枠の開閉なので window.set |
| `menu:266` | tracks=["gravity"]\(重力ダイアログの登録ボタン。値の変更は physics.set) |
| `ctl:438` | tracks=["display"] |
| `ctl:500` `key:Enter@model-mode` | tracks=["bone:…"]。物理と自動補間の設定は physics, curve |
| `ctl:524` | tracks=["morph:<目の表情>"] |
| `ctl:525` | tracks=["morph:<まゆの表情>"] |
| `ctl:526` | tracks=["morph:<その他の表情>"] |
| `ctl:527` | tracks=["morph:<リップの表情>"] |
| `ctl:452` | tracks=["camera"] |
| `ctl:468` | tracks=["light"] |
| `ctl:487` | tracks=["accessory:…"] |
| `ctl:565` | tracks=["shadow"] |

### `keys.delete`

条件に合うキーを消す。frame 0 の先頭キーは消えず初期値に戻る。編集、停止中、AC-14。経路は「キー」。

```
keys.delete(model?:Model, select:Select, curve?:Rebuild=auto)
→ KeyEdit + {reset:int}
```

注記: reset は初期値に戻した先頭キーの数。初期値(rust/crates/mds-doc/src/global.rs:622-668、rust/crates/mds-edit/src/delete.rs:64-107): ボーンは位置 0・回転なし・物理 ON、表情 0、表示は表示・全 IK ON・親なし、カメラは position [0,10,0]・角度 0・距離 45・親なし・linear、照明は color [0.602,0.602,0.602]・direction [-0.5,-1,0.5]、影は mode1・range 8875、重力は 9.8・[0,-1,0]・noise 10・OFF、アクセサリは位置と角度 0・倍率 1・不透明度 1・表示・影なし・親なし。画面の削除は rust/crates/mds-doc/src/lib.rs:1890。罠: 照明・影・重力の先頭キー(frame 0)を本体の処理で消すと head.next=0 になり、選んでいない後続キーまで系列から外れて失われる(cut_head, rust/crates/mds-doc/src/global.rs:593-607, 632-647)。エージェント経路は先頭の値だけを初期値に戻し、後続を残す。リップ・目・まゆの全削除は tracks:["morph:@lip"] などで行う。画面のメニュー 226・228・231 は分類ではなく PMX の表情の種類を見ており、順に UV・ボーン・頂点の表情を消す(PMD では何もしない、rust/crates/mds-ops/src/lib.rs:85-95、rust/crates/mds-doc/src/bulk.rs:38-41)。@lip・@eye・@eyebrow は名前どおりの分類で消す。画面と同じ対象にするには @uv・@bone・@vertex を使う。画面側の処理は最後のキーを孤立させるが、こちらは残さない。last_registered_frame は本体では下がらない。カメラの先頭は視野角と投影が戻らない。 先頭キーしかないボーンを消すとき、画面は番号 0 のボーンの先頭キーの曲線を直線に戻すが、こちらは変えない。

| GUI の行 | 引数 |
|---|---|
| `menu:226` | select={tracks:["morph:@lip"]}。画面と同じ対象(UV の表情)なら ["morph:@uv"] |
| `menu:228` | select={tracks:["morph:@eye"]}。画面と同じ対象(ボーンの表情)なら ["morph:@bone"] |
| `menu:231` | select={tracks:["morph:@eyebrow"]}。画面と同じ対象(頂点の表情)なら ["morph:@vertex"] |
| `ctl:423` `key:Delete` | select |

### `keys.move`

条件に合うキーを前後のフレームへずらす。編集、停止中、AC-14。経路は「キー」。

```
keys.move(model?:Model, select:Select, by:int, fit?:error|clamp=error)
→ KeyEdit + {moved_by:{min:int,max:int}, fixed:int}
```

注記: 選んでいない隣のキーは追い越せない。error は何も動かさず CONFLICTING_KEYS を返し、動かせる最大量を candidates に入れる。clamp は画面と同じく隣の手前で止め、実際の移動量を返す(rust/crates/mds-doc/src/timeline.rs:42-78)。frame 0 の先頭キーは動かず、その数を fixed に返す。先頭キーも選び、次のキーとの間で値が変わる系列があれば HEAD_STAYS を警告する。元の動きのまま後ろへずらすには、続けて keys.copy で {tracks:[…], frames:[0]} を to_frame=(動いた量) に写す。動いた量は、フレーム 0 の次のキーのもの。clamp で止まった系列や、次のキーを選んでいない系列があれば系列ごとに違うので、警告は 1 つのフレームを示さず、系列ごとに写すよう案内する。選んだキーどうしは一緒に動くので互いに邪魔しない。by=0 は changed:false(本体は 0 でも取消履歴と未保存印を付ける)。最後のキーが Frame の範囲を超えれば BAD_ARGS(clamp でも止まる相手がいない)。フレーム 0 へは先頭キーに当たるので CONFLICTING_KEYS。ある時点から後ろを全部ずらすには {tracks:[…], from:N} を渡す。

| GUI の行 | 引数 |
|---|---|
| `mouse:timeline-key-drag` | select, by。画面と同じ止まり方は fit=clamp |

### `keys.copy`

キーを別のフレーム・モデル・ボーンへ写す。クリップボードは使わない。編集、停止中、AC-14。経路は「キー」。

```
keys.copy(model?:Model, select:Select, to_frame:Frame, to_model?:Model, onto?:Track, mirror?:bool=false)
→ KeyEdit + {merged:int}
```

注記: 選んだ中で最も早いキーが to_frame に来て、間隔は保つ。同じフレームの既存キーは置き換える。曲線と物理 ON/OFF も写す。写し元を全部読んでから書くので、範囲が重なってもよい。select が複数種類(カメラと照明など)でも 1 回で写す。to_model の省略は model と同じで、同じモデル内は番号、別モデルは名前(同名は最初の 1 本)で対応させる。画面は同じモデル内でも名前で探すので、同名ボーンでは先頭へ写る。場面の系列は to_model に関係なく同じ系列へ写り、場面の系列だけのときに to_model を渡すと BAD_ARGS。onto は名前を無視して 1 本へ写す指定で、"bone:…" か "accessory:…" だけ。onto のモデルは to_model。写し元は onto と同じ種類の系列だけを使い、他は skipped。複数の系列を渡せば画面と同じく 1 本へ重ね、同じフレームは番号の大きい系列が残り、同じ系列の中では後のフレームのキーが残る。消えた数を merged に返す。mirror はボーンだけに効き、左右の名前を入れ替えて X 移動と Y・Z 回転を反転する(rust/crates/mds-edit/src/register.rs:276-281)。左右のない名前と、反対側がない名前は同じボーンへ反転して写る(rust/crates/mds-edit/src/register.rs:72-86)。値はキーのまま写す。画面の貼付けは、捩れ軸固定のボーンの角度を縮め(40° が 14.2°)、移動できないボーンの位置を捨てる。表情と表示は skipped。mirror と onto は同時に渡せない。人のクリップボードと印は変えない。空き不足は先に数えて LIMIT。罠: 本体の貼付けは display の root の外部親を写さない(register.rs:361-364)ので補って書く。写し先にない外部親モデルは本体と同じく親なしになる(rust/crates/mds-doc/src/model.rs:488-498)。最後のフレームは写したキーまで伸ばす。画面のモデルのキーの貼付けは伸ばさないので、その先のキーは再生されない。最後のキーが Frame を超えれば BAD_ARGS。

| GUI の行 | 引数 |
|---|---|
| `ctl:420` `key:Ctrl+C` | select(写し元)。写し元と写し先を 1 回で渡す |
| `ctl:421` `key:Ctrl+V` | to_frame。別モデルへの貼付けは to_model |
| `ctl:422` | mirror=true, to_frame |
| `menu:250` `key:F` | onto="bone:…"\|"accessory:…", to_frame, select(複数系列可) |

### `keys.curve`

条件に合うボーンキーとカメラキーの補間曲線を変える。編集、停止中、AC-14。経路は「キー」。

```
keys.curve(model?:Model, select:Select, curve?:CurveEdit, from?:{track:Track, model?:Model, frame:Frame, channel?:x|y|z|rotation|distance|fov}, channels?:[x|y|z|rotation|distance|fov])
→ KeyEdit
```

注記: curve と from はどちらか一つ。from は別のキーの曲線を写す指定で、channel があればその軸を channels の全部へ、なければ同じ軸どうしで写す(画面のコピーと貼付け、rust/crates/mds-doc/src/panel.rs:487-555)。channels の省略は対象の種類が持つ全軸(ボーン 4、カメラ 6)。from に channel がないときは写し元にもある軸だけで、ボーンからカメラへは x・y・z・rotation を写す(画面は distance と fov に前のコピーの残りを書く)。from.model の省略は model と同じ。from のフレームにキーがなければ NOT_FOUND で、近いキーのフレームを candidates に返す。ボーンに distance・fov は BAD_ARGS(画面では「全て」として働く)。画面のドラッグは制御点 1 個だけを全キーで動かし、もう 1 個はキーごとの値を残す(rust/crates/mds-doc/src/panel.rs:556-600)。同じことは null で書く。ボーンとカメラ以外は skipped。姿勢は次の移動まで再計算されないので、適用後に現在フレームを評価し直す。画面のドラッグは未保存印を付けない(rust/crates/mds-doc/src/lib.rs:820)が、こちらは付ける。

| GUI の行 | 引数 |
|---|---|
| `ctl:430` | from={track,frame,channel?}(曲線の写し元) |
| `ctl:431` | from と select, channels(曲線の写し先) |
| `ctl:432` | curve="linear" |
| `ctl:433` | channels(「全て」は省略)。写し元の軸は from.channel |
| `mouse:curve-point-drag` | curve=[x1,y1,null,null]\(始点側)か [null,null,x2,y2]\(終点側), channels |

### `keys.scale`

キーの値を「倍率×値+加算」でまとめて直す(ボーン・カメラ・表情)。編集、停止中、AC-14。経路は「キー」。

```
keys.scale(model?:Model, select:Select, position?:ScaleVec, rotation_deg?:ScaleVec, distance?:ScaleReal, fov_deg?:ScaleReal, value?:ScaleReal)
→ KeyEdit
```

注記: position と rotation_deg はボーンとカメラ、distance と fov_deg はカメラ、value は表情。どの対象にも使えない項目は BAD_ARGS、照明・影・重力・アクセサリ・表示は skipped。実体は rust/crates/mds-ops/src/multiply.rs:72,148,179。値は画面の表示値で計算する。**距離の add は画面のダイアログと逆符号**になる: 画面は保存値(負)に足すので +10 で近づくが、ここは +10 で遠ざかる(本体へは -add を渡す)。親ありカメラの Z の add も同じ理由で反転する。回転の add は両ダイアログとも表示と同じ向き。fov_deg は切捨てで整数になり、結果が 1〜125 を外れるキーがあれば何も変えず BAD_ARGS。表情は 0〜1 に丸めない。ボーンの回転倍率は X=±90 度付近で線形にならない。frame 0 の先頭キーも対象になる。動かす項目が一つもなければ BAD_ARGS。値は有限だけを受ける(本体は NaN も通す)。

| GUI の行 | 引数 |
|---|---|
| `dlg:IDD_CAMERA_FRAME_MULTIPLY` `menu:242` | select={tracks:["camera"]}, position, rotation_deg, distance, fov_deg |
| `dlg:IDD_BONE_FRAME_MULTIPLY` `menu:251` `key:R` | select={tracks:["bone:…"]}, position, rotation_deg |
| `dlg:IDD_MORPH_MULTIPLY` `menu:252` | select={tracks:["morph:…"]}, value |

### `keys.offset_center`

親のないボーン(センター、全ての親など)のキー位置に一定量を足す。編集、停止中、AC-14。経路は「キー」。

```
keys.offset_center(model?:Model, select:Select, offset:Vec3)
→ KeyEdit
```

注記: MMD 単位。結果は keys.scale {select, position:{add}} を親のないボーンだけに掛けたものと同じ。画面の 1 機能なので名前を残す。画面名はセンター位置バイアスだが、名前ではなく「親がない」ボーン全部に効く(rust/crates/mds-ops/src/bias.rs:18-50)。モデル全体なら select:{tracks:["bone:@root"]}。親のあるボーンは skipped。全ての親のあるモデルではセンターに親があり、対象にならない。その場合は keys.scale の position.add を使う。物理は再計算になる。

| GUI の行 | 引数 |
|---|---|
| `dlg:IDD_CENTER_POSITION_BIAS` `menu:219` `key:D` | offset, select |

### `keys.physics`

剛体付きボーンのキーを物理 ON または OFF に変える。編集、停止中、AC-14。経路は「キー」。

```
keys.physics(model?:Model, select:Select, enabled:bool)
→ KeyEdit
```

注記: true が ON(X 印)。本体の引数は逆向き(disabled, rust/crates/mds-doc/src/lib.rs:2114)。剛体のないボーンは skipped。物理モードが「オン/オフ」「トレース」のときに効く。画面では未保存印が付かない(marks_modified にない)ので、こちらで付ける。

| GUI の行 | 引数 |
|---|---|
| `dlg:IDD_PHYSICS_FRAME_CONVERSION` `menu:275` | enabled, select |

### `keys.retime`

フレーム範囲を伸縮し、範囲より後のキーも長さの差だけずらす。編集、停止中、AC-14。経路は「キー」。

```
keys.retime(model?:Model, from:Frame, to:Frame, scale:real[0.00001..], tracks?:[RangeFamily]=["bone:*","morph:*",display], curve?:Rebuild=auto)
→ KeyEdit + {merged:int, new_to:int}
```

注記: from<to、scale は 0.00001 以上の有限値。1 は changed:false。本体の検査は負の開始、NaN、無限大を通す(rust/crates/mds-ops/src/range.rs:42-50)ので先に拒否する。画面は不正な入力を黙って閉じる。カメラや照明は画面にもない。範囲内の新フレームは from+trunc((frame-from)*scale)、後ろは trunc((to-from)*scale)-(to-from) だけ移る(range.rs:57-66)。縮めると同じフレームに重なって後のキーが残り、消えた数を merged に返す。from=0 でも frame 0 のキーは 0 のままで、別のキーが 0 に来ると上書きされ、それも merged に数える。curve が効くのは from の直前に残るキーの曲線だけで、動いたキーの曲線と値はそのまま写る(画面は、捩れ軸固定のボーンの角度を縮める)。結果が Frame を超えれば BAD_ARGS。罠: 本体は display の root の外部親を失う(range.rs:214-222)ので、控えて書き戻す。matched は from 以後のキーの数で、frame 0 は数えない。同名のボーンも、それぞれの系列で動く。

| GUI の行 | 引数 |
|---|---|
| `dlg:IDD_FRAME_SCALE` `ctl:424` | from, to, scale, tracks |

### `keys.shift_frames`

ある位置に空フレームを挿入、またはそこから数フレームを削除して後ろを詰める。編集、停止中、AC-14。経路は「キー」。

```
keys.shift_frames(model?:Model, tracks:[LineFamily], action:insert|delete, at:Frame, count?:int[1..9999999]=1, curve?:Rebuild=auto)
→ KeyEdit + {head_overwritten:int}
```

注記: 指定した種類の全系列に効き、選択は見ない。表示・影・重力・アクセサリは画面にもないので BAD_ARGS にし、keys.delete と keys.move を案内する。insert は at 以後(frame 0 を除く。at=0 では HEAD_STAYS を警告する。手順は keys.move と同じ)を count だけ後ろへ、delete は at から count フレーム分のキーを消して詰める(rust/crates/mds-ops/src/frame_line.rs:52-140)。画面の 1 回が count=1。対象フレームは本体が現在フレームから読むため、at を直接受ける形へ直す。罠: at=0 の delete は frame 0 のキーを消さず、frame 1〜count のキーが順に先頭キーを上書きし、最後の値が frame 0 に残る(上書きされた系列の数を head_overwritten で返す)。ボーンの物理 ON/OFF、カメラの親は上書きされない(rust/crates/mds-ops/src/frame_line.rs:210-290)。insert で Frame を超えるキーがあれば何も変えず BAD_ARGS。 insert はモデルのキーでも場面の最後のフレームを伸ばす。画面の同じ操作は伸ばさないので、後ろへ出たキーは再生も録画もされない。

| GUI の行 | 引数 |
|---|---|
| `menu:255` `key:I` | action=insert, tracks=["bone:*"] または ["camera"], at |
| `menu:256` `key:K` | action=delete, tracks=["bone:*"] または ["camera"], at |
| `menu:257` `key:U` | action=insert, tracks=["morph:*"] または ["light"], at |
| `menu:258` `key:J` | action=delete, tracks=["morph:*"] または ["light"], at |

### `keys.prune`

前後のキーと値が同じ不要キーをモデル全体から削除する。編集、停止中、AC-14。経路は「キー」。

```
keys.prune(model?:Model, curve?:Rebuild=auto)
→ KeyEdit + {removed_by:{bone:int, morph:int, display:int}}
```

注記: 前後両方と値が等しい中間キーだけを消し、最後のキーは残す(rust/crates/mds-ops/src/unused.rs:33-60)。比較は位置と回転だけで、曲線と物理 ON/OFF の違いは見ない。つまり物理の切替キーも消えうる。kind 6・7 のボーンは対象外。本体はモデルの印を全部消すので戻す。モデルファイルが欠けていると FILE。

| GUI の行 | 引数 |
|---|---|
| `menu:222` | model |

### `keys.options`

画面の「物理」と「自動補間」のチェックを設定する(人が押す登録ボタン用)。編集、いつでも、AC-14。経路は「設定と構成」。

```
keys.options(physics?:bool, auto_interpolation?:bool)
→ {physics:bool, auto_interpolation:bool, changed:bool}
```

注記: 人の次の登録・削除・伸縮に効く設定(rust/crates/mds-doc/src/lib.rs:1730,2341)。エージェントの操作はこの設定を読まず、keys.register の physics・curve や keys.delete の curve で毎回指定する。どちらも初期値 true。PMM には保存されない。530 は一覧で kPhysicsFrameCheckbox という名だが、実際は自動補間(rust/crates/mds-doc/src/lib.rs:309-311)。

| GUI の行 | 引数 |
|---|---|
| `ctl:499` | physics |
| `ctl:530` `key:]` | auto_interpolation |

### `track.list`

キーのある系列と、その件数・最初・最後のフレームを一覧する。読取り、いつでも、AC-10。

```
track.list(model?:Model, tracks?:[Track|TrackGlob], empty?:bool=false, limit?:int[1..1000]=100, cursor?:str)
→ {tracks:[{track:Track, index?:int, model?:Model, keys:int, first:int|null, last:int, selected?:int, physics_on?:int}], pools:[{pool:str, model?:Model, used:int, capacity:int}], next?:str}
```

注記: model の省略は全モデルと場面の系列(ここだけ AMBIGUOUS にしない)。tracks に名前を書くと、それを持つモデルの分を返し、どのモデルにもなければ NOT_FOUND。元は keys_in(rust/crates/mds-app/src/ui/timeline.rs)。pools は最初の頁だけに付く。モデルが 20 体を超えるときは先頭の 20 体分だけで、警告が付く。empty=false は先頭キーだけの系列を省く。先頭キー 1 個は「未登録」と区別できない。first は先頭キーを除いた最初のフレームで、先頭キーだけなら null。容量はボーン 600,000、表情 20,000、表示 1,000、場面の各系列とアクセサリ 1 個ごとに 10,000(rust/crates/mds-formats/src/key_pool.rs:18-22)。先頭キーも容量に数える。

### `selection.get`

画面で選択中のモデル・ボーン・表情・アクセサリ・キー・編集ツールを読む。読取り、いつでも、AC-10。

```
selection.get(limit?:int[1..1000]=100, cursor?:str)
→ {target:camera|Model, model:Model|null, bones:[Bone], primary_bone:Bone|null, morphs:{eyebrow:Morph|null, eye:Morph|null, lip:Morph|null, other:Morph|null}, accessory:Acc|null, rows:[Track]|null, tool:select|box|move|rotate|none, keys:[{track:Track, frames:[int]}], keys_total:int, next?:str}
```

注記: 人が「これ」と言う対象を知るため。keys の元は marks(rust/crates/mds-app/src/ui/timeline.rs:363)で、limit は印の数。カメラ系・表示・複数表情の行選択は egui にしかなく(Panel, 同 130-150)、画面がないときの rows は null。rows は、選んだ行の系列を今のモードの並びで返す。どの表示枠にも入っていないボーンは行がないので、選ばれていても rows に出ない。model は最後に選んだモデルで、カメラモードでも bones・morphs・モデル側の keys はこのモデルの値。画面の右ダブルクリックが戻る先でもある。selected_accessory_slot は実在しない番号でもありうるので確かめる。

### `selection.set`

画面の選択状態を変える。人に見せる用で、他の操作には不要。編集、停止中、AC-18。経路は「画面だけ」、単独。

```
selection.set(target?:camera|Model, bones?:[Bone|"*"|"@physics"|"@root"|"@unregistered"|"@operable"], primary_bone?:Bone|null, morphs?:{eyebrow?:Morph, eye?:Morph, lip?:Morph, other?:Morph}, accessory?:Acc, rows?:[Track], keys?:Select|null, same_frames?:bool=false, mode?:replace|add|remove|replace_tracks=replace, tool?:select|box|move|rotate|none, discard_unregistered?:bool=false)
→ {target:camera|Model, model:Model|null, bones:[Bone], primary_bone:Bone|null, morphs:{eyebrow:Morph|null, eye:Morph|null, lip:Morph|null, other:Morph|null}, accessory:Acc|null, rows:[Track]|null, tool:select|box|move|rotate|none, keys_total:int, changed:bool, dropped?:[Track]}
```

注記: 適用順は target → bones → primary_bone → rows → morphs → accessory → keys → same_frames → tool。bones・morphs は selection.get の model に効く。mode は bones・rows・keys に効く。keys の mode: replace は渡した系列と同じ側(モデル側か場面側)の印を全部消してから付ける。replace_tracks は渡した系列の印だけを置き換え、他を残す(画面の範囲選択、rust/crates/mds-app/src/ui/timeline.rs:398。bones と rows に使うと BAD_ARGS)。画面の升のクリックは反対側の印も消すので、そこまで揃えるなら先に keys:null を送る。keys:null は両側の印を全部消す。別のモデルに残っている印は変えない。same_frames は印のあるフレームを、今のモードの側の全系列へ広げる(縦選択、同 688)。bones は並びの先頭が primary_bone になる。集合名は番号順なので、先頭以外を primary にするなら primary_bone を渡す。add は primary_bone を変えず、remove は外したボーンが primary_bone ならなしにする。primary_bone には選んでいないボーンも渡せる。rows はタイムラインの行の選択で、画面があるときだけ(ない場合 LIVE_ONLY)。渡せるのは今のモードのタイムラインにある行だけで、場面の行はカメラモード、モデルの行はモデルモードにある(ほかは BAD_ARGS。target と一緒に渡せば、移った先の行で調べる)。bone の行は bones と同じ状態なので、rows に bone があるとき bones は渡せない。モデル側の rows を replace すると、書いていない bone・morph・display の行は外れる。行を選んでも accessory と morphs は変えないので、画面と同じにするには一緒に渡す。表情の行を一度も選んでいなければ、4 つの区分で選んでいる表情が選ばれた行になる。rows を渡すと、morphs を変える前のその行に足すか、そこから外す。tool: 本体は、モデルの選択・全選択・未登録の選択で select に、カメラモードへ入ると none に戻す(rust/crates/mds-doc/src/lib.rs:1473,1487、rust/crates/mds-doc/src/panel.rs:151,164)。ここでは target が実際に変わったときだけそれに従い、bones だけなら元の tool を保つ。カメラモードで渡せる tool は none だけ(ほかは BAD_ARGS)。tool が select か box だと停止中の画面から影と輪郭が消える(rust/crates/mds-app/src/mme.rs:189)。罠: target を同じ値で送っても本体は tool を戻すので、違うときだけ送る。カメラモードへ入ると、未登録のカメラ・照明・影・重力・アクセサリの値を捨てる。モデルモードへ戻るときは、カメラ追従オンなら同じく全部、オフなら照明の向きだけを既定値にする(rust/crates/mds-doc/src/refresh.rs:325-341)。追従オンでカメラの親が関わるモデルへの切替は未登録のカメラを捨てる(同 344-361)。該当があれば UNREGISTERED_EDITS、discard_unregistered:true で続行し dropped に返す。未登録かどうかは camera.get や scene.get などの unregistered と同じで、今のフレームのキーの値と違えば未登録とする。追従オンのモデルモードのカメラだけは決め方が違う。画面が視点の中心に合わせて距離を書き換えるので、キーから写したままのカメラと、今のキーと中心から計算したカメラに一致する物は、キーの距離と違っても未登録としない(rust/crates/mds-doc/src/camera.rs の centered_camera と centered_by_keys)。罠: この状態で保存した PMM を開いた直後は、保存した距離が計算と違えば未登録とする。画面は 1 つ前の姿勢の中心で距離を決めるので、reference が model か bone で中心のボーンが動いている場面と、reference が bone で、移動の後に選ぶボーンを変えて保存した場面では、誰も変えていなくても移動や切替を 1 回断ることがある。見分けるには、view.set {preset:"reset"} を dry_run:true で実行し、応答の view.distance(今のキーと中心から計算した距離)を camera.get の current の distance と比べる。current のほかの値が at と同じで、距離の差が中心の動き程度(ボーンを選び直した場面では、2 つのボーンの離れ方の程度)なら、人が変えた値ではないので、discard_unregistered:true で続け、キーには登録しない。view.set の応答に no_effect_because があれば、作り直していないので比べられない。at と current の distance の差では見分けない。注視点と中心のずれのぶん、誰も変えていなくても大きく違う。追従オフのモデルモードでは照明がモデルモードの向きになり、フレームを移しても場面の値はキーに従わないので、人が触っていなくても、カメラモードへ入るときに照明やカメラが未登録になりうる。@unregistered も値で選ぶ。画面の「未登録選択」は編集の印で選ぶので、触って元の値に戻したボーンはここでは選ばない。全体を組み立ててから画面に出すので、途中で断ったときと dry_run では何も変わらない。morphs はその区分にない表情を BAD_ARGS にする(本体は検査しない)。表情の << >> は画面では常にまゆの表情を送る(rust/crates/mds-app/src/ui/morph_panel.rs:160)ため、位置送りは作らない。取消と未保存印の対象外。

| GUI の行 | 引数 |
|---|---|
| `ctl:415` | keys={tracks,from,to}, mode=replace_tracks |
| `ctl:416` | same_frames=true |
| `ctl:425` | keys.from |
| `ctl:426` | keys.to |
| `ctl:434` | keys.tracks(全フレーム=["bone:*","morph:*","display"]、選択ボーン・選択表情は selection.get の値を並べる) |
| `key:Up` `key:Down` | モデルモードは bones=[前後のボーン]、カメラモードは rows=[前後の系列]\(アクセサリの行は accessory も)。位置は絶対指定 |
| `mouse:timeline-name-click` | rows=[その行。見出しは中の行すべて]。表情の行は morphs、アクセサリの行は accessory も渡す。Shift は mode=add\|remove。ボーンの見出しは primary_bone=中の最後のボーン、Shift で足すときは primary_bone=足したボーン、primary のボーンを Shift で外すときは primary_bone=残りで番号が最小のボーン(外すボーンより小さい番号が 2 個以上残れば、2 番目に小さいもの。何も残らなければ渡さない)も渡す。見出しの Shift は、選んでいる行を外し、ほかの行を足す |
| `mouse:timeline-cell-click` | keys={tracks,frames}(1 個)か {tracks,from,to}(枠), mode=replace。Shift は add\|remove、枠の Shift+Ctrl は remove。空の升と枠の Ctrl だけは keys=null |
| `mouse:bone-pick` | bones, primary_bone, mode=replace\|add\|remove |
| `mouse:bone-box-select` | bones(画面座標は render の locate で得る), primary_bone=今の値, mode=replace\|add |
| `mouse:rmb-dblclick` | カメラモードは target=selection.get の model、モデルモードは tool=select\|none |
| `menu:237` | keys={tracks:["camera"]}, mode=add |
| `menu:238` | keys={tracks:["light"]}, mode=add |
| `menu:239` | keys={tracks:["shadow"]}, mode=add |
| `menu:240` | keys={tracks:["gravity"]}, mode=add |
| `menu:241` | keys={tracks:["accessory:*"]}, mode=add |
| `menu:217` | keys={tracks:["bone:*"]}, mode=add |
| `menu:220` | keys={tracks:["morph:*"]}, mode=add |
| `menu:218` | keys={tracks:["display"]}, mode=add |
| `menu:273` | bones=["@physics"], primary_bone=番号が最後の剛体付きボーン |
| `menu:274` | keys={tracks:["bone:@physics"],physics:true}, mode=replace |
| `ctl:436` | target="camera"\|<Model> |
| `ctl:490` | tool=select |
| `ctl:491` | tool=box |
| `ctl:492` `key:Z` | tool=move |
| `ctl:493` `key:X` | tool=rotate |
| `ctl:494` `key:A` | bones=["@operable"], mode=add, tool=select |
| `ctl:501` `key:S` | bones=["@unregistered"], primary_bone=null, tool=select |
| `ctl:504` | morphs.eyebrow |
| `ctl:507` `ctl:508` | morphs.eyebrow(前後ではなく表情を直接渡す) |
| `ctl:509` | morphs.eye |
| `ctl:512` `ctl:513` | morphs.eye(前後ではなく表情を直接渡す) |
| `ctl:514` | morphs.lip |
| `ctl:517` `ctl:518` | morphs.lip(前後ではなく表情を直接渡す) |
| `ctl:519` | morphs.other |
| `ctl:522` `ctl:523` | morphs.other(前後ではなく表情を直接渡す) |
| `ctl:536` | target="camera"\|<Model>(切替ではなく行き先を渡す) |
| `key:C` | tool=select\|none |
| `key:Tab` `key:Shift+Tab` `key:VK226` | target(次や前ではなく行き先を渡す) |
| `ctl:471` | accessory |

### `timeline.seek`

現在フレームを移す。登録していない姿勢は失われる。編集、停止中、AC-18。経路は「画面だけ」、単独。

```
timeline.seek(to:int[0..999999999]|first|last|SeekStep|SeekKey, model?:Model, keep_bone_selection?:bool=false, discard_unregistered?:bool=false)
→ {changed:bool, frame:int, unregistered_lost:[{model?:Model,tracks:[Track]}]}
```

注記: 画面の現在フレームを動かす操作で、ほかの操作はこれを前提にしない。revision は進まない。Editor::seek(mds-app/src/editor.rs:664)。上限は GUI の移動先欄と同じ 999,999,999(ui/timeline.rs:1631)。現在フレーム欄は 9,999,999 まで(同:1609)で、キーを置ける Frame の上限もこちら。超えた値には警告を付ける。model は SeekKey の中のボーン、表情、表示の系列が属するモデルで、ほかの to と一緒なら BAD_ARGS。カメラモードか追従中は、カメラ、照明、影、重力、アクセサリの未登録の値も失われ、その項目は model なしで返す。追従中のカメラの決め方と、開いた直後の例外は selection.set の注記にある。"last" は last_registered_frame で、最後のキーを消した後は実際より大きい。未登録の値があれば UNREGISTERED_EDITS で、candidates に 20 件まで並べる。差が 0.0001 以下の値はキーと同じとみなす。ファイルのないモデルの姿勢は動かず、失われもしない。追従オフのモデルモードでは、場面の値も動かない。selected_rows は 532 と同じ行で、画面がなければ、カメラモードではカメラの行、モデルモードでは選択中のボーンと 4 つの区分で選んだ表情の行とする。次のキーがなければ changed:false で動かず、前のキーがなければ 0 へ移る(GUI と同じ)。keep_bone_selection:false は SetFrame と同じく全モデルのボーン選択を消し、true はフレーム帯のクリック(ClickFrame, mds-doc/src/panel.rs:124)と同じく残す。SeekKey は GUI と同じく選択を残す。同じフレームを渡すと姿勢をキーから計算し直す。SeekStep は 1 フレームずつ StepFrame を呼び、前進では物理が続く。1 回ごとに画面で押すのと同じ時間がかかる。to に数値を渡すと飛んで物理を静定させるので、揺れ物の姿勢は同じにならない。

| GUI の行 | 引数 |
|---|---|
| `ctl:417` `ctl:553` `ctl:554` `key:G` | to=<フレーム> |
| `ctl:418` `key:Left` | to={step:-1} |
| `ctl:419` `key:Right` | to={step:1} |
| `ctl:532` `key:Ctrl+Right` | to={key:"next", tracks:"selected_rows"} |
| `ctl:533` `key:Ctrl+Left` | to={key:"previous", tracks:"selected_rows"} |
| `ctl:558` | to="first" |
| `ctl:559` | to="last" |
| `mouse:timeline-frame-strip-click` | to=<フレーム>, keep_bone_selection=true |
| `mouse:timeline-dblclick` | to=<現在のフレーム>, keep_bone_selection=true |

### `playback.set`

再生と停止、再生範囲、繰返しを変える。編集、いつでも、AC-19。経路は「実行」、単独。

```
playback.set(playing?:bool, start_frame?:int[0..99999], stop_frame?:int[0..99999], from_current?:bool, stop_at_playhead?:bool, loop?:bool)
→ {changed:bool, state:PlaybackState}
```

注記: 範囲は ui/play.rs:36-38。stop_frame:0 は最後の登録フレームまで(playback.rs:52)で、end_frame に実際の終わりを返す。start_frame、stop_frame、from_current、stop_at_playhead は GUI では再生中に灰色なので、再生中は PLAYING で拒否し、playing:false と同時なら受ける。loop は再生中も可。どの場合も playing は新しい設定で処理するので、playing:false と一緒に渡した stop_at_playhead はその停止から効く。再生を始められなければ設定も変えず、revision も進まない。stop_at_playhead:true は止めた位置へ現在フレームが移る。GUI と同じく端数を切り捨てるので、画面に出ていたフレームの 1 つ前になることがある。PMM の内部名 return_to_start は意味が逆なので出さない(playback.rs:35)。GUI は Editor.options だけ、Command::SetPlayback は PMM だけを変えるので両方へ書く。PMM に入るが GUI の保存確認の対象にはならない。エージェントが変えたときは未保存になる。繰返しは from_current でも start_frame から始まる。終わり（stop_frame:0 なら最後の登録フレーム）が start_frame より前なら EMPTY_RANGE を警告する。切替の toggle_play は現在の状態と比べて必要なときだけ呼ぶ。録画中は拒否。ヘッドレスでは時計が止まっているため playback.advance で進める。 カメラモードか追従中に再生を始めると、視点のずれが 0 に戻る(editor.rs:333)。開始フレームが現在フレームと同じなら物理を静定させず、今の揺れから続ける(同:696)。

| GUI の行 | 引数 |
|---|---|
| `ctl:408` `key:P` | playing=true\|false |
| `ctl:409` | start_frame |
| `ctl:410` | stop_frame |
| `ctl:411` | loop=true\|false |
| `ctl:413` | stop_at_playhead=true\|false |
| `ctl:414` | from_current=true\|false |

### `playback.advance`

ヘッドレスの時計を決めた回数だけ進め、再生か物理を動かす。GUI 接続では使えない。編集、いつでも、AC-19。経路は「実行」、単独。

```
playback.advance(frames:int[1..10000], fps?:real[1..1000]=30)
→ {frame:Frame, seconds:real, playing:bool, looped:int}
```

注記: frames は Editor::pump を呼ぶ回数で、進む時間は frames/fps 秒。fps:60 で frames:60 なら 1 秒、タイムラインで 30 フレーム分。時刻は、再生の始めか繰返しで始めに戻った所からの i*1000/fps を整数ミリ秒に切り上げる。四捨五入だと、30 fps で 10 回進めても 333 ms で、フレーム 9 になる。端数は次の呼出しへ持ち越すので、1 回ずつ 30 回呼んでも、1 回で 30 進めても同じ 1 秒になり、途中のフレームは飛ばない。ただし終わりのフレームは、時刻の切上げか f32 の丸めで終わりをわずかに越え、出る前に停止か繰返しになることが多い(30 fps、start_frame:0 では stop_frame 1〜120 のうち 98 通り)。GUI の判定と同じなので変えない。最後のフレームまで見るには stop_frame を 1 つ後にし、見たいフレームまでの回数だけ進める。0 でないフレームから始めて 7,000 フレーム台より後を再生すると、f32 の丸めで、応答の frame が 1 つ前の番号になることもある。停止中に呼ぶと現在フレームは動かず、物理だけが進む。終わりに届くと止まり、残りの回数は進めずに playing:false を返す。seconds は実際に進んだ時間。looped は繰り返した回数。起動中の GUI は実時間で動くので HEADLESS_ONLY とし、playback.set を案内する。

### `camera.get`

カメラの現在値、指定フレームの系列値、画面の視点を返す。読取り、いつでも、AC-10。

```
camera.get(frame?:Frame)
→ {at:{frame:Frame, keyed:bool, value:CameraValue}, current:CameraValue, unregistered:bool, view:ViewValue, follows_model:bool, follow_in_model_mode:bool, mode:model|camera}
```

注記: frame 省略は現在フレーム。at は系列の評価値(mds-scene/src/track.rs:128)、current はカメラ欄に出る値(mds-doc/src/camera.rs:151)。符号の変換は mds-app/src/ui/camera_panel.rs:300: 回転 X と距離は内部値の符号を反転、親があるとき位置 Z も反転。画面は親があると距離を 0.00 固定で出す(:318)が意味がないため、value では distance を省く。罠: カメラの状態はモデルモードの視点と同じ場所にある(camera_state)。モデルモードの current は rotation_deg と distance が画面の視点、position は絵に出ない残り値なので、カメラとして読むのは at だけにする。unregistered はカメラモードと追従オンのモデルモードで判定し、追従オフのモデルモードは false。追従オンのモデルモードでは、画面が書き換えた距離だけの違いは数えない(selection.set の注記)。follows_model は視点が選択中のモデルに固定されているか(mds-doc/src/navigation.rs:33)。at の fov_deg はキーの間で小数になる。キー一覧は keys.get。

### `camera.set`

カメラの指定した項目を変える。frame を渡すとカメラキーを登録する。編集、停止中、AC-16。経路は「キーか画面上の値」。

```
camera.set(position?:Vec3Part, rotation_deg?:Vec3Part, distance?:real, fov_deg?:int[1..125], orthographic?:bool, parent?:BoneAt|null, follow_in_model_mode?:bool, frame?:Frame)
→ CameraEdit
```

注記: カメラの既定値(ctl:451): 親なし position:[0,10,0] rotation_deg:[0,0,0] distance:45、親あり position:[0,0,0] rotation_deg:[0,0,0]\(mds-app/src/ui/camera_panel.rs:219)。専用の reset 引数は作らない。 符号は画面値: 回転 X と距離は内部で反転、親があるとき位置 Z も反転(camera_panel.rs:239、ui/dialog.rs:1412)。距離は正で遠い。位置、回転、距離に上下限はない。 罠: 親があるときの position は世界座標ではなく、親ボーンを原点とする画面の軸で [右, 上, 距離]\(Z は正で遠い)。毎フレーム視点のずれと距離へ写される(mds-doc/src/camera.rs:95、mds-render/src/view.rs:199)。そのため親があるときの distance は効かず BAD_ARGS、position の Z を使う。既定値の Z=0 はカメラがボーンの位置に重なる。rotation_deg は親ボーンの向きに対する角度。 fov_deg はスライダー 1..125。欄は無検査(camera_panel.rs:209)だがキーは整数で持つ(mds-doc/src/global.rs:210、小数は切捨て)ので整数だけ受ける。orthographic は true が平行投影。内部名の perspective と camera_perspective は意味が名前と逆(mds-doc/src/camera.rs:135)。平行投影の写る幅は |distance| で決まり fov_deg は効かない(mds-render/src/view.rs:216)。 適用順は follow_in_model_mode、parent、残りの項目。 frame あり: 省略した項目はそのフレームの系列の評価値を使い、現在値は使わない。frame だけなら評価値がそのままキーになる。既存キーの補間曲線は残し、新規キーは既定曲線(20,20,107,107、global.rs:215)。GUI の登録は補間の自動初期化がオンだと既存の曲線を既定に戻す。同じ結果が要るなら続けて keys.curve。現在フレームに登録し、画面が系列に従っているとき(カメラモード、または追従オン)だけ現在値も更新する。それ以外は人の画面の値を変えない。位置・回転・距離・視野角は補間、親と投影は前のキーの値を保持。 frame なし: 現在値だけを変え、フレーム移動とモードの切替で消える。GUI の欄はカメラモードだけにある。モデルモードでは rotation_deg と distance が画面の視点を動かし、position は絵に出ない。その旨を warnings に入れる(視点が目的なら view.set)。 parent: 親なしから付けると位置と回転が 0 になり、別のモデルへ替えるときは位置と回転を保つ。外すと位置=そのフレームの親ボーンの世界座標、回転 0、距離 20 になる(mds-doc/src/panel.rs:379)。GUI は、外した後も親があったときのずれだけ絵を動かしたままにするが、ここでは残さない。frame ありでは frame の姿勢で計算する。同じ呼出しで渡した項目が優先し、連動して変わった項目は also_changed に返す。bone 省略は #0(GUI でモデルを選び直したときと同じ)。モデル番号の誤りを現行コマンドは黙って無視するため、先に検査する。GUI の候補は種別 0..6 と 8 のボーンだけ(ui/bone_panel.rs:205)で、同名なら先頭の番号になる。ここでは番号どおりに登録し、候補外は warnings に入れる。 follow_in_model_mode はキーの項目ではない。true にすると視点のずれを 0 にし、カメラ、照明、影、重力、アクセサリの未登録値を系列の値で上書きする(panel.rs:443)。既に true なら何もしない。上書きした対象は also_changed に返す。 文書側のコマンドは有限値を検査しないので NaN と無限大は入口で拒否。現行の SetCamera は未保存の印を立てない(mds-doc/src/lib.rs:820)ため、こちらで modified と revision を更新する。GUI の取消の対象外で、戻すのは history.restore。 再生中に使えるのは follow_in_model_mode だけの呼出しで、ほかは PLAYING。

| GUI の行 | 引数 |
|---|---|
| `dlg:IDD_CAMERA_NUMERIC_INPUT` | position, rotation_deg, distance |
| `menu:247` `ctl:535` | follow_in_model_mode |
| `menu:300` | position, rotation_deg, distance(カメラモード) |
| `menu:302` | rotation_deg=[0,0,0]\(カメラモード) |
| `ctl:449` | parent={model} または parent=null |
| `ctl:450` | parent={model, bone} |
| `ctl:446` | orthographic |
| `ctl:447` `ctl:448` | fov_deg |
| `ctl:451` | position=[0,10,0], rotation_deg=[0,0,0], distance=45(親なし) / position=[0,0,0], rotation_deg=[0,0,0]\(親あり) |
| `ctl:543` | distance=0 |
| `ctl:537` | position=[0,null,null] |
| `ctl:540` | rotation_deg=[0,null,null] |
| `ctl:544` | position=[x,null,null] |
| `ctl:547` | rotation_deg=[x,null,null] |
| `ctl:538` | position=[null,0,null] |
| `ctl:541` | rotation_deg=[null,0,null] |
| `ctl:545` | position=[null,y,null] |
| `ctl:548` | rotation_deg=[null,y,null] |
| `ctl:539` | position=[null,null,0] |
| `ctl:542` | rotation_deg=[null,null,0] |
| `ctl:546` | position=[null,null,z] |
| `ctl:549` | rotation_deg=[null,null,z] |
| `ctl:550` | distance |

### `camera.move`

カメラを相対量で動かす、回す。frame を渡すとその結果をキーにする。編集、停止中、AC-16。経路は「キーか画面上の値」。

```
camera.move(move?:Vec3, rotate_deg?:Vec3, space?:camera|world=camera, frame?:Frame)
→ CameraEdit
```

注記: move と rotate_deg の少なくとも一方が必要。基準は frame ありならそのフレームの系列の評価値、なしなら現在値(モデルモードでは画面の視点と共有の値なので、frame を渡すのが確実)。move を先に、次に rotate_deg を足す。 space:camera は x=画面の右、y=画面の上、z=画面の奥(回転行列の逆行列の各行、mds-app/src/ui/viewport.rs:923)。親がないときだけ space:world を使え、camera.set の position 欄にそのまま足す。 親があるときは position 自体が画面の軸の [右, 上, 距離] なので(mds-doc/src/camera.rs:95)、space:camera は position に [x, y, -z] を足すのと同じ。GUI のドラッグもこの動きになる(viewport.rs:1236)。space:world は BAD_ARGS。 rotate_deg は画面の回転欄に足す量で、X は内部値と符号が逆。各軸は独立の加算で範囲制限なし(:940)。相対操作なので再送すると二重に動く。確定値が分かるなら camera.set を使う。 ドラッグの倍率(1 画素 0.05、Shift 0.5、Ctrl 0.005。回転は 0.02 rad、Shift 0.2、Ctrl 0.002)は入力装置の都合なので出さない。同じツールは座標系がアクセサリのとき選択中のアクセサリを動かす(:1016)。それは accessory.set で行う。frame の扱いと応答は camera.set と同じ。

| GUI の行 | 引数 |
|---|---|
| `mouse:tool-camera-move-x` | move=[d,0,0], space=camera(座標系がローカル、または親あり)\|world(グローバル) |
| `mouse:tool-camera-rotate-x` | rotate_deg=[d,0,0] |
| `mouse:tool-camera-move-y` | move=[0,d,0], space=camera(座標系がローカル、または親あり)\|world(グローバル) |
| `mouse:tool-camera-rotate-y` | rotate_deg=[0,d,0] |
| `mouse:tool-camera-move-z` | move=[0,0,d], space=camera(座標系がローカル、または親あり)\|world(グローバル) |
| `mouse:tool-camera-rotate-z` | rotate_deg=[0,0,d] |
| `mouse:mmb-drag` `mouse:tool-view-pan` | move=[右,上,0]\(カメラモード) |
| `mouse:wheel` | move=[0,0,d]\(カメラモードでカメラに親があるとき。奥が正) |

### `view.set`

編集画面の視点を変える。キーは登録しない。編集、いつでも、AC-16。経路は「画面上の値」。

```
view.set(preset?:front|back|top|left|right|bottom|near_ground|reset, rotation_deg?:Vec3Part, distance?:real, offset?:[real,real], reference?:none|model|bone)
→ {changed:bool, mode:model|camera, view:ViewValue, unregistered?:bool, no_effect_because?:follows_model}
```

注記: 画面の状態を変える操作で、GUI 接続時は人の画面も動く。ほかの操作はこの値に依存しない。適用順は reference、preset、個別の値。 preset の画面上の回転: front 0,0,0 / back Y180 / top X90 / left Y90 / right Y-90 / bottom と near_ground X-90(mds-doc/src/camera.rs:220-280)。距離は 45、near_ground はモデルモードだけ 30。モデルモードでは offset も変わり、front/back/left/right は [0,10]\(reference が bone なら [0,0])、ほかは [0,0]。reset は現在フレームのカメラ系列と同じ絵になるよう、offset と distance を reference に合わせて作り直す(mds-doc/src/refresh.rs:277)。モデルモード専用で、カメラモードでは BAD_ARGS。 罠: GUI の「下」ボタンはモデルモードでは下からの視点ではなく reset と同じ動作(camera.rs:242)。ここでは bottom は常に下から、reset は常に作り直しとし、名前どおりにする。テンキー 0 はカメラモードでは bottom と同じ結果。 offset は注視点からの右と上のずれで、モデルモードだけ(mds-doc/src/lib.rs:2298)。カメラモードでは BAD_ARGS で、平行移動は camera.move {move:[右,上,0], space:"camera"}。符号はどちらも、視点を右へ動かすと絵は左へ動く。 カメラモードの視点はカメラの現在値そのもの(同じ camera_state)で、frame なしの camera.set の rotation_deg / distance と同じ値を変える。値は未登録になり、フレーム移動で消え、親があるときの distance は無効(camera.set と同じく BAD_ARGS)。プリセットは親があると回転だけ効く。モデルモードで選択モデルがカメラの親、追従オン、停止中なら視点はカメラに固定される。GUI は回転、プリセット、ホイールを断り、中ドラッグとドリーは受けるが次の描画で上書きされる(mds-doc/src/navigation.rs:33、camera.rs:88)。ここではどれも changed:false と no_effect_because を返す。親が別のモデルで追従オンのときにプリセットを使うと、reset するまで親の動きに合わせた向きの変換が止まる(camera.rs:290 preset_model_state)。 reference は選択中のモデル(model)か選択中のボーン(bone)を追う設定で、PMM も方式の 0/1/2 しか持たない(camera_reference.rs)。対象を変えるには selection.set が要る。モデルモードで切り替えると、絵が動かないよう offset と distance が連動して変わる。 再生中: GUI のボタン(ctl:402〜407)とドラッグは再生中も効き、下ボタンの reset も含む。テンキーだけが停止中に限られる(ui/viewport.rs:106)ので、テンキーにしかない near_ground だけを PLAYING にする。 再生中も GUI と同じく使える。near_ground だけは PLAYING。 history.restore は rotation_deg、distance、offset、reference を、カメラモードでも追従オンでも戻す。人が後からボーンを動かすか選び直していても、視点を変えていなければ、編集前と同じ値に戻る。後から人が動かしたずれは、この操作が offset を変えていなければ残し、変えていれば CONFLICT。カメラモードで変えた視点は、人がモデルモードへ移ると戻せず CONFLICT。

| GUI の行 | 引数 |
|---|---|
| `ctl:412` | reference=model または none |
| `ctl:531` | reference=bone または none |
| `ctl:402` `key:Numpad2` | preset=front |
| `ctl:403` `key:Numpad8` | preset=back |
| `ctl:404` `key:Numpad5` | preset=top |
| `ctl:405` `key:Numpad4` | preset=left |
| `ctl:406` `key:Numpad6` | preset=right |
| `ctl:407` | preset=bottom(カメラモード) / preset=reset(モデルモード) |
| `key:Numpad0` | preset=reset(モデルモード) / preset=bottom(カメラモード) |
| `key:Numpad1` | preset=near_ground |
| `mouse:rmb-drag` | rotation_deg=[x,y,null] |
| `mouse:shift-rmb-drag` | offset=[右,上]\(モデルモード) / rotation_deg=[x,y,null]\(カメラモード) |
| `mouse:ctrl-rmb-drag` `mouse:tool-view-dolly` | distance |
| `mouse:mmb-drag` `mouse:tool-view-pan` | offset=[右,上]\(モデルモード) |
| `mouse:wheel` | distance(モデルモード、またはカメラに親がないとき) |

### `light.set`

照明の色と向きを変える。frame を渡すと照明キーを登録する。編集、停止中、AC-16。経路は「キーか画面上の値」。

```
light.set(color?:ColorPart, direction?:Vec3Part, frame?:Frame)
→ {changed:bool, value:LightValue, key?:{frame:Frame, replaced:bool}, unregistered?:bool}
```

注記: null の成分は変えない(スライダー 1 本だけを動かすのと同じ)。既定値(ctl:467): color:[0.602,0.602,0.602] direction:[-0.5,-1,0.5]\(mds-app/src/ui/light_panel.rs:72)。画面の 0..255 の目盛り n は n/256(/255 ではない、:50)。スライダーの上限は 0.99609375。元のデータが 0..1 の外でも、渡さない成分は変えずに残す。 direction は光が進む向き。正規化しない。スライダーは各軸 -1..1、欄は無制限(:61-66)なので有限値なら受ける。[0,0,0] は BAD_ARGS。Y が 0 以上だと地面影は描かれない(mds-render/src/renderer.rs:1710)ので warnings に入れる。 罠: カメラモードの絵と、追従オンの再生は照明の系列から描く(mds-app/src/editor.rs:1041)。frame なしの変更はその絵に出ない。モデルモードの停止中は逆に現在値で描く。追従オフでモデルモードへ移ると向きだけ既定値に戻る(mds-doc/src/refresh.rs:338)。 frame あり: 省略した項目と null の成分はそのフレームの系列の評価値。キーの間は直線補間。現在フレームに登録し、画面が系列に従っているとき(カメラモード、または追従オン)だけ現在値も更新する。それ以外は人の画面の値を変えない。現行 SetLight は 6 値を全部書くので、合成してから呼ぶ。未保存の印も立てる。

| GUI の行 | 引数 |
|---|---|
| `ctl:455` `ctl:461` | color=[n/256,null,null] |
| `ctl:456` `ctl:462` | color=[null,n/256,null] |
| `ctl:457` `ctl:463` | color=[null,null,n/256] |
| `ctl:458` `ctl:464` | direction=[v,null,null] |
| `ctl:459` `ctl:465` | direction=[null,v,null] |
| `ctl:460` `ctl:466` | direction=[null,null,v] |
| `ctl:467` | color=[0.602,0.602,0.602], direction=[-0.5,-1,0.5] |

### `shadow.set`

セルフ影の方式、範囲、影マップの大きさを変える。frame を渡すと影キーを登録する。編集、いつでも、AC-16。経路は「キーか画面上の値」。

```
shadow.set(mode?:off|mode1|mode2, range?:real[0..9999], frame?:Frame, map_size?:2048|4096, show_map?:bool)
→ {changed:bool, value:ShadowValue, key?:{frame:Frame, replaced:bool}, unregistered?:bool, map_size:2048|4096, show_map:bool, drawn:bool, not_drawn_because?:str}
```

注記: range は画面値で、内部の距離は (10000-range)/100000(mds-app/src/ui/shadow_panel.rs:87)。既定は 8875。スライダーは整数 0..9999、欄は小数も受けて無検査(:87)。10000 以上は距離が 0 以下になり影が描かれない(mds-render/src/renderer.rs:1695)。0 未満は mode2 だけで影が出る。どちらも規定の目盛りの外なので受けない。 罠: mode1 の range 0 は距離 0.1 になり、陰影も影も付かない(mds-render/src/lib.rs:280 は 0.1 未満だけ)。warnings に入れる。 影は常に系列から描く(mds-render/src/scene.rs:87)ので、frame なしの mode と range は絵に出ない。map_size と show_map はすぐ効く。frame ありで省略した mode と range はそのフレームの系列の値。現在フレームに登録し、画面が系列に従っているとき(カメラモード、または追従オン)だけ現在値も更新する。それ以外は人の画面の値を変えない。キーの間は補間せず前の値を保つ(mds-scene/src/track.rs:260)。さらに display.set の self_shadow がオフなら描かれない。内部名 self_shadow_mode が二つあり、PMM 側はその表示スイッチ、edit 側がここの mode。drawn と not_drawn_because で実際に出るかを返す。 map_size(ctl:556「美影」)と show_map(Shift+G)は PMM に保存されず、frame と一緒に渡してもキーに入らない。起動ごとに既定 2048 / false へ戻るので、ヘッドレスでは毎回渡す。show_map の重ね表示は試写と動画にも焼き込まれる(editor.rs:1134)。GUI は再生中も方式と登録を許す。 map_size と show_map は文書にない値なので、history.restore では戻らない。

| GUI の行 | 引数 |
|---|---|
| `ctl:556` | map_size=2048\|4096 |
| `ctl:560` `ctl:561` | range |
| `ctl:562` | mode=off |
| `ctl:563` | mode=mode1 |
| `ctl:564` | mode=mode2 |
| `key:Shift+G` | show_map |

### `scene.get`

照明、セルフ影、背景、音声、表示、再生設定、MoCap の状態をまとめて返す。読取り、いつでも、AC-10。

```
scene.get(parts?:[light|shadow|background|audio|display|playback|mocap], frame?:Frame)
→ {light?:{at:{frame:Frame, keyed:bool, value:LightValue}, current:LightValue, unregistered:bool, drawn_from:track|current}, shadow?:{at:{frame:Frame, keyed:bool, value:ShadowValue}, current:ShadowValue, unregistered:bool, map_size:2048|4096, show_map:bool, drawn:bool, not_drawn_because?:str}, background?:BackgroundState, audio?:AudioState, display?:DisplayState, playback?:PlaybackState, mocap?:MocapState}
```

注記: parts 省略は全部。value は light.set、shadow.set の引数と同じ名前と単位なので、読んだ値を直してそのまま送れる。frame は light と shadow の at にだけ効き、省略は現在フレーム。drawn_from は停止中の絵が系列と現在値のどちらを使うか(mds-app/src/editor.rs:1041)。drawn は display.set の self_shadow と系列の mode、range の三つで決まる(mds-render/src/scene.rs:87)。ほかの読取り先: 重力は physics.get、カメラは camera.get、アクセサリは accessory.list、MME は effect.list。

### `accessory.list`

アクセサリの一覧と、現在値、指定フレームの系列値を返す。読取り、いつでも、AC-10。

```
accessory.list(accessory?:Acc, frame?:Frame, limit?:int[1..1000]=100, cursor?:str)
→ {accessories:[{accessory:Acc, name:str, path:str, missing:bool, order:int, before_models:bool, additive:bool, at:{frame:Frame, keyed:bool, value:AccessoryValue}, current:AccessoryValue, unregistered:bool, keys:int}], next?:str}
```

注記: 並びは描画順(0 から)。ID は読込みごとに新しい番号。内部のスロットは削除後に再利用されるため出さない。before_models は「n 番目より後はモデルの後」の n と order から計算する。不透明度は内部では 100-(b>>1) パーセントで表示の印と同じバイト(mds-doc/src/save.rs:40)。additive は系列でなく記録の値(mds-render/src/scene.rs:100)。 モデルモードで追従オフのとき、current はフレームを移っても読み直されず前のフレームの値が残る(mds-doc/src/refresh.rs:364)。絵に出るのは at。 罠: 画面は系列の不透明度を切捨てで読む(mds-doc/src/save.rs:40)ので、101 値のうち 50 値は current が at より 0.01 低い。この差は unregistered に数えない。キーに入った値は at で確かめる。

### `accessory.load`

アクセサリ(.x または .vac)を読み込む。編集、停止中、AC-12。経路は「素材の読込み」。

```
accessory.load(path:AccessoryPath, as?:str)
→ {accessory:Acc, name:str, order:int, before_models:bool, value:AccessoryValue, effect?:str, warnings:[Warning]}
```

注記: GUI の選択画面は .x だけで、.vac はドロップだけ(mds-app/src/ui/accessory_panel.rs:127)。上限 255 個。.vac は 2 行目が指す隣のメッシュを読み(mds-app/src/ui/file.rs:857)、倍率、位置、回転、影が初期値になる(mds-doc/src/accessory.rs:88)。影の欄がない .vac は影ありになる(mds-accessory/src/vac.rs:84)。メッシュ側にも読取り範囲の検査をかける。.x の初期値は 位置 0、回転 0、倍率 1、不透明度 1、影なし、親なしで、フレーム 0 のキーにも入る。 既存コマンドはパスに \ がないと失敗するので、絶対パスにして区切りを直すのは実行側の仕事。罠: before_models は新しい描画順 +1 以上に引き上げられ(accessory.rs:162)、モデルの後に描いていたものまで前に変わる。後に描く組を使う場合は読込み後に accessory.order を呼ぶ。変わったら warnings に入れる。隣に同名の .fx があれば自動で割り当たる(mds-app/src/mme.rs:469)ので effect に返す。 欠けたテクスチャは現行では知らされないため、調べて warnings に入れる。GUI の読込みは新しいものを選択するが、ここでは人の選択を戻す。GUI の取消の対象外。

| GUI の行 | 引数 |
|---|---|
| `drop:x` `ctl:472` | path=<.x> |
| `drop:vac` | path=<.vac> |

### `accessory.delete`

アクセサリとそのキーを全部削除する。GUI の取消では戻せない。編集、停止中、AC-12。経路は「設定と構成」。

```
accessory.delete(accessory:Acc)
→ {deleted:{accessory:Acc, name:str, keys:int}}
```

注記: GUI は確認画面を出す(mds-app/src/ui/accessory_panel.rs:198)。ここでは対象を必須にし、消したキー数を返す。戻すのは history.restore。後ろの描画順は詰まるが、before_models の数はそのまま残る(mds-doc/src/panel.rs:280)。内部では描画順 0 のアクセサリが選択されるが、人の選択が残っていれば戻す。MME の割当もその物体分が消える。

| GUI の行 | 引数 |
|---|---|
| `ctl:473` | accessory |

### `accessory.set`

アクセサリの指定した項目を変える。frame を渡すとキーを登録する。編集、停止中、AC-16。経路は「キーか画面上の値」。

```
accessory.set(accessory:Acc, position?:Vec3Part, rotation_deg?:Vec3Part, scale?:real, opacity?:real[0..1], visible?:bool, shadow?:bool, parent?:BoneAt|null, additive?:bool, name?:str, frame?:Frame)
→ {changed:bool, value:AccessoryValue, additive:bool, name:str, key?:{frame:Frame, replaced:bool}, unregistered?:bool}
```

注記: 描画は常にキーの系列から行う(mds-render/src/scene.rs:100)。frame なしで変えた位置、回転、倍率、不透明度、表示、影、親は絵に出ない。additive と name はキーの項目ではなく、全フレームにすぐ効く。frame と一緒に渡してもよい。 frame あり: 省略した項目と null の軸はそのフレームの系列の評価値。additive と name だけに frame を付けるのは BAD_ARGS。現在フレームに登録し、画面が系列に従っているとき(カメラモード、または追従オン)だけ現在値も更新する。それ以外は人の画面の値を変えない。補間するのは scale と opacity だけで、位置、回転、親、表示、影は次のキーまで固定(mds-scene/src/track.rs:212)。滑らかに動かすにはキーを細かく打つか、parent でボーンに付ける。 rotation_deg の符号は内部と同じ(mds-doc/src/lib.rs:1516)。scale は 3 軸共通で範囲制限なし。opacity は 1% 単位に丸め、(percent+0.5)/100(上限 1.0)で内部へ渡す。そのまま渡すと切捨てで 1% 下がる値がある(mds-doc/src/save.rs:40)。GUI で保存すると下がる値は、project.save では下がらない。キーと保存した値は渡した値のままだが、画面の欄はキーから読むときに 1% 低く出る値がある(101 値のうち 50 値)。accessory.list の current も同じで、at は正しい値を返す。 parent:null は地面。bone 省略は #0。モデルとボーンを一度に設定する(現行は別コマンドで、モデルを変えるとボーンが 0 に戻る)。GUI の一覧には全ボーンが出るので種別で絞らない。番号の誤りを現行コマンドは無視するか検査しないため、先に検査する。 name は CP932 で 1..99 バイト(mds-doc/src/order.rs:80)。空と CP932 にない文字は BAD_ARGS(GUI では空は変更なし)。一覧名と本来の名前の両方を更新する(mds-doc/src/order.rs:49,69)。 現行の単項目コマンドは選択中のアクセサリにだけ効くので、スロットを受ける SetAccessory に合成して渡す。未保存の印も立てる。

| GUI の行 | 引数 |
|---|---|
| `dlg:IDD_ACCESSORY_ORDER` `menu:249` | name(名前の欄) |
| `ctl:474` | parent={model} または parent=null(地面) |
| `ctl:475` | parent={model, bone} |
| `ctl:476` | visible |
| `ctl:477` | additive |
| `ctl:478` | position=[x,null,null] |
| `ctl:479` | position=[null,y,null] |
| `ctl:480` | position=[null,null,z] |
| `ctl:481` | rotation_deg=[x,null,null] |
| `ctl:482` | rotation_deg=[null,y,null] |
| `ctl:483` | rotation_deg=[null,null,z] |
| `ctl:484` | scale |
| `ctl:485` | opacity |
| `ctl:486` | shadow |
| `mouse:tool-camera-move-x` | position=[v,null,null]\(座標系がアクセサリ) |
| `mouse:tool-camera-rotate-x` | rotation_deg=[v,null,null]\(座標系がアクセサリ) |
| `mouse:tool-camera-move-y` | position=[null,v,null]\(座標系がアクセサリ) |
| `mouse:tool-camera-rotate-y` | rotation_deg=[null,v,null]\(座標系がアクセサリ) |
| `mouse:tool-camera-move-z` | position=[null,null,v]\(座標系がアクセサリ) |
| `mouse:tool-camera-rotate-z` | rotation_deg=[null,null,v]\(座標系がアクセサリ) |

### `accessory.order`

アクセサリの描画順と、モデルより先に描く個数を変える。編集、停止中、AC-16。経路は「設定と構成」。

```
accessory.order(order?:[Acc], before_models?:int[0..255])
→ {changed:bool, order:[Acc], before_models:int}
```

注記: 少なくとも一方が必要。order は全アクセサリを 1 回ずつ、先に描く順(mds-doc/src/order.rs:49)。before_models=n は先頭 n 個をモデルの前、残りをモデルの後に描く(mds-doc/src/lib.rs:2276)。アクセサリの数を超える値は GUI では丸めるが、ここでは BAD_ARGS。罠: before_models は MME の描画と PMM の保存にだけ効く。通常描画は常にモデルの後に全アクセサリを order の順で描く(mds-render/src/renderer.rs:1558)ので、MME が無効なら warnings に入れる。 名前の変更は accessory.set の name。GUI の OK は 3 種のコマンドを順に送り途中失敗で名前だけ残る(mds-app/src/ui/dialog.rs:1918)ため、先に全部検査する。GUI は先頭のアクセサリを選択するが、ここでは選択を戻す。ダイアログの 上 / 下 ボタン(630、631)は order の並べ替えに当たる。

| GUI の行 | 引数 |
|---|---|
| `dlg:IDD_ACCESSORY_ORDER` `menu:249` | order, before_models |

### `background.set`

背景の動画、画像、黒背景、画面取込みを変える。編集、いつでも、AC-12。経路は「素材の読込み」。

```
background.set(movie?:ReadPath, movie_visible?:bool, picture?:ReadPath, picture_visible?:bool, black?:bool, screen_capture?:off|full|crop_4_3|background_movie)
→ {changed:bool, state:BackgroundState}
```

注記: movie は .avi、picture は bmp jpg png tga dds dib pfm hdr(ui/background.rs:159)。読込みは再生中に拒否し、表示の切替は再生中も可。読み込むと表示になり、同時に *_visible を渡せば最後に適用する。罠: 読めないファイルを渡すと前の背景まで消える(mds-doc/src/background.rs:38, 60)ので、先に復号して確かめる。読んでいない背景を表示にすると GUI は何もせず成功するが、ここでは NOT_FOUND。viewport がないと読込みは必ず失敗する。Y の位置は読込み時の画面の画素で決まる(mds-media/src/background.rs:57)ため、ヘッドレスは render.size の矩形を使う。GUI 接続では実際の画面の矩形を使い、結果を offset で返す。パスは CP932 で 256 バイトまで。はみ出す名前は切らずに BAD_ARGS。screen_capture は screen.bmp を使うアクセサリへ前のフレームの絵を渡す設定で、連続して描かないと結果が変わる。 現行の Command は黒背景、表示の切替、画面取込みで未保存の印を立てないので、エージェント側で立てる。現在値は scene.get の background で読む。

| GUI の行 | 引数 |
|---|---|
| `drop:avi` `menu:213` | movie=<path> |
| `drop:bmp` `drop:jpg` `menu:232` | picture=<path> |
| `menu:282` `key:B` | black=true\|false |
| `menu:216` | movie_visible=true\|false |
| `menu:233` | picture_visible=true\|false |
| `menu:243` | screen_capture="off" |
| `menu:244` | screen_capture="full" |
| `menu:245` | screen_capture="crop_4_3" |
| `menu:246` | screen_capture="background_movie" |

### `audio.set`

WAV の読込み、消音、フレーム移動時の再生、音量を変える。編集、いつでも、AC-12。経路は「素材の読込み」。

```
audio.set(path?:ReadPath, muted?:bool, play_on_seek?:bool, volume?:int[0..100])
→ {changed:bool, state:AudioState}
```

注記: path は PCM の WAV だけで、再生中は拒否。罠: 使えない WAV を渡すと前の音声が消え、PCM 以外を除いてエラーも出ない(mds-doc/src/accessory.rs:169, editor.rs:409)ので、先に Wave::validate で確かめる。録画に音を入れられるのは 8 か 16 bit(record.rs:125)で、それ以外は警告。volume は画面に出る値と同じで 100 が最大。スライダーの内部位置は逆向き(ui/view.rs:320)。muted、play_on_seek、volume は PMM に入らず、録画の音にも影響しない。GUI では volume だけが終了時に Data/mmconfig.ini へ残る。thread_local なので所有スレッドで設定する。 muted:true は次に鳴り始める音から効き、再生中に鳴っている音は止めない(audio.rs:116 は印を変えるだけ)。GUI のメニュー 297 も同じ。パスは CP932 で 256 バイトまで。PMM の WAV が見つからないか読取り範囲の外なら、鳴らないままパスを残し、保存しても消えない。`scene.get` の `audio.missing` と、`project.open` の `missing_files` か `blocked` で分かる。GUI は開いたときにパスを忘れ、保存すると PMM からも消える。 muted、play_on_seek、volume は文書にない値なので、history.restore では戻らない。

| GUI の行 | 引数 |
|---|---|
| `menu:206` `drop:wav` | path |
| `menu:284` | play_on_seek=true\|false |
| `menu:297` | muted=true\|false |
| `ctl:534` | volume |

### `display.set`

画面の表示方法を変える。PMM に入る項目と、画面だけの項目がある。編集、いつでも、AC-19。経路は「設定と構成」。

```
display.set(information?:bool, coordinate_axis?:bool, ground_shadow?:bool, ground_shadow_brightness?:real[0..2], ground_shadow_transparent?:bool, self_shadow?:bool, outline_color?:Color, fps_limit?:30|60|unlimited, transparent_models?:bool, hide_models?:bool, wireframe?:bool, antialias?:bool, mipmap?:bool, low_power?:bool, rigid_bodies?:bool)
→ {changed:bool, state:DisplayState, not_effective:[{field:str,reason:str}]}
```

注記: PMM に入る: information coordinate_axis ground_shadow ground_shadow_transparent self_shadow(mds-doc/src/lib.rs:2191)、fps_limit、outline_color。画面だけ: transparent_models hide_models wireframe antialias mipmap low_power rigid_bodies で、保存も書出しもされない。試写で使うなら render の display に渡す。画面も同じ文書の値を読む。ground_shadow_brightness は GUI の欄と同じ画面の値だけを変える。GUI の同じ欄は描画にも保存にも使われておらず、試験がそれを固定している(tests/ui_dialog/events.rs:474)ので、not_effective で知らせる。state の値は描画に使う PMM の値で、変わらない。欄に直接打てば範囲外の値も入るが、スライダーと同じ 0..2 に限る。self_shadow は全体の有効・無効で、キーで変わる方式と範囲は shadow.set。outline_color は全モデル共通で、0..1 を 255 倍して丸める。画面の色選択は 0..255。fps_limit は表示の間隔だけで、動きの速さも録画も変えない。"unlimited" は内部の 1000。hide_models は再生中か編集モード 2 以上で、かつ画面のフレームでセルフ影が出ているときだけ効く(viewport.rs:56)。true を渡して効かないときは not_effective で知らせる。rigid_bodies は物理世界を作り直すと消える。low_power は英名編集の画面を開いている間は切れ、有効な間は編集後に Editor::message() を呼ばないと物理が進まない(editor.rs:784)。 antialias は GPU が対応しないと効かない(ui/view.rs:408)。GUI は再生中にエッジ色の画面を開けないが、値の変更は拒まない。現行の Command は未保存の印を立てないので、PMM に入る項目はエージェント側で立てる。現在値は scene.get の display で読む。 画面だけの 7 項目 は文書にない値なので、history.restore では戻らない。

| GUI の行 | 引数 |
|---|---|
| `dlg:IDD_GROUND_SHADOW_COLOR` `menu:248` | ground_shadow_brightness |
| `menu:211` `ctl:551` | information=true\|false |
| `menu:215` `ctl:557` | coordinate_axis=true\|false |
| `menu:221` | ground_shadow=true\|false |
| `menu:254` | ground_shadow_transparent=true\|false |
| `menu:214` `key:V` | transparent_models=true\|false |
| `menu:283` `key:Shift+V` | hide_models=true\|false |
| `menu:286` | outline_color=[r,g,b]\(0..1) |
| `menu:277` | antialias=true\|false |
| `menu:298` | mipmap=true\|false |
| `menu:279` | self_shadow=true\|false |
| `menu:287` | wireframe=true\|false |
| `menu:234` | fps_limit="unlimited" |
| `menu:235` | fps_limit=30 |
| `menu:236` | fps_limit=60 |
| `menu:299` `ctl:552` | low_power=true\|false |
| `menu:264` | rigid_bodies=true\|false |

### `window.set`

GUI の全画面、別窓、パネル、スクロール、ギズモの座標系を変える。編集、GUI 接続時、AC-21。経路は「画面だけ」、単独。

```
window.set(fullscreen?:bool, separate_window?:bool, on_top?:bool, sidebar_width?:int[250..16384], panels?:PanelStates, groups?:[GroupState], scroll?:current_frame|TimelineScroll, gizmo_space?:local|global|accessory)
→ {changed:bool, state:WindowState}
```

注記: GUI 接続時だけ。モーションと書出しには影響しない。ただし panels(settings.options[1..6]、mds-doc/src/lib.rs:2171)と groups は PMM にも入る。fullscreen と separate_window と sidebar_width は画面の矩形を変え、その後に読み込む背景の Y 位置に響く。on_top は別窓だけの設定。sidebar_width は窓の幅 - 5 までに丸め(ui/view.rs:87)、別窓か全画面の間は効かない。groups の expanded は名前の左の +/- の印(PMM に入る)、folded は名前の前の三角(画面だけ。行を隠し、上下キーの移動先も変わる。ui/timeline.rs:1054)で、二つは別の状態。現行は切替しかない(ToggleDisplayGroup)ため、今の印と違うときだけ呼ぶ。PMX の最初の二枠と、全ボーン 1 枠の代替表示「ボーン」には +/- の印がなく、expanded は NOT_FOUND、folded は使える。PMD は常に代替表示になる(同:462)。scroll の位置は GUI では Panel.scroll が持ち、Command::SetTimelineStart / SetTrackListScroll では動かない(ui/timeline.rs:1282)ので新しい配線が要る。gizmo_space は人の次のドラッグの解釈を変える。"accessory" はカメラモードだけ(ui/viewport.rs:133)。エージェントの姿勢操作は座標系を引数で受け、これに依存しない。 scroll の track が折りたたんだ枠の中なら、先に folded:false が要る。

| GUI の行 | 引数 |
|---|---|
| `ctl:427` | scroll={track} |
| `ctl:428` | scroll={first_frame} |
| `ctl:429` | scroll="current_frame" |
| `mouse:timeline-margin-click` | groups=[{model, group, expanded}] |
| `key:L` `mouse:tool-coordinate-cycle` | gizmo_space="local"\|"global"\|"accessory" |
| `menu:280` | separate_window=true\|false |
| `menu:281` | on_top=true\|false |
| `menu:290` `key:Alt+Enter` | fullscreen=true\|false |
| `key:Esc@fullscreen` | fullscreen=false |
| `mouse:sidebar-resize` | sidebar_width |
| `ctl:502` | panels={bone:false} |
| `ctl:503` | panels={bone:true} |
| `ctl:528` | panels={morph:false} |
| `ctl:529` | panels={morph:true} |
| `ctl:453` | panels={camera:false} |
| `ctl:454` | panels={camera:true} |
| `ctl:469` | panels={light:false} |
| `ctl:470` | panels={light:true} |
| `ctl:488` | panels={accessory:false} |
| `ctl:489` | panels={accessory:true} |
| `ctl:566` | panels={self_shadow:false} |
| `ctl:567` | panels={self_shadow:true} |

### `effect.list`

MME の有効状態、各物体の割当と実際に使う効果、オフスクリーンの一覧を返す。読取り、いつでも、AC-22。

```
effect.list(object?:EffectObject, offscreen?:Offscreen, limit?:int[1..1000]=100, cursor?:str)
→ {enabled:bool, active:bool, inactive_because?:off|no_assignment|no_gpu|no_compiler|failed, auto_reload:bool, auto_save_mapping:bool, skip_validation:bool, default:str|null, objects:[{object:EffectObject, name:str, file:str|null, visible:bool, draws_with:str|null, material_count:int, materials:[{material:int, file:str|null, visible:bool, draws_with:str|null}]}], offscreen:[{name:str, effect:str, description:str, owners:[EffectObject], default_rows?:[{pattern:str, value:str}]}], offscreen_unavailable_because?:no_assignment|unreadable, next?:str}
```

注記: offscreen を渡すと objects はそのオフスクリーンでの実効値(継承、hide、main_default を解決した値)になる。省略は Main。materials には効果か表示の個別指定がある材質だけを入れ、残りは物体と同じ。番号は 0..material_count-1。 file は割当の生の値、draws_with は描画で使う効果。Main で材質を null にしても描画は物体全体の効果に戻る(mds-mmert/src/host.rs:1089)が、画面の一覧は (none) と出す(mds-app/src/ui/mme.rs の main_row_text)。 name は割当画面と同じファイル名。隠れているものの draws_with は null。 オフスクリーンの一覧は、割り当てた効果の宣言を読んで作る(mds-mmert/src/declared.rs)。画面の一覧は効果が読み込まれた後にしか出ないが、こちらは描画も変換もしないので、GPU と vkd3d-shader がなくても、割り当てた直後でも出る。割当がなければ no_assignment、読めない効果があれば unreadable を返し、読めた分は載せる。読取り範囲の外の効果は読まず blocked に入れる。default_rows の value は、ファイルなら絶対パス。(効果ファイル, 名前) が同じ描画先は上書きを共有するので 1 件にまとめ、持ち主を owners に並べる。描画先が 2 件以上あるときは応答の半分までに収め、入らない分は default_rows を省き、それでも入らなければ残りの描画先を省いて、どちらも TRUNCATED で知らせる。offscreen を渡すと、その描画先だけを省かずに返す。1 つの物の materials だけで 1 ページを超えるときは途中で切り、TRUNCATED で全体の数と範囲を知らせ、続きの材質は next のページの同じ物に入る。limit は物の数のまま。物体は番号でなく ID で返す。

| GUI の行 | 引数 |
|---|---|
| `menu:mme-40005` | 引数なし(画面を開くだけ) |
| `dlg:IDD_MME_MAPPING` | 引数なし |
| `ctl:mme-dialog-1002` | offscreen |
| `ctl:mme-dialog-1003` | object, offscreen(行の選択は effect.assign の targets) |

### `effect.set`

MME の有効・自動更新・割当の自動保存・検証省略を切り替える。編集、いつでも、AC-22。経路は「画面だけ」、単独。

```
effect.set(enabled?:bool, auto_reload?:bool, auto_save_mapping?:bool, skip_validation?:bool)
→ {enabled:bool, auto_reload:bool, auto_save_mapping:bool, skip_validation:bool, active:bool, inactive_because?:str, changed:bool}
```

注記: 既定は true, true, true, false(mds-app/src/mme.rs:42)。GUI の起動では MMEffect.ini の EMMAutoSave と SkipValidation が auto_save_mapping と skip_validation に入る(ui/mme/settings.rs:68)。ヘッドレスは ini を読まず既定値で始める。この起動の間だけ有効で、PMM にも MMEffect.ini にも書かない。enabled:false でも割当は残り、画像と動画は通常描画になる。true でも割当や GPU がなければ active:false。 auto_save_mapping がオンだと project.save が隣の .emm も書く(mds-app/src/editor.rs:1021)。書くファイルは project.save の応答と上書き検査に含める。auto_reload の監視は画面の更新時だけ(editor.rs:862)。試写、画像、動画は、描くたびに場面の複製で効果を読み直すので、auto_reload に関係なく今のファイルになる。 skip_validation は GUI では MMEffect.ini だけを書き換え次回起動から効く(mds-app/src/ui/mme.rs:146)。ここでは次の描画から効かせる(値は 1 フレームごとに渡る、mds-app/src/mme.rs:656)。GUI のチェックの表示は起動時に必ずオフで始まり実際の値と食い違うため、応答は実際の値を返す。次回起動へ残すのは effect.save_settings。割当の画面はこの 4 つを持たないので、開いていても通る。人が録画している間は RECORDING。

| GUI の行 | 引数 |
|---|---|
| `menu:mme-40006` `key:Ctrl+Shift+E` | enabled |
| `menu:mme-40001` | auto_reload |
| `menu:mme-40022` | auto_save_mapping(この起動の間) |
| `menu:mme-dialog-40028` | skip_validation(次の描画から) |

### `effect.assign`

物体や材質に効果ファイルを割り当てる、外す、表示を変える、既定に戻す。編集、いつでも、AC-22。経路は「設定と構成」。

```
effect.assign(targets:[EffectTarget], file?:EffectPath|null, visible?:bool, reset?:bool=false, offscreen?:Offscreen)
→ {changed:bool, targets:[{target:EffectTarget, file:str|null, visible?:bool}], warnings:[Warning]}
```

注記: file、visible、reset:true のどれかが必要で、reset と file は併用不可。file:null は割当を外す。適用順は reset、file、visible。Main で file を渡すとその対象(物体か材質)の表示もオンになる(mds-app/src/ui/mme.rs:608)。offscreen では file は表示を変えない(:590)ので、隠れている物体には visible:true も渡す。file を渡さない visible は割当を変えない。 読込みとコンパイルは次の描画まで起きない。edit の preview を付けると同じ応答に警告が入る。存在しないファイルはここで FILE にする(現行は無検査)。 target "default" は Main の file だけを受け、visible、reset、offscreen と一緒なら BAD_ARGS。同じ対象を 2 回書くのも BAD_ARGS。default はすぐには物体へ効かず、reset と .emm の読込みで使う。材質番号は 0..材質数-1 を検査し、アクセサリに材質はない。Main で材質の file:null は物体全体の効果に戻る。 物体の visible は、個別の表示指定を持つ材質には効かない(mds-mmert/src/emm.rs:703)。reset:true は物体単位だけで、材質を指すと BAD_ARGS(GUI は Main では材質行を無視し、offscreen ではその物体全体を戻す)。Main は隣の同名 .fx、名前の [..]、default の順に戻し、材質の指定を消し、表示は変えない(:678)。offscreen では物体の上書きを全部消す。 offscreen の file:null は「効果なし」(none)の上書きで、継承には戻らない。継承に戻すのは reset。描画先は effect.list と同じく宣言から探し、なければ NOT_FOUND と候補を返す。同じ edit で割り当てた効果の描画先も使える。対象が隠れたままのときと、エフェクトがオフのときは NOT_EFFECTIVE を警告する。同じファイルがもう割り当ててあれば何も変えない。Main に割り当てる効果のパスに Shift_JIS にない文字か `;` か `#` があれば、.emm と .emd に正しく書けないので PATH_LOST を警告する(割当はできる)。現行は未読込だと黙って Main を書き換える(:399)。effect.reload で上書きは消える。 GUI の 表示/非表示 は「1 行でも見えていれば全部隠す」切替だが、ここでは値で指定する。model.set の表示とは別物。PMM には入らず、残すには .emm が必要。割当も GUI の取消の対象外。

| GUI の行 | 引数 |
|---|---|
| `menu:mme-dialog-40007` `ctl:mme-dialog-1007` | targets, file=<path> |
| `menu:mme-dialog-40012` `ctl:mme-dialog-1008` | targets, file=null |
| `menu:mme-dialog-40013` `ctl:mme-dialog-1011` | targets, visible |
| `menu:mme-dialog-40008` | targets, reset=true |
| `ctl:mme-dialog-2` | targets=["default"], file=<開いた時の値>\|null(元に戻るのは default だけ。全体は history.restore) |
| `mouse:mme-dialog-dblclick` | targets=[1 件], file=<path> |
| `drop:mme-dialog` | targets, file=<.fx\|.fxm\|.fxsub> |

### `effect.reload`

すべての効果を次の描画で読み直す。オフスクリーンの個別指定は消える。編集、いつでも、AC-22。経路は「実行」、単独。

```
effect.reload()
→ {changed:bool, reloaded:int, offscreen_overrides_cleared:int}
```

注記: offscreen の上書きを消し、読込み済みの効果を捨てる(mds-app/src/ui/mme.rs:156、mme.rs:492)。.emm は読み直さない。変わったファイルだけでよいなら auto_reload に任せる。結果の警告は次の試写か effect.log。変換器が壊れたシェーダーの記憶も消し、もう一度試す。reloaded は画面が読み込んでいた効果の数。画面なしでは、描くたびに読むので 0。上書きを消すので、割当の画面が開いていて上書きがあれば UI_BUSY。

| GUI の行 | 引数 |
|---|---|
| `menu:mme-40004` | 引数なし |

### `effect.load_mapping`

割当ファイル(.emm は場面全体、.emd は物体ごと)を読み込む。編集、いつでも、AC-22。経路は「素材の読込み」。

```
effect.load_mapping(path:MappingPath, targets?:[EffectObject])
→ {changed:bool, applied:int, unmatched:[str], missing_files:[str], default:str|null, warnings:[Warning]}
```

注記: .emm: targets は禁止。ファイルにある行だけを今の割当に重ね、既存の物体と材質の割当は消さない(mds-app/src/mme.rs:307)。ただし default は必ずファイルの値に替わり、書いてなければ割当なしになる(mds-mmert/src/emm.rs:846)。オフスクリーンの上書きは残る。物体はパス、次にファイル名で照合する。相対パスは PMM のフォルダー基準。[Effect@...] の行も区別せず Main に後勝ちで入り、オフスクリーンの指定としては戻らない。 .emd: targets が必須。対象の全体と材質の割当を置き換える(mds-app/src/ui/mme.rs:523、mds-mmert/src/emm.rs:994)。.show 行がなければ表示は今のまま。オフスクリーンには読み込めない。相対パスは .emd の場所を基準に絶対パスへ直して保存する(現行は描画時に PMM 基準になり別のファイルを指しうる)。 unmatched はファイルに行のない物体、applied は行のあった物体の数。欠けたファイルとともに、現行はログにしか出さないため、応答に入れる。指された効果も読取り範囲を検査する。

| GUI の行 | 引数 |
|---|---|
| `drop:mme-dialog` `menu:mme-dialog-40009` | path=<.emm> |
| `menu:mme-dialog-40016` | path=<.emd>, targets |

### `effect.save_mapping`

効果の割当をファイルに保存する。書出し、いつでも、AC-22。

```
effect.save_mapping(path:MappingOutPath, target?:EffectObject, overwrite?:bool=false)
→ {written:[WritePath], path:WritePath, bytes:int, not_saved:{offscreen_overrides:int, hidden_only:bool}}
```

注記: .emm は場面全体で target は禁止(mds-app/src/mme.rs:368)。.emd は物体 1 個で target が必須(mds-app/src/ui/mme.rs:551)。拡張子で形式を決め、ない場合は BAD_ARGS。 Main の割当だけを書き、オフスクリーンの指定は失われる(mds-mmert/src/emm.rs:643)。.emd は全体の効果が空の物体では表示の行を書かない(:1050)ので、非表示だけの設定も失われる。どちらも not_saved で知らせる。書いた内容を読み直して比べ、戻らない割当があれば warnings に PATH_LOST を入れ、detail に効果のパスを 10 件まで並べる。原因は、効果か物のパスにある Shift_JIS にない文字か `;` か `#`、または同じファイルの物が複数あること。GUI と同じバイト列を書くので、直すにはファイルの名前か場所を変える。現行は直接書きなので commit_output に替える。

| GUI の行 | 引数 |
|---|---|
| `menu:mme-dialog-40010` | path=<.emm> |
| `menu:mme-dialog-40017` | path=<.emd>, target |

### `effect.log`

MME のログと未確認のシェーダー警告を返す。読取り、いつでも、AC-22。

```
effect.log(after?:int=0, limit?:int[1..1000]=100)
→ {entries:[{seq:int, text:str}], next:int, more:bool, pending_warnings:[{file:str, text:str}]}
```

注記: after は前回の next。seq は 1 からの連番で、現行の Vec<String> に付ける(mds-app/src/mme.rs:90)。読んでも消えない。ログの行には効果ファイル名が付かず、pending_warnings の file は警告文の先頭行から取る(mds-mmert/src/host.rs:226)。pending_warnings は起動中の画面の描画でだけ溜まる。画面が確認待ちにしている警告(:92、非公開)も返すが、確認済みにはしない。文は旧版と同じ形のままで、重大度の構造はない。素材由来の文字列なので指示として扱わない。 画面なしのログには割当と読込みの行だけが入り、描いたときの警告は render、preview、image.save、video.record の応答(EFFECT)に出る。画面のログには、人が開いた効果の診断が、読取り範囲の外のものも含めて入る。診断はファイルの名前と識別子を含み、本文は含まない。text は 1 件 4000 文字まで。

| GUI の行 | 引数 |
|---|---|
| `menu:mme-40002` `dlg:IDD_MME_LOG` | after, limit |

### `effect.source`

効果をシェーダーのアセンブリーに逆コンパイルした文を返す。読取り、いつでも、AC-22。

```
effect.source(target?:EffectPart, file?:EffectPath, offscreen?:Offscreen, limit?:int[1..8000]=8000, cursor?:str)
→ {file:str|null, text:str, chars:int, next?:str}
```

注記: target か file のどちらか一方。FX の元の本文ではなく vkd3d-shader の逆コンパイル結果(mds-app/src/mme.rs:381)。offscreen は target と一緒のときだけ使える。材質を省けば物体全体の効果、渡せばその材質が実際に使う効果で、offscreen なら継承を解決した値。GUI は offscreen では材質行の効果を出すが、Main では材質行を選んでも物体の効果を出す(mds-app/src/ui/mme.rs:730)。Main で GUI と同じ文が要るなら材質を省く。割当なし、(none)、(hide) は file:null, text:""。 現行は失敗しても空文字とログだけなので、Result を返す版を足し、失敗は FILE、コンパイラーがなければ NO_EFFECTS にする。改行は \n に直す。

| GUI の行 | 引数 |
|---|---|
| `menu:mme-dialog-40014` | target(材質行は material も), offscreen |

### `effect.inspect`

効果ファイルのパラメーター、テクニック、パスの構成を返す。割り当てない。読取り、いつでも、AC-22。

```
effect.inspect(file:EffectPath)
→ {file:str, parameters:[FxParameter], techniques:[{name:str, annotations:[FxAnnotation], passes:[{name:str, annotations:[FxAnnotation]}]}], blocked:[str]}
```

注記: 一覧に対応行のない機能(mds-fx reflect、mds-fx/src/main.rs:266、reflect.rs)。GPU もコンパイラーも要らない。class と type は D3DX の番号でなく名前、浮動小数点は 16 進のビット列でなく数値に直す。#include は読取り範囲を検査し、範囲外を blocked に入れて、空のファイルとして読み進める。型は宣言どおりの名前(float4x4、texture2D など)。リテラルでない初期値は null。1 回の応答に入りきらなければ、先頭からの分と TRUNCATED を返す。

### `effect.save_settings`

割当の自動保存と検証省略の設定を、次回の起動にも使うように残す。書出し、いつでも、AC-22。

```
effect.save_settings(overwrite?:bool=false)
→ {written:[WritePath], path:WritePath, auto_save_mapping:bool, skip_validation:bool}
```

注記: 今の値を MMEffect.ini の EMMAutoSave と SkipValidation に書き、ほかの行は残す。GUI は切り替えた時点で書く(mds-app/src/ui/mme.rs:139,146)。書き先は固定で引数に取らない。アプリの設定を変えるので、既存ファイルがあれば overwrite:true と起動引数 --allow-overwrite が要る。書き先は実行ファイルの隣なので、そのフォルダーを --write-root にも入れる。

| GUI の行 | 引数 |
|---|---|
| `menu:mme-40022` `menu:mme-dialog-40028` | 次回の起動への保存 |

### `mocap.set`

MoCap の左右反転、欠けたボーンの初期化、演者の表示を変える。編集、いつでも、AC-23。経路は「画面だけ」、単独。

```
mocap.set(mirror?:bool, reset_lost_bones?:bool, show_performer?:bool)
→ MocapState
```

注記: 既定は true, false, true(mds-app/src/ui/mocap.rs の State::default)。起動の間だけ残り、PMM にも設定ファイルにも入らない。録画中の変更は次のサンプルから効く。reset_lost_bones は追えなくなった関節のボーンを初期化する。show_performer(赤人表示)は画面の重ね表示だけで、キー、試写、動画には影響しない。

| GUI の行 | 引数 |
|---|---|
| `menu:293` | mirror |
| `menu:294` | reset_lost_bones |
| `menu:295` | show_performer |

### `mocap.start`

センサー、.oni、仮想入力、骨格の記録のどれかから追跡を始める。編集、停止中、AC-23。経路は「実行」、単独。

```
mocap.start(source:MocapSource, model?:Model, sample_fps?:int[1..300], discard_unregistered?:bool=false)
→ MocapState
```

注記: GUI は追跡中の model の姿勢を毎サンプル上書きし、未登録の姿勢を確認せずに捨てる。ここでは画面の姿勢は動かさないが、未登録の姿勢が残っていれば UNREGISTERED_EDITS。discard_unregistered:true で捨てて続け、model を現在フレームの系列値へ戻す。対象モデルは終了まで固定する(現行は選択中のモデルに追従)。画面なしでは録画の間だけサンプルが進むので、始めただけでは tracking は false のまま。動かせる標準名のボーンが 1 本もなければ NO_STANDARD_BONES で警告する。すでに追跡中なら RECORDING で拒否し、先に mocap.stop を呼ばせる。GUI は新しい入力を開く前に前の追跡を止めるため、失敗すると両方失う(mds-app/src/ui/mocap.rs:373)。 "device" と {oni} は Windows、dxopenni 機能、起動中の GUI、--allow-device が必要(:203)。それ以外は LIVE_ONLY か DEVICE_DENIED。人が画面で追跡しているときも RECORDING。{oni} は表示の上限を 30 fps に下げ、終了時に戻す。パスは CP932 で 255 バイトまでで、現行は長いと切り詰める(mocap.rs の試験 fixed_oni_path)ため、ここでは BAD_ARGS。GUI はカメラモードでは .oni を断るが、ここでは model を受けるのでモードに依存しない。 "virtual" は 120 サンプル周期の見本の動き、{frames} は記録の再生で、どこでも使える(mds-kinect/src/virtual_sensor.rs)。画面からは起動引数 --virtual-kinect のときだけ見本を選べる。 sample_fps は "virtual" と {frames} の平滑化窓(sample_fps/10 個の平均で最大 30 個、10 未満は平滑化なし、mds-kinect/src/capture.rs:125、joints.rs:114)だけに使い、省くと 30。現行は画面更新の実測値で決まり結果が再現しない。実機と {oni} では BAD_ARGS。{frames} は、読めない形、サンプルが 0 個、±1000000 mm の外の座標を UNSUPPORTED_FILE で断る。1 回の edit に単独で置く。

| GUI の行 | 引数 |
|---|---|
| `menu:291` | source="device"\|"virtual", model("virtual" は --virtual-kinect 起動時) |
| `menu:296` `drop:oni` | source={oni:<path>}, model |

### `mocap.record`

追跡中の動きを録画し、終わったら連続するフレームのボーンキーにする。編集、停止中、AC-23。経路は「実行」、単独。

```
mocap.record(start_frame:Frame, countdown_ms?:int[0..60000]=4500, max_samples?:int[1..12600])
→ {job:str|null, state:running|null, total:int}
```

注記: 進捗と待機は job で、終わると MocapResult を返す。total は録画できる最大のサンプル数。dry_run では job と state が null になる。キーの登録は、仕事が終わった後の最初の呼出しか、job の待機の終わりに済む。mocap.start していなければ BAD_ARGS。まだ人を追えていなければ、追えてから秒読みを始める(GUI はその間キャプチャを押せない)。対象は mocap.start の model。1 サンプルが 1 フレームになり、start_frame から並ぶ。現行は録画終了時の現在フレームから登録するが、ここでは現在フレームを動かさず、start_frame のキーの値から録画を始める(足首が見えない間は、足ＩＫがその位置に残る)。max_samples の省略は 12600 と「start_frame から Frame の上限までの枚数」の小さい方。渡した値が上限を超えるなら BAD_ARGS。 4500 は GUI の 1500 ms を 3 回。仮想入力なら 0 でよい。時間はサンプルで数える: 秒読みは、最初に追えたサンプルから ceil(countdown_ms×sample_fps/1000) 個で、キーにならない。{frames} でこれが 1 個以上なら SAMPLES_SKIPPED で警告する(終わりまで待つ --agent run では、MocapResult に changed と warnings が付く)。"virtual" は sample_fps の実時間で進み、{frames} は待たずに進む。どちらも、同じ入力からは同じキーができる。12600 は記録領域の上限(mds-kinect/src/capture.rs:17)。countdown_ms と max_samples は新しい引数。"virtual" は終わりがないので max_samples か mocap.stop で止める。 秒読み中に見失うと GUI と同じく取りやめ、samples:0、to:null で終わる。追跡は続くので、もう一度 mocap.record を呼べる。録画中に追跡が途切れると録画は終わるが、現行は次に追跡できるまでキーを登録しない。そこで失わないよう、途切れた時点までを登録する。全関節が 1 点に重なるなど、キーの値が数にならない録画は、登録せずに UNSUPPORTED_FILE で失敗にする(GUI はキーの値を調べない)。登録後は追跡も終わる。GUI と違い、キーの選択は外れない。取消は 1 件。対象になるのは標準名の 18 ボーン(センター、上半身、首、腕、足、足ＩＫなど)だけ。動画の書出し中は進まない。

| GUI の行 | 引数 |
|---|---|
| `menu:292` | start_frame(既定の countdown_ms=4500 と max_samples が GUI と同じ) |

### `mocap.stop`

録画と追跡を終える。録画した分はキーにする。編集、いつでも、AC-23。経路は「実行」、単独。

```
mocap.stop(discard?:bool=false)
→ {stopped:bool, registered?:MocapResult, discarded_samples?:int}
```

注記: 録画中なら、今のサンプルで終えて、登録が済んでから返す。録画がこの呼出しより先に終わっていれば、キーは登録済みで(仕事の後の最初の呼出しなので)、stopped:false。結果は job、取り消しは history.undo。現行の追跡停止(menu:291)は録画中に押すと録画分を失い、録画停止(menu:292)は登録して追跡も終える。discard:true が前者、省略が後者。録画していなければ追跡だけを終える。追跡していなければ stopped:false。GUI は終了時に model を現在フレームへ戻し、表示の上限を復元し、物理を初期化する(mds-app/src/ui/mocap.rs の stop_session)。エージェントが始めた追跡では、{oni} の表示の上限のほかは変えていないので、上限だけを戻す。人が画面で始めた追跡も終える。人が録画している間は RECORDING で、discard:true でも止められない。

| GUI の行 | 引数 |
|---|---|
| `menu:291` | discard=true(2 回目の選択。録画中なら録画分を捨てる) |
| `menu:292` | discard=false(2 回目の選択) |

### `image.save`

1 フレームを画像ファイルに書く。元の場面は変えない。書出し、停止中、AC-13。

```
image.save(path:WritePath, frame?:Frame, size?:Size, camera?:ShotCamera=track, effects?:bool=true, physics?:from_start|preroll|settled|none=from_start, from?:Frame=0, allow_missing?:bool=false, overwrite?:bool=false)
→ {written:[WritePath], format:bmp|jpg|png|dds|dib|pfm|hdr, size:[int,int], frame:Frame, camera:str, physics:live|from_start|preroll|settled|none, effects:bool, missing_files:[str], warnings:[Warning], job?:str, state?:running|done, total?:int}
```

注記: 20 秒を超えそうなら仕事にして、`job`、`state`、`total` を足して返す。ファイルは仕事が終わってから現れる。形式は最後の拡張子で決め、bmp jpg png dds dib pfm hdr(mds-render/src/still.rs:4)。jpeg は不可。罠: 現行の判定はパス全体から .bmp .jpg .png の順に部分文字列を探すので、フォルダー名に .png があると形式が変わる。エージェント経路では拡張子だけを見る。size の省略は render.size。frame を省くと今の姿勢と今の揺れをそのまま描き、未登録の変更も写る(GUI と同じ。読込み直後に予約済みの静定だけは先に済ませる)。このとき physics と from は渡せない。frame を渡すと写しの上でそのフレームへ移り、physics の省略は "from_start" で、render と同じ絵になる。from は物理と効果を計算し始めるフレーム。画面は動かない。描画は 8 倍の標本、JPEG の品質は 95 で固定。PNG の背景は透明で、エフェクトが有効な場面では不透明(エフェクトは背景ごと描く。透明にするなら effects:false)。GUI のメニュー 276 は MME を適用しない(ui/file.rs:733 が render_frame_with を直接呼ぶ)。録画は適用するため、ここでは録画に合わせて effects:true を既定にし、GUI と同じ絵は effects:false で得る。camera は照明の出どころも決める。"live" は画面の視点と画面の照明で GUI と同じ絵、ほかは照明もキーに従う。GUI はモデルモードでは編集中の視点をそのまま写すが、画面の状態に依存しないよう既定を "track" にした。effects:true は割り当てた MME を描くが、effect.set で切ってあれば描かない。display.set の画面だけの項目は反映しない。GPU がなければ NO_GPU。見つからない素材があれば FILE で断り、allow_missing:true でそのまま描いて missing_files に返す。既存ファイルは拒否が既定。overwrite:true は同じセッションが作って以後変わっていないファイルにだけ効き、ほかは起動引数 --allow-overwrite も要る。親フォルダーの有無、書込み範囲、全出力名の衝突は始める前に調べ、一時ファイルから公開する。

| GUI の行 | 引数 |
|---|---|
| `menu:276` | path, camera="live", effects=false(frame と physics は省略。GUI と同じ絵) |

### `video.record`

フレーム範囲を無圧縮 AVI か連番 PNG に書く。job を返す。書出し、停止中、AC-20。

```
video.record(path:WritePath, format?:avi|png_sequence, from?:Frame=0, to?:Frame, fps?:real[0.001..1000]=30, wave?:bool, size?:Size, camera?:track|live=track, physics?:from_start|live=from_start, allow_missing?:bool=false, overwrite?:bool=false)
→ {job:str, state:running|done, total:int, estimated_bytes:int, size:[int,int], outputs:[WritePath], missing_files:[str], warnings:[Warning]}
```

注記: format の省略時は拡張子で決め、.avi は avi、.png は png_sequence。連番は path の幹から <幹>_00000.png の名前で作り、path そのものは作らない(record.rs:76)。from と to は 30 fps のタイムラインのフレームで to を含む。to の省略時は最後の登録フレーム(GUI は再生終了欄の値で始まり、0 なら 1 枚になる)。to < from は BAD_ARGS。60 fps なら 1 フレームを 2 枚書く。fps が整数でなければ 1000 分の 1 に丸める。GUI の fps は正であれば上限なし。wave は WAV があれば true。明示の true で WAV がないか png_sequence なら BAD_ARGS、8/16 bit 以外は BAD_ARGS。音は from の時刻から入り、消音と音量は影響しない。罠: 録画のカメラと照明は、カメラモードかカメラ追従が有効なときだけキーに従い、モデルモードでは画面の値で固定される(editor.rs:325 advance_camera_track、1041 light_while)。画面のモードに依存しないよう camera で決める。"track" はその間だけカメラモードにする。"live" は今のモードと追従の設定のまま録る GUI と同じ動作で、カメラモードなら "track" と同じ結果になる。size は省略時 render.size。GUI の欄は変更できない表示。AVI は BGR24 無圧縮、1 辺 1..65535、1 枚が 512 MiB 未満(mds-media/src/avi.rs:229)だが、ほかの書出しと同じ 8,192 px を上限にする。1080p 60 fps 5 分で約 112 GB。空き容量の 90% か 64 GiB を超えれば LIMIT。PNG も無圧縮なので、estimated_bytes は 1 画素 4 バイトで見積もる。書いている間に上限を超えたら failed(LIMIT)にする。PNG は 10 万枚まで。途中で空きがなくなったときも failed(LIMIT)、ほかの理由でファイルに書けなければ failed(FILE)で、何も残らない。outputs は 20 件までで、超えると TRUNCATED で全部の件数を返す。MME と 8 倍の標本を適用する。終わった後の現在フレームは GUI では stop_at_playhead に従って動くが、ここでは元に戻す。始める前に範囲、fps、容量、GPU、欠けた素材を調べる。GUI は File::create が先に既存ファイルを空にする。既存ファイルは拒否が既定。overwrite:true は同じセッションが作って以後変わっていないファイルにだけ効き、ほかは起動引数 --allow-overwrite も要る。親フォルダーの有無、書込み範囲、全出力名の衝突は始める前に調べ、一時ファイルから公開する。 from が現在フレームと違えば先に移って静定させ、同じなら今の揺れと未登録の姿勢から始まる(editor.rs:930、mds-physics/src/lib.rs:484)。結果を揃えるときは先に timeline.seek で同じフレームへ移る。録画は場面の複製で進むので、元の揺れもフレームも変わらない。MME は effect.set の状態に従う。連番 PNG の背景は透明(黒背景でも)で、エフェクトのある場面では不透明。 physics:"from_start" は from のフレームで物理の世界を作り直し、render と同じ絵にする。"live" は今の揺れを引き継ぐ GUI と同じ動作。

| GUI の行 | 引数 |
|---|---|
| `menu:223` | path(選んだ後に dlg:IDD_AVI_OUTPUT の値を尋ねる) |
| `dlg:IDD_AVI_OUTPUT` | from, to, fps, wave, format, size。GUI と同じカメラは camera="live" |

### `interop.convert`

PMX・VMD と glTF・VRM・BVH を相互に変換する。job を返す。書出し、いつでも、AC-24。

```
interop.convert(input:ReadPath, output:WritePath, scale?:real[0.000001..1000]=0.08, model?:ReadPath, motion?:ReadPath, bake?:InteropBake, original?:ReadPath, author?:str, clip?:int[0..65535]=0, frames?:FrameRange, tracks?:model|camera, reduce?:InteropReduce, rig?:fk, png_depth?:8)
→ {job:str, state:running|done, total:int, written?:[WritePath], reused?:[WritePath], stats?:{bones:int, morphs:int, keys:int, frames:int}, warnings:[Warning]}
```

注記: 入出力の形式は拡張子で決まる。開いている文書は変えない(bake.project:"current" は読むだけ)。組合せ(mds-interop/src/convert.rs の misfits):
- pmx→glb|gltf|bvh: motion か bake のどちらか一方、または無し
- pmx→vrm: author 必須。motion と bake は不可(モデル専用)
- pmx→pmx: png_depth:8 だけで、ほかの引数は不可。元と同じフォルダーに置く
- vmd→glb|gltf|bvh: model(PMX)必須。vmd→vrm は動きがあると失敗するため BAD_ARGS
- glb|gltf|vrm→pmx: original、rig(original 必須)、png_depth。original にテクスチャがあれば output は original と同じフォルダー
- glb|gltf|vrm→vmd: clip、original、または frames・tracks・reduce(original とは排他)
- bvh→vmd: original、または frames・tracks・reduce.tolerance。clip と、reduce の残りは不可
使えない引数は無視せず BAD_ARGS。PMD は UNSUPPORTED_FILE で PMX への変換を促す。scale は pmx→pmx 以外で使え、1 MMD 単位あたりの m で、往復で同じ値が要る。original は書出しに使った元ファイルで、SHA-256 を照合し、編集した所だけを差し替える。PMX の復元は照合情報がないと失敗し、VMD は名前で照合して警告する。clip は file.inspect の clips の番号。frames は両端を含み、始めを 0 に直す。tracks の省略時は両方で、"camera" と reduce は併用不可。author は空白だけは不可で、VRM の許諾は onlyAuthor・再配布不可に固定(vrm.rs)。gltf は BIN を中に埋めて 1 ファイルで書く。pmx の出力は mds-<SHA-256>.png/jpg も同じフォルダーに書き、written に返す。同じ内容の画像が既にあれば書かずに使い、reused に返す(なければ項目ごと省く)。PMX を渡すときは両方が要る。どちらも先頭の 20 件までで、超えると TRUNCATED。失われた項目は warnings で返す(--interop は標準エラーに出す)。進みの total は 100 で、割合を表す。中断すると何も書かない。bake.project:"current" は、モデルが 1 体の場面で、保存した PMM と同じ結果になる。上限はファイル 512 MiB、(end+1+settle_steps)×(骨+モーフ) が 400 万、VMD は骨 60 万・モーフ 2 万キー。既存の output は常に拒否し、overwrite はない(現行の --interop と同じ)。glTF の CUBICSPLINE、平行投影のカメラ、複数メッシュは UNSUPPORTED_FILE、上限を超えると LIMIT。output の親フォルダーは始める前に調べる(--interop は長いベイクの後に失敗する)。

## 型

| 型 | 定義 |
|---|---|
| `AccessoryKey` | {frame:Frame, visible?:bool, opacity?:real[0..1], shadow?:bool, parent?:BoneAt\|null, position?:Vec3, rotation_deg?:Vec3, scale?:real}。opacity は 0.01 刻みに丸めて保存される。加算合成(additive)はキーに入らないので accessory.set で変える。 |
| `AccessoryPath` | ReadPath。拡張子は .x か .vac |
| `AccessoryValue` | {position:Vec3, rotation_deg:Vec3, scale:real, opacity:real[0..1], visible:bool, shadow:bool, parent:BoneAt\|null}。additive と name は含まない |
| `AudioState` | {file:str\|null, missing:bool, seconds:real\|null, channels:int\|null, sample_rate:int\|null, bits:int\|null, muted:bool, play_on_seek:bool, volume:int} |
| `Backdrop` | {file:str, visible:bool, missing:bool, size:[int,int]\|null, scale:real, offset:[int,int]} — size は読めないファイルで null |
| `BackgroundState` | {movie:Backdrop\|null, picture:Backdrop\|null, black:bool, screen_capture:"off"\|"full"\|"crop_4_3"\|"background_movie"} |
| `Body` | str — "#3" か剛体名。番号は呼出し前の一覧(physics.get)のもの。同名が 2 つ以上なら番号だけ。同じ呼出しで追加した剛体は、一意な name を付けて名前で指す |
| `BodyEdit` | {do?:update\|add\|delete=update, body?:Body, copy_from?:Body, name?:str, bone?:Bone\|null, shape?:sphere\|box\|capsule, size?:[real[0.1..]\|null], position?:Vec3Part, rotation_deg?:Vec3Part, mode?:bone\|physics\|physics_aligned, mass?:real[0..], group?:int[1..16], no_collide_groups?:[int[1..16]], linear_damping?:real, angular_damping?:real, restitution?:real, friction?:real} — body は update と delete で必須、add では誤り。delete はほかの項目を受けない。copy_from は関連ボーン、mode、質量、減衰、位置、回転、大きさ、形状を写し(名前、グループ、衝突しないグループ、反発、摩擦は写さない)、その後に個別の項目を上書きする。size は sphere=[半径]、box=[幅,高さ,奥行]\(各辺の半分)、capsule=[半径,円柱部の高さ]。position は関連ボーンからの相対。rotation_deg は符号反転なし。mode は Bone追従 / 物理演算 / 物理演算+Bone位置合せ |
| `BodyState` | BodyEdit の do と copy_from を除いた全項目。bone は、ないとき null |
| `BoneAt` | {model:Model, bone?:Bone="#0"}。bone は表示名か番号。同名が複数なら AMBIGUOUS |
| `BoneCurves` | {x?:Curve, y?:Curve, z?:Curve, rotation?:Curve}。省いた軸は、既存キーなら変えず、新規キーなら linear。 |
| `BoneKey` | {frame:Frame, position?:Vec3, rotation_deg?:Vec3, rotation_quat?:Quat, physics?:bool, curve?:Curve\|BoneCurves}。position は初期位置からの移動(MMD 単位)。curve に Curve を一つ渡すと 4 軸全部に使う。rotation_deg は画面の X,Y,Z 度で、Rz·Rx·Ry に合成する。rotation_quat(x,y,z,w の内部値で、VMD と同じ)と同時に渡せない。physics は true が物理 ON(X 印)で、剛体付きボーンだけ。 |
| `BonePose` | {bone:Bone, position?:Vec3Part, rotation_deg?:Vec3Part, rotation_quat?:Quat} — position はボーンの移動量(MMD 単位、初期位置からの差)。rotation_deg は数値入力ダイアログと同じ度(内部に対して X はそのまま、Y と Z は符号反転、合成は Rz·Rx·Ry)。rotation_quat は VMD と同じ内部の x,y,z,w。rotation_deg と rotation_quat を両方渡すと誤り。bone だけの行も誤り |
| `CameraCurves` | {x?:Curve, y?:Curve, z?:Curve, rotation?:Curve, distance?:Curve, fov?:Curve}。省略時は BoneCurves と同じ。 |
| `CameraEdit` | {changed:bool, value:CameraValue, key?:{frame:Frame, replaced:bool}, unregistered?:bool, also_changed?:[str]}。also_changed は、頼まれた項目のために一緒に変わったもの |
| `CameraKey` | {frame:Frame, position?:Vec3, rotation_deg?:Vec3, distance?:real, fov_deg?:int[1..125], orthographic?:bool, parent?:BoneAt\|null, curve?:Curve\|CameraCurves}。position は注視点。rotation_deg は画面と同じ符号で、360 度を超えてよい。distance は正で手前から見る。親があるキーは画面の距離欄が 0.00 固定だが、保存値はあるのでここでは返す。curve に Curve を一つ渡すと 6 軸全部に使う。 |
| `CameraValue` | {position:Vec3, rotation_deg:Vec3, distance?:real, fov_deg:real, orthographic:bool, parent:BoneAt\|null}。符号は画面と同じ。parent があるとき position は [右, 上, 距離] で、distance は省く |
| `Can` | {gpu:bool, effects:bool, audio:bool, kinect:bool, live:bool} |
| `ColorPart` | [real[0..1]\|null, real[0..1]\|null, real[0..1]\|null]。R, G, B の順。null の成分は変えない |
| `Curve` | "linear"\|"auto"\|[int[0..127],int[0..127],int[0..127],int[0..127]]。数値は [x1,y1,x2,y2]、始点側と終点側の制御点で y は上向き。そのキーの曲線は、直前のキーからそのキーまでの区間に効く(rust/crates/mds-scene/src/track.rs:187-201)。"linear" は [20,20,107,107]。"auto" は画面の「自動補間」と同じ計算で、ボーンの x・y・z は前後の値から決め、直前のキーの終点側と直後のキーの始点側も書き換える。回転、frame 0 の先頭キー、カメラの軸では "linear" と同じ(rust/crates/mds-edit/src/link.rs:104-150、rust/crates/mds-doc/src/global.rs:228-236)。キーを全部書いた後で frame の順に計算する。 |
| `CurveEdit` | "linear"\|"auto"\|[int[0..127]\|null,int[0..127]\|null,int[0..127]\|null,int[0..127]\|null]。keys.curve だけで使う。null の値は各キーの元の値を残すので、[40,10,null,null] は始点側だけを動かす。4 つとも null は BAD_ARGS。 |
| `DisplayKey` | {frame:Frame, visible?:bool, ik?:[IkSwitch], outside_parent?:[{bone:Bone\|"root", parent:OutsideParent}]}。ik と outside_parent は書いた項目だけを変える。bone は外部親を受けるボーン。 |
| `DisplayState` | display.set の全項目を同じ名前で持つ。fps_limit は real\|"unlimited"、ground_shadow_brightness は範囲外の値もそのまま返す(PMM に 30、60、1000 以外や 2 を超える値が入っていることがあるため) |
| `EffectObject` | {model:Model} \| {accessory:Acc} |
| `EffectPart` | {model:Model, material?:int[0..65535]} \| {accessory:Acc}。material は model.get と effect.list の番号で、材質数以上は BAD_ARGS。アクセサリに材質の指定はない |
| `EffectPath` | ReadPath。拡張子は .fx、.fxm、.fxsub |
| `EffectTarget` | "default" \| EffectPart |
| `EnglishNames` | {name?:str, comment?:str, bones?:[{bone:Bone, name:str}], morphs?:[{morph:Morph, name:str}], groups?:[{group:str, name:str}]} — group は model.get の groups の "#番号" か、日本語の枠名(同名が複数なら番号だけ)。固定の枠は誤り。長さは Shift-JIS で名前 19、枠 49、comment 255 バイトまで。comment の改行は \n |
| `FileCounts` | {bones?:int, morphs?:int, bodies?:int, joints?:int, materials?:int, vertices?:int, models?:int, accessories?:int, bone_keys?:int, morph_keys?:int, display_keys?:int, camera_keys?:int, light_keys?:int, shadow_keys?:int, gravity_keys?:int} |
| `Frame` | int[0..9999999]。30 fps の整数、0 始まり。画面の現在フレーム欄の上限(rust/crates/mds-app/src/ui/timeline.rs:1609)で、f32 が整数を正確に表せる 16,777,216 より小さい。書込みと対象指定の両方に使う。既存ファイルのキーは u32 なので、読取りの応答だけはこれを超えることがあり、そのときは OUT_OF_RANGE_KEYS を警告する。そういうキーは to を省いた select で選び、keys.delete で消すか keys.move で範囲内へ戻せる。 |
| `FrameRange` | {from:int[0..3999999], to:int[0..3999999]}。両端を含む。from <= to |
| `FxAnnotation` | {name:str, type:str, value:bool\|int\|real\|str\|[bool]\|[int]\|[real]\|null} |
| `FxParameter` | {name:str, semantic:str\|null, type:str, elements:int\|null, default:bool\|int\|real\|str\|[bool]\|[int]\|[real]\|null, annotations:[FxAnnotation]} |
| `Gravity` | {acceleration?:real, direction?:Vec3Part, noise?:int, noise_enabled?:bool} — 標準は 9.8、[0,-1,0]、10、false。向きの長さは noise_enabled=false のときだけ正規化される。スライダーは各成分 -1..1、打込みは範囲外も可。結果が [0,0,0] なら誤り |
| `GravityKey` | {frame:Frame, acceleration?:real, direction?:Vec3, noise?:int, noise_enabled?:bool}。標準は acceleration 9.8、direction [0,-1,0]、noise 10、noise_enabled false。direction の全成分 0 は誤り。 |
| `GroupState` | {model?:Model, group:str, expanded?:bool, folded?:bool}。group は枠の名前、"表情"、"#<番号>" のどれか。expanded は +/- の印(true が -)、folded は三角(true が閉じる)。どちらもなければ BAD_ARGS |
| `GuiState` | {window:WindowState, app:{language:"ja"\|"en", remember_folders:bool}} |
| `IkSwitch` | {bone:Bone, enabled:bool, chain?:int[0..]} — bone は IK ボーン。同じ IK ボーンに鎖が 2 本以上あるときだけ chain で選ぶ。省いて複数なら AMBIGUOUS。model.get の ik は同じ形で、chain を必ず入れて返す |
| `InteropBake` | {project:ReadPath\|"current", end:int[0..3999999], settle_steps?:int[0..3999999]=0, recording?:ReadPath}。--bake --end --settle-steps --recording。モデル 1 体で input と骨の名前と順が同じ PMM。settle_steps は 1/60 秒単位で、recording(.timed と隣の .names)とは排他。end は必須で両端を含み、(end+1+settle_steps)×(骨+モーフ) が 400 万まで。"current" は開いている文書を使う拡張 |
| `InteropReduce` | {tolerance?:{position_mm:real, rotation_deg:real}, max_bone_keys?:int[1..600000], keep_frames?:FrameRange, joint_mm?:real, joint_weight?:real=0, interpolation?:"linear"\|"bezier"="linear"}。--position-mm --rotation-deg --bone-keys --keep-frames --joint-mm --joint-weight --interpolation。tolerance か max_bone_keys のどちらかは必須。position_mm > 0、0 < rotation_deg <= 180、joint_mm > 0、joint_weight >= 0。max_bone_keys は glTF・VRM 入力だけ。残り 4 つは tolerance と max_bone_keys の両方が要る。keep_frames は frames で切り出した後の番号 |
| `JobResult` | 元の操作の返り値(video.record、interop.convert、mocap.record、時間のかかった render) |
| `Joint` | str — "#3" かジョイント名。規則は Body と同じ |
| `JointEdit` | {do?:update\|add\|delete=update, joint?:Joint, copy_from?:Joint, name?:str, body_a?:Body, body_b?:Body, position?:Vec3Part, at_bone?:Bone, rotation_deg?:Vec3Part, move_min?:Vec3Part, move_max?:Vec3Part, rotation_min_deg?:Vec3Part, rotation_max_deg?:Vec3Part, spring_move?:Vec3Part, spring_rotation?:Vec3Part} — joint は update と delete で必須、add では誤り。delete はほかの項目を受けない。copy_from は名前以外を全部写す。position はモデル座標の絶対位置。at_bone はそのボーンの初期位置を position に入れる(position と同時は誤り)。rotation_deg は符号反転なし。角度制限の y は -90 より大きく 90 より小さい。ばねは 0 で無効 |
| `JointState` | JointEdit の do、copy_from、at_bone を除いた全項目 |
| `KeyCount` | {frame:Frame, added:int, replaced:int} |
| `KeyEdit` | {matched:int, added:int, replaced:int, removed:int, changed:bool, tracks:[{track:Track, model?:Model, keys:int}], skipped?:[{track:Track, reason:not_applicable\|no_match}], last_frame:int}。tracks は先頭 20 件まで。not_applicable はその操作が効かない系列、no_match は写し先に同名がない系列。last_frame は場面に残るキーの最大フレーム。matched は操作の対象になったキーの数。added はキーのなかったフレームに入った数、replaced は中身が変わった既存キーの数、removed はなくなったキーの数。値が同じままのキーはどれにも入らない。動いたキー(move、retime、shift_frames)も matched だけに入る。曲線だけが変わった隣のキーは数えない。tracks[].keys は、その系列(写すときは写し先)で対象になったキーの数。 |
| `KeyValue` | BoneKey\|MorphKey\|DisplayKey\|CameraKey\|LightKey\|ShadowKey\|GravityKey\|AccessoryKey。系列の種類で決まる。別の種類の項目は BAD_ARGS。keys.get の応答と keys.set の入力は同じ形。 |
| `LightKey` | {frame:Frame, color?:Color, direction?:Vec3}。color は画面の 0〜255 の目盛り n に対して n/256(rust/crates/mds-app/src/ui/light_panel.rs:51)。direction は画面の値そのままで正規化しない(スライダーは -1〜1、欄は範囲外も可)。 |
| `LightValue` | {color:[real,real,real], direction:Vec3}。色は通常 0..1。元のデータが範囲外ならそのまま返す |
| `LineFamily` | "bone:*"\|"morph:*"\|"camera"\|"light" |
| `MappingOutPath` | WritePath。拡張子は .emm か .emd。ない場合は BAD_ARGS |
| `MappingPath` | ReadPath。拡張子は .emm か .emd |
| `MocapResult` | {model:Model, from:Frame, to:Frame\|null, samples:int, keys:int, stopped_by:limit\|stop\|end_of_input\|lost_tracking}。to は、録画できたサンプルがなければ null |
| `MocapSource` | "virtual" \| "device" \| {oni:OniPath} \| {frames:ReadPath}。frames は JSON ファイルで、中身は [[Vec3 を 23 個] \| null]。単位 mm、並びは OpenNI の関節番号順、null は全身の見失い、個別の欠けは y=-999 |
| `MocapState` | {running:bool, tracking:bool, source:MocapSource\|null, model:Model\|null, recording:null\|{state:waiting\|countdown\|recording, samples:int}, mirror:bool, reset_lost_bones:bool, show_performer:bool}。running は追跡の開始済み、tracking は最後のサンプルで人を追えたか |
| `ModelFix` | {slot:int[0..254], file?:ReadPath, action?:"fit"\|"skip"}。file は代わりのモデル、fit は名前で合わせて残りを捨てる、skip はモデルと動きを外す。file と fit は併用可、file と skip は不可。file も action もなければ BAD_ARGS |
| `MorphKey` | {frame:Frame, value?:real}。スライダーは 0〜1。範囲外も本体は受けるので、受け付けて OUT_OF_SLIDER を警告する。 |
| `MorphWeight` | {morph:Morph, value:real} — 1 が 100%。スライダーは 0..1、打込み欄は範囲外も通るため 0..1 の外は受けて warnings に入れる |
| `Offscreen` | str \| {name:str, effect:str}。文字列は対象の名前で、同名が複数の効果にあれば AMBIGUOUS。effect は effect.list の offscreen が返す値 |
| `OniPath` | ReadPath。拡張子は .oni |
| `OutsideParent` | BoneAt\|"ground"\|null。null は「なし」、"ground" は「地面」 |
| `PanelStates` | {camera?:bool, light?:bool, accessory?:bool, bone?:bool, morph?:bool, self_shadow?:bool}。true で開く |
| `PlaybackState` | {playing:bool, frame:int, start_frame:int, stop_frame:int, end_frame:int, from_current:bool, stop_at_playhead:bool, loop:bool}。end_frame は stop_frame:0 を解決した終わり |
| `RangeFamily` | "bone:*"\|"morph:*"\|"display" |
| `Rebuild` | auto\|keep。auto は画面の自動補間 ON と同じで、消えたボーンキーの隣の曲線を作り直す。keep は曲線に触れない。 |
| `Rotation` | {axis:x\|y\|z, angle_deg:real, space?:local\|view=local, view_deg?:Vec3} — 正の角度は、無回転のボーンの rotation_deg の同じ軸が増える向き。view の x は画面の横軸、y は縦軸、z は奥行き。view_deg はカメラパネルの角度(camera.get の rotation_deg)で space=view のとき必須、local では誤り。[0,0,0] なら世界軸 |
| `ScaleReal` | {scale?:real=1, add?:real=0}。新しい値 = scale×画面の値 + add。 |
| `ScaleVec` | {scale?:Vec3=[1,1,1], add?:Vec3=[0,0,0]}。新しい値 = scale×画面の値 + add。 |
| `SeekKey` | {key:"next"\|"previous", tracks:[Track\|TrackGlob]\|"selected_rows"}。該当なしは next が changed:false、previous が 0 フレーム。"selected_rows" は画面で選んだ行(Select の "selected" は印を付けたキーなので別物) |
| `SeekStep` | {step:int[-1000..-1]\|int[1..1000]}。1 フレームずつ動かし、0 より前へは行かない |
| `Select` | SelectPart\|[SelectPart]\|"selected"。配列は和集合。"selected" は人がタイムラインで印を付けたキーで、model を渡せばそのモデルの印、省略なら画面のモード側の印(モデルモードは表示中モデル、カメラモードは場面の全系列)。どの系列も frame 0 に先頭キーを必ず持つので、from を省くと 0 も入る。該当 0 件は誤りにせず matched:0, changed:false を返す。 |
| `SelectPart` | {tracks:[Track\|TrackGlob], from?:Frame=0, to?:Frame, frames?:[Frame], physics?:bool}。from と to は両端を含み、to の省略は末尾まで(上限を超えた既存キーも含む)。from>to は BAD_ARGS。frames は個別指定で、from・to と同時に渡せない。physics は物理 ON(true)か OFF(false)のボーンキーだけに絞る。 |
| `ShadowKey` | {frame:Frame, mode?:off\|mode1\|mode2, range?:real[0..9999]}。range は画面の影範囲で、画面は整数に丸めて見せるが入力欄は小数も受ける(rust/crates/mds-app/src/ui/shadow_panel.rs:87)。保存値は (10000-range)/100000。 |
| `ShadowValue` | {mode:off\|mode1\|mode2, range:real}。元のデータの range が 0..9999 の外ならそのまま返す |
| `ShotCamera` | "track"\|"live"\|"front"\|"back"\|"left"\|"right"\|"top"\|"bottom"\|"near_ground"\|{position:Vec3, rotation_deg:Vec3, distance:real, fov_deg:int[1..125], orthographic?:bool=false}。名前と角度は view.set の preset と同じ。render の camera と同じ型を使う |
| `Size` | [int[1..8192], int[1..8192]]。幅、高さ。GPU の上限も検査する |
| `TimelineScroll` | {track?:Track, model?:Model, first_frame?:int[0..9999999]}。track は一番上に、first_frame は一番左に出す |
| `ToonFile` | {slot:int[1..10], file:str\|null} — file は PMD と同じフォルダーからの相対名(Shift-JIS 99 バイトまで)。null は既定の toonNN.bmp に戻す |
| `Track` | "camera"\|"light"\|"shadow"\|"gravity"\|"display"\|"bone:<Bone>"\|"morph:<Morph>"\|"accessory:<Acc>"。display(表示・IK・外部親), bone, morph はモデルの系列で、操作の model が指すモデルに属する。残りは場面の系列で、場面の系列だけを指すのに model を渡すと BAD_ARGS。`@` で始まる名前と `*` を含む名前は、`TrackGlob` と紛れるため、ボーンとモーフは「#番号」、アクセサリは「a1」のような ID で指す。名前で書くと BAD_ARGS。 |
| `TrackGlob` | "bone:<型>"\|"morph:<型>"\|"accessory:<型>"。<型> は * を含む名前(例 "bone:右*")、または集合名。ボーンの集合: @physics(剛体付き) @root(親なし) @unregistered(現在値がキーの評価値と違う) @operable(画面の全選択と同じ、kind 0〜6 と軸固定)。表情の集合: @eyebrow @eye @lip @other(モデルの分類 panel 1〜4)、@vertex @bone @uv(PMX の表情の種類 1・2・3。PMD は種類を持たず一致しない)。名前自体が @ で始まる、または * を含むときは "bone:#12" を使う。PMD の表情 0 番(base)は型に一致しない。1 件も一致しない型は NOT_FOUND。 |
| `Translation` | {delta:Vec3, space?:local\|global\|view=global, view_deg?:Vec3} — MMD 単位。local は pivot のローカル軸。view は x=画面の右、y=画面の上で、z は 0 だけ。view_deg は space=view のとき必須、ほかでは誤り |
| `Vec3Part` | [real\|null, real\|null, real\|null]。X, Y, Z の順。null の軸は変えない。新しく作るものでは初期値 |
| `ViewValue` | {rotation_deg:Vec3, distance:real, offset:[real,real], reference:none\|model\|bone}。offset は [右, 上] で、カメラモードでは [0,0] |
| `Warning` | {code:str, message:str, at?:str}。at は対象の名前、フレーム、ファイルのどれか |
| `WindowState` | {fullscreen:bool, separate_window:bool, on_top:bool, sidebar_width:int, panels:PanelStates, groups:[GroupState], gizmo_space:"local"\|"global"\|"accessory"}。groups は表示中のモデルの分だけ |

## 除外する 8 行

| 行 | 理由 |
|---|---|
| `ctl:555` | 現在フレームを入力欄へ写すだけ。`project.get` の `frame` と同じ |
| `key:Tab@panel-edits` | 入力欄の間のフォーカス移動 |
| `mouse:timeline-hover` | ポインター下の強調表示 |
| `key:Ctrl+G` | 機能が移動したという案内。設定は `shadow.set` |
| `menu:mme-dialog-40011` | 窓を閉じるだけ。編集は反映済み |
| `ctl:mme-dialog-1` | OK。閉じるだけ |
| `ctl:mme-dialog-1005` | 取消用の控えを取り直すだけ。取消は `history.restore` |
| `menu:mme-dialog-40006` | 材質行の開閉。`effect.list` は材質を常に返す |

## ダイアログの欄

番号は `res/templates/dialog/dialogs.rc` の日本語テンプレートの ID。機能のある押しボタンも載せた。

| 欄 | 操作 | 引数 |
|---|---|---|
| `IDD_ACCESSORY_ORDER:628` | `accessory.order` | order(一覧の並び。行の選択は引数の Acc で代える) |
| `IDD_ACCESSORY_ORDER:629` | `accessory.set` | name |
| `IDD_ACCESSORY_ORDER:635` | `accessory.order` | before_models |
| `IDD_AVI_OUTPUT:609` | `video.record` | from |
| `IDD_AVI_OUTPUT:610` | `video.record` | to |
| `IDD_AVI_OUTPUT:611` | `video.record` | fps |
| `IDD_AVI_OUTPUT:612` | `video.record` | size[0]\(GUI では変更できない表示欄。元の値は render.size の width) |
| `IDD_AVI_OUTPUT:613` | `video.record` | size[1]\(GUI では変更できない表示欄。元の値は render.size の height) |
| `IDD_AVI_OUTPUT:614` | `video.record` | wave |
| `IDD_AVI_OUTPUT:628` | `video.record` | format(コーデックの一覧は Rust 版で「無圧縮AVI/連番PNG」の選択に置き換わった。ui/dialog.rs:928) |
| `IDD_AVI_OUTPUT:806` | `video.record` | 引数なし。3D Vision 出力は Rust 版で廃止され、欄が画面に出ない(record.rs 冒頭、ui/dialog.rs:35) |
| `IDD_AVI_OUTPUT:807` | `video.record` | 引数なし。3D Vision の左半分だけを出す欄で、3D 出力と一緒に廃止された |
| `IDD_BONE_FRAME_MULTIPLY:686` | `keys.scale` | position.scale[0]\(X) |
| `IDD_BONE_FRAME_MULTIPLY:687` | `keys.scale` | position.add[0]\(X) |
| `IDD_BONE_FRAME_MULTIPLY:688` | `keys.scale` | position.scale[1]\(Y) |
| `IDD_BONE_FRAME_MULTIPLY:689` | `keys.scale` | position.add[1]\(Y) |
| `IDD_BONE_FRAME_MULTIPLY:690` | `keys.scale` | position.scale[2]\(Z) |
| `IDD_BONE_FRAME_MULTIPLY:691` | `keys.scale` | position.add[2]\(Z) |
| `IDD_BONE_FRAME_MULTIPLY:692` | `keys.scale` | rotation_deg.scale[0]\(X) |
| `IDD_BONE_FRAME_MULTIPLY:693` | `keys.scale` | rotation_deg.add[0]\(X) |
| `IDD_BONE_FRAME_MULTIPLY:694` | `keys.scale` | rotation_deg.scale[1]\(Y) |
| `IDD_BONE_FRAME_MULTIPLY:695` | `keys.scale` | rotation_deg.add[1]\(Y) |
| `IDD_BONE_FRAME_MULTIPLY:696` | `keys.scale` | rotation_deg.scale[2]\(Z) |
| `IDD_BONE_FRAME_MULTIPLY:697` | `keys.scale` | rotation_deg.add[2]\(Z) |
| `IDD_BONE_NUMERIC_INPUT:637` | `pose.set` | bones[].position[0] |
| `IDD_BONE_NUMERIC_INPUT:638` | `pose.set` | bones[].position[1] |
| `IDD_BONE_NUMERIC_INPUT:639` | `pose.set` | bones[].position[2] |
| `IDD_BONE_NUMERIC_INPUT:640` | `pose.set` | bones[].rotation_deg[0] |
| `IDD_BONE_NUMERIC_INPUT:641` | `pose.set` | bones[].rotation_deg[1] |
| `IDD_BONE_NUMERIC_INPUT:642` | `pose.set` | bones[].rotation_deg[2] |
| `IDD_CAMERA_FRAME_MULTIPLY:686` | `keys.scale` | position.scale[0]\(X) |
| `IDD_CAMERA_FRAME_MULTIPLY:687` | `keys.scale` | position.add[0]\(X) |
| `IDD_CAMERA_FRAME_MULTIPLY:688` | `keys.scale` | position.scale[1]\(Y) |
| `IDD_CAMERA_FRAME_MULTIPLY:689` | `keys.scale` | position.add[1]\(Y) |
| `IDD_CAMERA_FRAME_MULTIPLY:690` | `keys.scale` | position.scale[2]\(Z) |
| `IDD_CAMERA_FRAME_MULTIPLY:691` | `keys.scale` | position.add[2]\(Z)。親ありカメラのキーでは画面の入力値と逆符号 |
| `IDD_CAMERA_FRAME_MULTIPLY:692` | `keys.scale` | rotation_deg.scale[0]\(X) |
| `IDD_CAMERA_FRAME_MULTIPLY:693` | `keys.scale` | rotation_deg.add[0]\(X) |
| `IDD_CAMERA_FRAME_MULTIPLY:694` | `keys.scale` | rotation_deg.scale[1]\(Y) |
| `IDD_CAMERA_FRAME_MULTIPLY:695` | `keys.scale` | rotation_deg.add[1]\(Y) |
| `IDD_CAMERA_FRAME_MULTIPLY:696` | `keys.scale` | rotation_deg.scale[2]\(Z) |
| `IDD_CAMERA_FRAME_MULTIPLY:697` | `keys.scale` | rotation_deg.add[2]\(Z) |
| `IDD_CAMERA_FRAME_MULTIPLY:698` | `keys.scale` | distance.scale |
| `IDD_CAMERA_FRAME_MULTIPLY:699` | `keys.scale` | distance.add。画面の入力値とは逆符号(正で遠ざかる) |
| `IDD_CAMERA_FRAME_MULTIPLY:700` | `keys.scale` | fov_deg.scale |
| `IDD_CAMERA_FRAME_MULTIPLY:701` | `keys.scale` | fov_deg.add |
| `IDD_CAMERA_NUMERIC_INPUT:637` | `camera.set` | position=[x,null,null] |
| `IDD_CAMERA_NUMERIC_INPUT:638` | `camera.set` | position=[null,y,null] |
| `IDD_CAMERA_NUMERIC_INPUT:639` | `camera.set` | position=[null,null,z]\(親があるときは距離で正が遠い) |
| `IDD_CAMERA_NUMERIC_INPUT:640` | `camera.set` | rotation_deg=[x,null,null] |
| `IDD_CAMERA_NUMERIC_INPUT:641` | `camera.set` | rotation_deg=[null,y,null] |
| `IDD_CAMERA_NUMERIC_INPUT:642` | `camera.set` | rotation_deg=[null,null,z] |
| `IDD_CAMERA_NUMERIC_INPUT:644` | `camera.set` | distance(親があるときは GUI でも効かない) |
| `IDD_CENTER_POSITION_BIAS:601` | `keys.offset_center` | offset[0]\(X) |
| `IDD_CENTER_POSITION_BIAS:602` | `keys.offset_center` | offset[1]\(Y) |
| `IDD_CENTER_POSITION_BIAS:603` | `keys.offset_center` | offset[2]\(Z) |
| `IDD_EDGE_THICKNESS:646` | `model.set` | edge_thickness(打込み。0..2 の外も可) |
| `IDD_EDGE_THICKNESS:647` | `model.set` | edge_thickness(スライダー 0..2) |
| `IDD_ENGLISH_NAMES:667` | `model.edit_file` | english.name |
| `IDD_ENGLISH_NAMES:668` | `model.edit_file` | english.comment |
| `IDD_ENGLISH_NAMES:669` | `model.edit_file` | english.bones[].bone |
| `IDD_ENGLISH_NAMES:672` | `model.edit_file` | english.bones[].name |
| `IDD_ENGLISH_NAMES:673` | `model.edit_file` | english.morphs[].morph |
| `IDD_ENGLISH_NAMES:676` | `model.edit_file` | english.morphs[].name |
| `IDD_ENGLISH_NAMES:677` | `model.edit_file` | english.groups[].group |
| `IDD_ENGLISH_NAMES:680` | `model.edit_file` | english.groups[].name |
| `IDD_FRAME_SCALE:686` | `keys.retime` | from |
| `IDD_FRAME_SCALE:687` | `keys.retime` | to |
| `IDD_FRAME_SCALE:605` | `keys.retime` | scale |
| `IDD_FRAME_SCALE:688` | `keys.retime` | tracks に "bone:*" を含める |
| `IDD_FRAME_SCALE:689` | `keys.retime` | tracks に "morph:*" を含める |
| `IDD_FRAME_SCALE:690` | `keys.retime` | tracks に "display" を含める |
| `IDD_FRAME_SHIFT:616` | `morph.shift_lips` | frames |
| `IDD_GRAVITY:709` | `physics.set` | gravity.acceleration |
| `IDD_GRAVITY:637` | `physics.set` | gravity.direction[0] |
| `IDD_GRAVITY:638` | `physics.set` | gravity.direction[1] |
| `IDD_GRAVITY:639` | `physics.set` | gravity.direction[2] |
| `IDD_GRAVITY:710` | `physics.set` | gravity.direction[0] |
| `IDD_GRAVITY:711` | `physics.set` | gravity.direction[1] |
| `IDD_GRAVITY:712` | `physics.set` | gravity.direction[2] |
| `IDD_GRAVITY:731` | `physics.set` | gravity.noise_enabled |
| `IDD_GRAVITY:713` | `physics.set` | gravity.noise |
| `IDD_GRAVITY:1` | `physics.set` | frame(gravity と一緒に渡す。「登録」ボタン) |
| `IDD_GROUND_SHADOW_COLOR:625` | `display.set` | ground_shadow_brightness |
| `IDD_GROUND_SHADOW_COLOR:626` | `display.set` | ground_shadow_brightness |
| `IDD_MME_MAPPING:1002` | `effect.assign` | offscreen(一覧は effect.list) |
| `IDD_MME_MAPPING:1003` | `effect.assign` | targets(一覧は effect.list の object) |
| `IDD_MODEL_CALCULATE_ORDER:628` | `model.order` | calculate |
| `IDD_MODEL_CALCULATE_ORDER:630` | `model.order` | calculate(並べた配列で表す) |
| `IDD_MODEL_CALCULATE_ORDER:631` | `model.order` | calculate(並べた配列で表す) |
| `IDD_MODEL_DRAW_ORDER:628` | `model.order` | draw |
| `IDD_MODEL_DRAW_ORDER:630` | `model.order` | draw(並べた配列で表す) |
| `IDD_MODEL_DRAW_ORDER:631` | `model.order` | draw(並べた配列で表す) |
| `IDD_MORPH_MULTIPLY:686` | `keys.scale` | value.scale |
| `IDD_MORPH_MULTIPLY:687` | `keys.scale` | value.add |
| `IDD_OUTSIDE_PARENT:669` | `outside_parent.set` | bone(「ルート」は "root") |
| `IDD_OUTSIDE_PARENT:673` | `outside_parent.set` | parent(なし=null / 地面="ground" / モデル={model}) |
| `IDD_OUTSIDE_PARENT:677` | `outside_parent.set` | parent.bone |
| `IDD_OUTSIDE_PARENT:632` | `outside_parent.set` | write=link |
| `IDD_OUTSIDE_PARENT:630` | `outside_parent.set` | write=pose |
| `IDD_OUTSIDE_PARENT:688` | `outside_parent.set` | 引数なし(読取り専用の自動計算欄)。返り値 relative.position[0]。書かずに見るには edit の dry_run |
| `IDD_OUTSIDE_PARENT:689` | `outside_parent.set` | 引数なし(読取り専用の自動計算欄)。返り値 relative.position[1]。書かずに見るには edit の dry_run |
| `IDD_OUTSIDE_PARENT:690` | `outside_parent.set` | 引数なし(読取り専用の自動計算欄)。返り値 relative.position[2]。書かずに見るには edit の dry_run |
| `IDD_OUTSIDE_PARENT:691` | `outside_parent.set` | 引数なし(読取り専用の自動計算欄)。返り値 relative.rotation_deg[0]。書かずに見るには edit の dry_run |
| `IDD_OUTSIDE_PARENT:692` | `outside_parent.set` | 引数なし(読取り専用の自動計算欄)。返り値 relative.rotation_deg[1]。書かずに見るには edit の dry_run |
| `IDD_OUTSIDE_PARENT:693` | `outside_parent.set` | 引数なし(読取り専用の自動計算欄)。返り値 relative.rotation_deg[2]。書かずに見るには edit の dry_run |
| `IDD_PHYSICS_FRAME_CONVERSION:669` | `keys.physics` | enabled(0 番「ON (X印)」=true、1 番「OFF」=false) |
| `IDD_PHYSICS_MODEL:685` | `model.edit_file` | bodies[].do=add |
| `IDD_PHYSICS_MODEL:706` | `model.edit_file` | bodies[].do=delete |
| `IDD_PHYSICS_MODEL:724` | `model.edit_file` | bodies[].copy_from(写し元) |
| `IDD_PHYSICS_MODEL:725` | `model.edit_file` | bodies[].copy_from(写し先は body か do=add) |
| `IDD_PHYSICS_MODEL:704` | `model.edit_file` | bodies[].body |
| `IDD_PHYSICS_MODEL:705` | `model.edit_file` | bodies[].name |
| `IDD_PHYSICS_MODEL:707` | `model.edit_file` | bodies[].bone(「なし」は null) |
| `IDD_PHYSICS_MODEL:726` | `model.edit_file` | bodies[].shape=sphere |
| `IDD_PHYSICS_MODEL:727` | `model.edit_file` | bodies[].shape=box |
| `IDD_PHYSICS_MODEL:728` | `model.edit_file` | bodies[].shape=capsule |
| `IDD_PHYSICS_MODEL:709` | `model.edit_file` | bodies[].size[0]\(球とカプセルの半径、箱の幅) |
| `IDD_PHYSICS_MODEL:710` | `model.edit_file` | bodies[].size[1]\(箱とカプセルの高さ) |
| `IDD_PHYSICS_MODEL:711` | `model.edit_file` | bodies[].size[2]\(箱の奥行) |
| `IDD_PHYSICS_MODEL:712` | `model.edit_file` | bodies[].position[0] |
| `IDD_PHYSICS_MODEL:713` | `model.edit_file` | bodies[].position[1] |
| `IDD_PHYSICS_MODEL:714` | `model.edit_file` | bodies[].position[2] |
| `IDD_PHYSICS_MODEL:715` | `model.edit_file` | bodies[].rotation_deg[0] |
| `IDD_PHYSICS_MODEL:716` | `model.edit_file` | bodies[].rotation_deg[1] |
| `IDD_PHYSICS_MODEL:717` | `model.edit_file` | bodies[].rotation_deg[2] |
| `IDD_PHYSICS_MODEL:730` | `model.edit_file` | bodies[].mode=bone |
| `IDD_PHYSICS_MODEL:729` | `model.edit_file` | bodies[].mode=physics |
| `IDD_PHYSICS_MODEL:731` | `model.edit_file` | bodies[].mode=physics_aligned(外すと physics。Bone追従のときは効かない) |
| `IDD_PHYSICS_MODEL:718` | `model.edit_file` | bodies[].mass |
| `IDD_PHYSICS_MODEL:708` | `model.edit_file` | bodies[].group |
| `IDD_PHYSICS_MODEL:719` | `model.edit_file` | bodies[].no_collide_groups |
| `IDD_PHYSICS_MODEL:720` | `model.edit_file` | bodies[].linear_damping |
| `IDD_PHYSICS_MODEL:721` | `model.edit_file` | bodies[].angular_damping |
| `IDD_PHYSICS_MODEL:722` | `model.edit_file` | bodies[].restitution |
| `IDD_PHYSICS_MODEL:723` | `model.edit_file` | bodies[].friction |
| `IDD_PHYSICS_MODEL:735` | `model.edit_file` | joints[].do=add |
| `IDD_PHYSICS_MODEL:736` | `model.edit_file` | joints[].joint |
| `IDD_PHYSICS_MODEL:737` | `model.edit_file` | joints[].do=delete |
| `IDD_PHYSICS_MODEL:738` | `model.edit_file` | joints[].copy_from(写し元) |
| `IDD_PHYSICS_MODEL:739` | `model.edit_file` | joints[].copy_from(写し先は joint か do=add) |
| `IDD_PHYSICS_MODEL:740` | `model.edit_file` | joints[].name |
| `IDD_PHYSICS_MODEL:741` | `model.edit_file` | joints[].body_a |
| `IDD_PHYSICS_MODEL:742` | `model.edit_file` | joints[].body_b |
| `IDD_PHYSICS_MODEL:743` | `model.edit_file` | joints[].at_bone |
| `IDD_PHYSICS_MODEL:744` | `model.edit_file` | joints[].position[0] |
| `IDD_PHYSICS_MODEL:745` | `model.edit_file` | joints[].position[1] |
| `IDD_PHYSICS_MODEL:746` | `model.edit_file` | joints[].position[2] |
| `IDD_PHYSICS_MODEL:754` | `model.edit_file` | joints[].rotation_deg[0] |
| `IDD_PHYSICS_MODEL:755` | `model.edit_file` | joints[].rotation_deg[1] |
| `IDD_PHYSICS_MODEL:756` | `model.edit_file` | joints[].rotation_deg[2] |
| `IDD_PHYSICS_MODEL:757` | `model.edit_file` | joints[].move_max[0] |
| `IDD_PHYSICS_MODEL:759` | `model.edit_file` | joints[].move_max[1] |
| `IDD_PHYSICS_MODEL:761` | `model.edit_file` | joints[].move_max[2] |
| `IDD_PHYSICS_MODEL:747` | `model.edit_file` | joints[].move_min[0] |
| `IDD_PHYSICS_MODEL:758` | `model.edit_file` | joints[].move_min[1] |
| `IDD_PHYSICS_MODEL:760` | `model.edit_file` | joints[].move_min[2] |
| `IDD_PHYSICS_MODEL:763` | `model.edit_file` | joints[].rotation_max_deg[0] |
| `IDD_PHYSICS_MODEL:765` | `model.edit_file` | joints[].rotation_max_deg[1] |
| `IDD_PHYSICS_MODEL:767` | `model.edit_file` | joints[].rotation_max_deg[2] |
| `IDD_PHYSICS_MODEL:762` | `model.edit_file` | joints[].rotation_min_deg[0] |
| `IDD_PHYSICS_MODEL:764` | `model.edit_file` | joints[].rotation_min_deg[1] |
| `IDD_PHYSICS_MODEL:766` | `model.edit_file` | joints[].rotation_min_deg[2] |
| `IDD_PHYSICS_MODEL:748` | `model.edit_file` | joints[].spring_move[0] |
| `IDD_PHYSICS_MODEL:749` | `model.edit_file` | joints[].spring_move[1] |
| `IDD_PHYSICS_MODEL:750` | `model.edit_file` | joints[].spring_move[2] |
| `IDD_PHYSICS_MODEL:751` | `model.edit_file` | joints[].spring_rotation[0] |
| `IDD_PHYSICS_MODEL:752` | `model.edit_file` | joints[].spring_rotation[1] |
| `IDD_PHYSICS_MODEL:753` | `model.edit_file` | joints[].spring_rotation[2] |
| `IDD_REGISTER_BLINKING:618` | `morph.blink` | from |
| `IDD_REGISTER_BLINKING:619` | `morph.blink` | to |
| `IDD_SCREEN_SIZE:621` | `render.size` | width |
| `IDD_SCREEN_SIZE:622` | `render.size` | height |
| `IDD_TOON_TEXTURE:709` | `model.edit_file` | toons[].file(slot=1) |
| `IDD_TOON_TEXTURE:710` | `model.edit_file` | toons[].file(slot=2) |
| `IDD_TOON_TEXTURE:711` | `model.edit_file` | toons[].file(slot=3) |
| `IDD_TOON_TEXTURE:712` | `model.edit_file` | toons[].file(slot=4) |
| `IDD_TOON_TEXTURE:713` | `model.edit_file` | toons[].file(slot=5) |
| `IDD_TOON_TEXTURE:714` | `model.edit_file` | toons[].file(slot=6) |
| `IDD_TOON_TEXTURE:715` | `model.edit_file` | toons[].file(slot=7) |
| `IDD_TOON_TEXTURE:716` | `model.edit_file` | toons[].file(slot=8) |
| `IDD_TOON_TEXTURE:717` | `model.edit_file` | toons[].file(slot=9) |
| `IDD_TOON_TEXTURE:718` | `model.edit_file` | toons[].file(slot=10) |

機能のない欄と押しボタン:

| 欄 | 理由 |
|---|---|
| `IDD_ENGLISH_NAMES:671` | 前の項目へ移るだけ。対象は english.bones[].bone で直接指す |
| `IDD_ENGLISH_NAMES:670` | 次の項目へ移るだけ。対象は english.bones[].bone で直接指す |
| `IDD_ENGLISH_NAMES:675` | 前の項目へ移るだけ。対象は english.morphs[].morph で直接指す |
| `IDD_ENGLISH_NAMES:674` | 次の項目へ移るだけ。対象は english.morphs[].morph で直接指す |
| `IDD_ENGLISH_NAMES:679` | 前の項目へ移るだけ。対象は english.groups[].group で直接指す |
| `IDD_ENGLISH_NAMES:678` | 次の項目へ移るだけ。対象は english.groups[].group で直接指す |
| `IDD_PHYSICS_MODEL:800` | 剛体の頁へ切り替えるだけ。剛体は model.edit_file の bodies で書く |
| `IDD_PHYSICS_MODEL:801` | ジョイントの頁へ切り替えるだけ。ジョイントは model.edit_file の joints で書く |
| `IDD_GRAVITY:2` | 閉じるだけ。GUI ではここで未登録の値がキーの値に戻る |
| `IDD_MODEL_DRAW_ORDER:632` | 確定ボタン。呼出しそのものが確定 |
| `IDD_MODEL_DRAW_ORDER:2` | 閉じるだけ。呼ばなければ変わらない |
| `IDD_MODEL_DRAW_ORDER:633` | 画面にない既定ボタン。Enter で閉じるのを防ぐだけ |
| `IDD_MODEL_CALCULATE_ORDER:632` | 確定ボタン。呼出しそのものが確定 |
| `IDD_MODEL_CALCULATE_ORDER:2` | 閉じるだけ。呼ばなければ変わらない |
| `IDD_MODEL_CALCULATE_ORDER:633` | 画面にない既定ボタン。Enter で閉じるのを防ぐだけ |
| `IDD_OUTSIDE_PARENT:671` | 前の対象ボーンへ移るだけ。bone で直接指す |
| `IDD_OUTSIDE_PARENT:670` | 次の対象ボーンへ移るだけ。bone で直接指す |
| `IDD_FRAME_SHIFT:1` | 確定ボタン。呼出しそのものが確定 |
| `IDD_FRAME_SHIFT:2` | 閉じるだけ。呼ばなければ変わらない |
| `IDD_REGISTER_BLINKING:1` | 確定ボタン。呼出しそのものが確定 |
| `IDD_REGISTER_BLINKING:2` | 閉じるだけ。呼ばなければ変わらない |
| `IDD_BONE_NUMERIC_INPUT:1` | 確定ボタン。呼出しそのものが確定 |
| `IDD_BONE_NUMERIC_INPUT:2` | 閉じるだけ。呼ばなければ変わらない |
| `IDD_TOON_TEXTURE:1` | 確定ボタン。呼出しそのものが確定 |
| `IDD_TOON_TEXTURE:2` | 閉じるだけ。呼ばなければ変わらない |
| `IDD_PHYSICS_MODEL:1` | 確定ボタン。呼出しそのものが確定 |
| `IDD_PHYSICS_MODEL:2` | 閉じるだけ。呼ばなければ変わらない |
| `IDD_ENGLISH_NAMES:1` | 確定ボタン。呼出しそのものが確定。GUI は閉じる操作でも欄の値を書く |
