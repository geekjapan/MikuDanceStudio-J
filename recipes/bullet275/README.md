# Bullet 2.75

Rust 版の物理処理は [mds-bullet-core](../../rust/crates/mds-bullet-core) と
[mds-bullet](../../rust/crates/mds-bullet) にある。
配布物には [Bullet 2.75 のライセンス](LICENSE.txt) を同梱する。

浮動小数点演算とソルバーを変更した旧版のソースと Conan レシピは
`71cb2391e22196c7fa140c9230370c2a2ccca512` の同じディレクトリにある。
[比較手順](../../tools/bullet-replay/README.md)では旧版の記録と Rust の実行結果を照合する。
