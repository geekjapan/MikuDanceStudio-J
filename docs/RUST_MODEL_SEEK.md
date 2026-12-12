# モデルのフレーム移動と再生の照合

## 通常の回帰試験

リポジトリの `rust` ディレクトリで実行する。旧版や Windows DLL、C++ コンパイラーは不要。

```sh
cargo +1.95.0 test --locked -p mds-pose --lib --test model_frame_seek
cargo +1.95.0 test --locked -p mds-doc --test model_seek --test model_visibility
cargo +1.95.0 test --locked -p mds-formats --lib --test pmm1
```

- `mds-pose/tests/model_frame_seek.rs` は線形補間の 880 件と乗算後の丸めを確認する。旧来の期待値は変更していない。
- `mds-pose/tests/common/seek_replay.rs` は `keys` の単体試験として、実際の曲線を使った単発シークと連続再生を調べる。テスト時だけ補間と物理通知の呼び出しを記録する。通知前のボーンを採取してから通常の剛体切り替えを実行する。
- `mds-doc/tests/model_seek.rs` は選択外のモデルも含め、表示状態がフレーム変更後の文書と保存した PMM の両方に反映されることを調べる。

## 表示状態と再生カーソル

旧 `SeekModelFrame` は表示キーと一致すればそのキー、途中なら直前、末尾を越えれば最後のキーの `visible` を `ModelRecord::loadComplete` に書く。旧 `src/window/ui_frame_step.cpp` は全モデルに適用し、`src/io/pmm_save.cpp` はこの値を保存する。Rust は表示キーで IK と外部親を更新する際に表示フラグを取りこぼしていた。

旧版で表示キーを 0、10、30 フレームに置き、モデル A は 1、0、1、B は 0、1、0 とした。初期表示は共に 1。10、11、29、30、31、50、7、0、19、1 の順に移動すると、10 以上 30 未満では A、B が `[0, 1]`、ほかは `[1, 0]` になる。修正前の Rust は最初の 10 で `[1, 1]` だった。修正後は文書と PMM の読み戻しの双方が一致する。

単発シークは再生カーソルを初期化しない。例えば構成 0、物理モード 3 で 50 フレームに初期化すると、表示・モーフ・ボーンのカーソルは `2`、`[4,5]`、`[6,7,8]` で全て停止する。7 にシークすると剛体はボーン追従になるがカーソルは停止したまま。7 で再初期化するとカーソルは `1`、`[2,3]`、`[3,4,5]` に移り、再生で 30 に到達すると同じボーンの剛体が元のモード 1 と 2 に別々に戻る。

### PMM の表示バイトを解釈する時点

旧 `src/io/pmm_load_v1.cpp` の 534、605、627 行と `pmm_load_v2.cpp` の 648、831、868 行では、読み込み時に保存済みの表示状態、キーの先頭、追加の各キーをそれぞれ `b == 1` で判定する。読み込み直後は保存済みの値を使い、フレーム 0 に移動すると先頭キーを適用する。シーク自体は実行中のキーの値をそのまま使う。これに対して `pmm_save.cpp` の 173、466 行では編集後の値がゼロ以外なら 1 を書く。

`mds-doc/tests/model_visibility.rs` で PMM 0002 の入力を 0〜255 に変え、次の境界を確認する。

- `Pmm::read` と `Pmm::write` はファイルの生バイトを保持する。
- `Document::load`、`load_scene` と `Scene::load` からの `Model::apply_pmm` は、先頭と欠番を挟んだキーを読み込むときに判定する。初期値と先頭キーが異なる入力も使う。
- 表示の切り替え・登録・シーク・保存再読込を確認する。PMM 0001 は従来から表示バイトを解釈しており、`pmm1/v1_rig.pmm` の初期状態とフレーム 0、12、24 の表示値を変えて試す。

旧版 CLI との追加照合では `golden2/perspective.pmm` の全 3 モデルに、フレーム 0、10、30 をプール番号 0、7、3 の順につないだ。初期表示と各キーを順に並べた組は `[0,2,1,0]`、`[0,0,255,0]`、`[2,0,0,0]`、`[0,0,0,0]`、`[1,1,1,1]`、`[0,1,0,1]`。各組を開いた直後とフレーム 0、9、10、11、29、30、31 に移動した各時点で保存した。Rust は `Document::startup` の後に旧版のプロジェクトを開く操作と同じ `load_scene` を使い、全 48 ファイルがバイト単位で一致した。`Document::load` は元のパネル幅やグループ数を保持するため、こちらではモデルの表示値と表示キーに限って比較した。

## 旧版からの採取

比較元は `95dda43601f68d8b5040f1af07a3170ff35a2aa8`。旧コードの追試だけは履歴のあるリポジトリから別の場所に展開する。実測は Linux x86_64 上の MinGW-w64 GCC 13 と Wine64。以下は元の 880 件の確認手順。

```sh
old=$(mktemp -d)
git archive 95dda43601f68d8b5040f1af07a3170ff35a2aa8 \
    include src/model tests/model_frame_seek_test.cpp tests/bone_binding_test.cpp \
    recipes/bullet275/bullet-src/src | tar -x -C "$old"
cd "$old"
mkdir headers
ln -s /usr/x86_64-w64-mingw32/include/windows.h headers/Windows.h
export WINEPREFIX="$old/wine" WINEARCH=win64 WINEDLLOVERRIDES="mscoree,mshtml="
x86_64-w64-mingw32-g++ -O2 -std=c++17 -ffp-contract=off -static -Iheaders -Iinclude \
    tests/model_frame_seek_test.cpp src/model/model_frame_seek.cpp -o seek.exe
/usr/lib/wine/wine64 seek.exe
```

旧試験の `880 seek cases: 76B2F2F248828717` は構造体の生バイト、通知と補間要求、補間を代用する係数（回転 0.875、位置 0.75）を含む。カーソル配列は採取していない。この代用関数を Rust に移していない。元試験の `NotifyBonePhysicsMode` と `BoneEase` の入口で引数だけを別途記録し、元のハッシュを保つことを確認した。単発 880 件の物理通知 164 回と補間要求 3,200 回は元試験、旧製品、Rust の三者で呼び出し順・引数が一致した。

### 旧製品を使う計測用コピー

1. `tests/model_frame_seek_test.cpp` からモデル作成と 16 構成、物理モード 0〜4、11 フレームの初期化を使う。単発では毎回作り直す。フレーム `-1` は `u32::MAX` と同じ。連続再生では構成とモードごとに一度作り、下記 24 操作を順に実行する。
2. 代用関数を外し、`src/model/model_frame_seek.cpp` と `src/model/model_keyframe_advance.cpp` をリンクする。後者の `BoneEase` と `NotifyBonePhysicsMode` の**定義だけ**を別名にして元の名前の関数で記録後に転送する。これにより再生中の呼び出しも通る。戻り値はそのまま返す。
3. `boneKeys[i].interpolation` は `[i,30,20,67, 82,30,245,9, 59,105,112,124, 113,105,14,79]`。X の第 1 制御点でキーを識別し、Y は線形、Z の第 1 制御点の高さは符号付きの −11。連続再生だけキー 1、4、7 の位置 Y を 0 にして変化のない軸の補間省略も調べる。
4. 初期値は `loadComplete=1`、表示カーソル 1 で停止、モーフは番号 `[2,5]` と有効フラグ `[1,0]`、ボーンは `[6,4,2]` と `[0,1,1]`。構成 15 はモーフなし。
5. 剛体 6 件の所有ボーンは `[0,0,1,2,0,1]`、初期モードは `[1,2,1,1,0,1]`。0 始まりで 1 番のみ `kinematicFlag=1`、4 番のみ `staticFlag=1`。先頭 5 件は半径 0.1 の `btSphereShape` と質量 1 の `btRigidBody` を使い、4 番は質量 0 で追従ビットを立てる。5 番は形状 3 で本体なし。ワールドの時間は進めない。
6. 連続再生の列は `seek_replay.rs` の `PLAYBACK`。初期化と前進は各値を単精度で 30 で割り秒数として渡す。7.375、9.99975 を含み、端数の丸め、停止後の移動、再初期化を区別する。

リンクには同じ版の `recipes/bullet275/bullet-src/src` をインクルードパスに加え、配下の `btAlignedAllocator.cpp`、`btRigidBody.cpp`、`btCollisionObject.cpp`、`btSphereShape.cpp`、`btConvexInternalShape.cpp`、`btConvexShape.cpp`、`btCollisionShape.cpp` を使用した。上のコンパイル指定に `-Isrc/model -DBT_HAS_ALIGNED_ALLOCATOR -include malloc.h -ffunction-sections -fdata-sections -Wl,--gc-sections` を追加する。ヘッダー調整とアロケーター指定は MinGW-w64 での採取用。

### 比較する語の順序

符号付き整数は `u32` へ変換し、浮動小数点は `f32` のビットを使う。通知と補間要求は同じ列に発生順に積み、状態は各操作の直後に別の列に記録する。

- ボーン 1 本分の 16 語は `trans[3]`、`rotQuat[4]`、`ikWorkingPos[3]`、`ikWorkingQuat[4]`、`rigidIdx`、`physicsDisabled`。
- 通知は文字 N の値 78、ボーン番号、モード、通知時のボーン 16 語。補間要求は文字 E の値 69、チャンネル、キー番号、補間率。
- 状態は各ボーンの 16 語、各モーフの値、各外部親の開始・終了・モデル・ボーン、各 IK の有効フラグ、表示フラグの順。続いて表示、各モーフ、各ボーンのカーソル番号と有効フラグ、各剛体のモード、`CF_KINEMATIC_OBJECT` の真偽（0 または 1）を記録する。

| 経路 | 操作数 | 状態の語数 | 補間要求 | 物理通知 | 呼び出しの語数 |
|---|---:|---:|---:|---:|---:|
| 単発シーク | 880 | 74,470 | 3,200 | 164 | 15,916 |
| 連続再生 | 1,920 | 162,480 | 6,522 | 480 | 35,208 |

採取時に全 288,074 語を直接照合した。通常試験は旧版の結果から経路・構成ごとに状態列と呼び出し列の FNV-1a 64 ビット値を別々に固定する。初期値は `cbf29ce484222325`、乗数は `100000001b3`、各語はリトルエンディアン。モード 0〜4 の順に連結し、呼び出し列のみ各操作の先頭にその操作の呼び出し語数を付ける。上表はこの区切り語を含めていない。

ボーン走査順の逆転、通知直前の状態変更、同じモードへの初期化通知の省略は、最終姿勢が変わらなくても呼び出し列で検出した。線形化、カーソルのリセット、先頭剛体だけの切り替え、表示更新の欠落も個別に失敗することを確認した。比較範囲は x64 の値と更新順であり、旧 x86 の拡張精度、構造体のパディングやポインター、物理ワールドの衝突結果は含まない。

## 外部親の選択表

`mds-pose/src/model/tests.rs` は上記 `--lib` で実行できる。旧 `tests/bone_binding_test.cpp` は同じ展開先で次のように実行した。元の 6 項目はいずれも成功した。

```sh
x86_64-w64-mingw32-g++ -O2 -std=c++17 -ffp-contract=off -static -Iheaders -Iinclude \
    tests/bone_binding_test.cpp src/model/bone_sort.cpp -o binding.exe
/usr/lib/wine/wine64 binding.exe
```

旧 `InitBoneSortOrder` の追加採取では、同じ `ModelRecord` を使い回し、各回でボーンを作り直す。読み込み直後の `pmd_load.cpp`、`pmx_load.cpp` と同様に各 `slotIndex` は −1 から始める。再構築直後に全要素の `boneIndex`、`windowStart`、`windowEnd`、`linkedModel`、`linkedBone` と全ボーンの `slotIndex` を記録する。次回までにルートの `linkedModel` を 99、`windowStart` を 500 にし、古い状態を引き継がないことを確認する。

| 順序 | 種別バイトの入力 | 回数 |
|---|---|---:|
| 1 | 空、旧試験の `[1,0,2,1,0]`、空 | 3 |
| 2 | 0〜255 を 1 本ずつ | 256 |
| 3 | 0〜3 の 3 本組を辞書順で全通り | 64 |
| 4 | 1 と 2 を交互に 257 本、末尾だけ 2 でほかは 0 の 257 本、空 | 3 |

326 回、計 4,392 値が一致した。先頭は常に `[-1,0,0,-1,0]`。続くのは種別 1 と 2 のボーンだけで、元の並びを保つ。混在例の選択先は `[-1,0,2,3]`、逆参照は `[1,-1,2,3,-1]`。密な 257 本の末尾の逆参照は 257、疎な例では 1。さらに Rust では 257 本の PMD を文書に読み込み、保存した PMM でルートを含む 258 件の選択先・適用区間・表示キーの外部親を確認する。

空の場合に調べるのはロード処理が呼ぶ選択表の構築部分。エディターの `Command::LoadModel` はボーン 0 本のファイルを受け付けず、この制約は変更していない。旧版のメモリ解放やポインターの型そのものは比較外。既存の `mds-doc/tests/slot_boundaries.rs` は削除対象だけを解除すること、地面 −2、他モデル、適用区間の保持を確認する。
