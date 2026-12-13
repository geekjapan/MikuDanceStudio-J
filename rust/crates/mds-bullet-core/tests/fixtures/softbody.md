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
