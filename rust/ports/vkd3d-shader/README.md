# Linux GNU 用 vkd3d-shader 2.1 の Rust 移植

Linux x86-64 と ARM64 のリトルエンディアン環境を対象にする。比較用コンパイラのため、アプリの既定パッケージは引き続き従来のライブラリを使う。

このディレクトリで以下を実行すると、Rust 1.95.0 で24単位を静的ライブラリにビルドできる。

```sh
sha256sum --check SOURCE-SHA256SUMS
cargo +1.95.0 build --release --locked
```

出力は target/release/libvkd3d_shader.a。C ABI は include のヘッダー、公開シンボルは vkd3d_shader.map に記載している。Linux x86-64 の比較手順は [HOSTED.md](../../../tools/vkd3d-rust-probe/HOSTED.md) を参照。

[元の入力と変更点](SOURCE.md)、[ライセンス](LICENSE)、[複製条件](COPYING)、[著作権表示](NOTICES)を同梱した。ビットフィールド実装には [C2Rust のライセンス](vendor/LICENSE-C2Rust) が適用される。Vulkan と SPIR-V のヘッダーのライセンスは licenses にある。
