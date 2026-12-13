# Bullet 2.75 ソフトボディの照合

旧版の基準は `56cc6c796272808e8809561d6136970d29e25cea` にある
`recipes/bullet275/bullet-src/src`。Linux x86-64 で BulletSoftBody、
BulletCollision、BulletDynamics、LinearMath の計121単位を GCC 13.3.0 で
`-std=c++14 -O1 -fno-strict-aliasing -ffp-contract=off` によりコンパイルした。
MSVC の `__declspec(noinline)` は対応する GCC 属性を使った。
比較用の実行ファイルには `-ftrivial-auto-var-init=zero` を指定した。
再検査は rust ディレクトリで次のように行う。

```sh
CXX=false cargo test --locked -p mds-bullet-core --test softbody
```

## 距離場

`softbody-sdf.txt` は `btSparseSdf<3>::Initialize(1)` で全セルを同じバケットに入れる。
球（半径0.625）、箱（半幅0.5、0.75、1）、カプセル（半径0.3、高さ0.8）を順に、
試験と同じ15点で `Evaluate` した。行には形状番号、点番号、距離と法線の
binary32 ビット、セル数、問い合わせ数、探索回数を記録した。
球への参照を取り除き、寿命1で4回回収し、各回に同じ箱の距離を問い合わせた。
旧版は参照除去でセル数を減らさない。キャッシュの解放と計数を分けて検査する。

旧版は64ビット環境で座標とポインターの間の詰め物もハッシュに含める。
上記のゼロ初期化を外すと再問い合わせ時の探索回数とセル数が変わった。
Rust では詰め物をゼロとし、ポインターの代わりに呼び出し元指定の識別子を使う。

## 位置と速度の拘束

`softbody-solver.txt` は `CreateRope` の位置・速度解法と `CreatePatch` の
対角線あり・なしの4条件で各20ステップを記録した。布には距離2または3の曲げ拘束を
付加し、前者は `randomizeConstraints`、後者は面積による質量の再分配を行った。
各行は条件番号、ステップ番号、節点数、リンク数、面数、FNV-1a 64ビット値の順。
試験の `state_hash` と同じ順に、節点の現在位置・前位置・速度・法線・面積・逆質量、
リンク端点・曲げフラグ・自然長・係数2個、面の頂点・法線・面積、総質量と体積を
リトルエンディアン32ビット値として入力した。比較対象は
`predictMotion`、`solveConstraints`、`integrateMotion` の各組を終えた時点。

旧版で除算の分母がゼロになる固定点同士や長さゼロの拘束は補正を省略する。
縮退した面の法線はゼロとする。この挙動は比較とは別の回帰試験で確認する。

## 三角形と四面体、空力と圧力

`softbody-force.txt` は同じ記録形式で、各条件16ステップを収録した。
最初の5条件は閉じた三角形メッシュを `CreateFromTriMesh` で生成し、
`setTotalDensity(2)` と `setPose(true,false)` を適用した。
空力モデルは旧版の列挙順。空気密度1.2、水面の高さ1、水の密度39で、
抗力・揚力・圧力・体積保存を同時に有効にした。最後の条件は
`CreateFromTetGenData` に共有面のある四面体2個を与え、`setVolumeDensity(1.25)` を適用した。
全条件で異方性拡大と平行移動を行い、初速度を設定してから計測した。
旧版は体積ゼロでも内圧を体積で割る。Rust ではこの場合、内圧による加算をゼロにする。

## 姿勢の復元

`softbody-pose.txt` は端の固定なし・2点固定の布に `setPose(true,true)`
を使った。形状を縮小した後、節点10に毎回同じ力を加え、各16ステップにわたり
姿勢の復元を行った。従来のハッシュ入力に重心と、回転・伸縮行列の行を交互に追加した。
全節点固定時はフレームを作らず、基準形状の共分散行列が特異な場合の逆行列には
単位行列を使う。
