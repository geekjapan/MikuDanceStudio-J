# Rust 版シェーダーコンパイラの照合

[専用 CI](../../.github/workflows/vkd3d-rust-probe.yml) と同じ比較を Linux x86-64 GNU で実行する。リポジトリのルートで実行する。Rust 1.95.0、Python 3、GCC 13、Make、Bison、Flex、Perl JSON、XZ、binutils を使う。ネイティブ版は比較対象としてのみロードする。

```sh
export MDS_VKD3D_OUT="$(mktemp -d)"
export CC=gcc-13 CXX=false
rustup toolchain install 1.95.0 --profile minimal
bash tools/vkd3d/build.sh linux-native
python3 -B tools/vkd3d-rust-probe/check_stable_port.py \
  "$MDS_VKD3D_OUT/linux-native/lib/libvkd3d-shader.so.1" "$MDS_VKD3D_OUT/comparison"
```

[配布ソース](../../rust/ports/vkd3d-shader/SOURCE.md)のハッシュ一覧と24単位の対応を確認し、原本と作業用コピーの双方を独立した出力先にビルドする。安定版で静的ライブラリを実リンクし、共有ライブラリの公開名23件も照合する。試作時のソース修正、ブートストラップ、C++ での再生成は不要。

正常系は4種類の入力、頂点とピクセル、モデル2と3、出力3形式の48件。すべてで成功、空でない出力のバイト一致、診断一致を要求する。負例は2件とも -4 と空出力を要求し、E2004 と E5013 を区別する。作業用コピーではケースの順とライブラリの順を逆にして再試行し、出力、API 戻り値、診断を再照合する。記録は comparison/{original,working}/matrix に残る。

## 判定の範囲

旧版 b749b454ee4ca6011bfc07a8fbb6ac56c78eb704 にある C2Rust 実験では変換に失敗した。試作出力を拒否する validate.py の判定は維持する。今回の検査は監査可能な既存の Rust ソースを対象とし、C2Rust での再生成成功や全ターゲットでの本番採用を示すものではない。アプリの配布設定は変更しない。

#182 の旧ワークフローの収集手順は 7874ace64a61496c3964a3af48ef8eb3f4ef2772 のジョブ定義から fixtures/legacy-capture.txt に保存した。入力不足・不正な観測結果・保存順序の回帰検査に使用する。現行のジョブは変換済みの配布ソースを直接検査する。

## ビルド入力の照合

配布版では verify_port_inputs.rs が Cargo と rustc の依存記録を照合する。本体24単位、補助2件、同梱クレート2件のいずれかに差があれば失敗する。配布用の入力ハッシュは検証器にも固定する。この照合はビルド中の一時的なファイル置換や、依存記録自体の真正性を保証しない。

旧 C2Rust 実験用の AstExporter.cpp への差分は ccc2b02c3990411e940a099049afe2cac02f7ced に保存した。残る32件の Rust・C の差分は構文木と型情報の回帰検査専用である。現行のシェーダーライブラリの生成には使用しない。配布する Rust のソースを変更した場合は変更箇所を確認し、SOURCE-SHA256SUMS と検証器の一覧ハッシュを合わせて更新する。
