# PMX の名前と PMM のパスの文字変換

`mds-doc/src/charset.rs` は、旧版の `WideToSjis` が作っていたバイト列を扱う。
PMX の UTF-8 / UTF-16LE 本文と実際にファイルを開くパスはそのまま保持する。
読み込み済みの PMD / PMM の生バイトも保存時に再エンコードしない。

## ANSI から UTF-16 への変換

`ansi_to_wide` は旧版の `ConvertAnsiToWide` に対応する。空入力は出力の先頭を NUL にし、
バッファが短い場合は終端の 1 語を確保して UTF-16 単位で切る。
Windows はシステムの ANSI コードページで変換し、失敗時は起動中なら CRT の既定ロケール、
レンダラーの初期化後なら 4 個の候補を順に試す。ほかの OS は日本語版の CP932 を使う。

トゥーン設定と PMD のテクスチャ読込は、元の Unicode 名でファイルが見つからない場合に
旧入力欄のバイト列から復元した名前も検索する。PMX とアクセサリの検索順は変更しない。

## 通常の確認

リポジトリ直下から実行する。旧 C++ のビルドや旧版の実行ファイルは不要。

```sh
cd rust
cargo +1.95.0 test --locked -p mds-doc --lib charset
cargo +1.95.0 test --locked -p mds-doc --test charset
cargo +1.95.0 test --locked -p mds-doc --test save
cargo +1.95.0 clippy --locked -p mds-doc --no-deps --all-targets -- -D warnings
```

Windows MSVC では通常の構成に加え、配布用の静的 CRT でも確認する。MSVC はコンパイラが選んだ CRT、Windows GNU は直接指定した `ucrtbase.dll` のロケール関数を使う。

```sh
RUSTFLAGS="-C target-feature=+crt-static" cargo +1.95.0 test --locked --target x86_64-pc-windows-msvc -p mds-doc --lib --test charset --test save
```

| 試験 | 確認する動作 |
| --- | --- |
| 共通の単体試験 | 先頭と途中の NUL、空文字での書き込み抑止、CP932 を 2 バイト文字の途中で切る幅、半角カナ・拡張文字 |
| Windows の単体試験 | CP932 の優先、4 候補の各位置での成功、候補順、全失敗、`STRUNCATE` の後も次の候補に進むこと |
| 非 Windows の単体試験 | CP932 の近似・外字と、最後の日本語候補が残すバイト列。BMP の 63,487 文字を各 1 回ずつ照合 |
| `tests/charset.rs` | UTF-8 / UTF-16LE の PMX 本体をバイト単位で維持。PMM のモデル名、ボーン名、モーフ名、モデルパス、空パスと失敗時のバッファ残り |
| `tests/save.rs` | 既存の PMM を読み込んで保存したときのパス末尾と、各固定フィールドの正規化 |

## 文字列全体の変換

Windows では `WideCharToMultiByte(932, 0, …)` で既定文字への置換が起きなければ、その結果を終端 NUL の分を除いて収める。
1 文字でも置換された場合は、元の文字列全体を先頭から `_wcstombs_s_l` に渡す。最初に戻り値 0 を返した候補で停止する。
`STRUNCATE` は成功に数えない。全候補が失敗した場合は最後の出力を残す。空の入力は前のバッファを変更しない。

- 製品では `src/app/late_ports.cpp` と同じ `""`、`.OCP`、`.ACP`、`JPN` の順で試す。UCRT のロケールはスレッド内で再利用する。プロセス全体の設定は変更しない。
- 旧 `tests/charset_conv_test.cpp` の試験は `.1250`、`.1254`、`.1255`、`.1256` を注入する。`Ł`、`Ğ`、`א`、`ع` の Windows 期待値は順に `a3 47 e0 da`。Wine 9.0 では `Ğ` だけが CP1254 まで進み `d0` になる。テストでのみ実行環境を判定する。
- `Ş` は CP1250 を先に試すと `aa`、CP1254 を先に試すと `de` になる。両候補が成功するときにも順序を確認できる。

非 Windows では日本語の CP932 と最後の `JPN` 候補を再現する。既定の ANSI・OEM コードページは Windows の設定に依存するため仮定しない。
たとえば Wine 9.0 の ACP 1252 / OEM 437 では `€` が `80` になるが、非 Windows では空になる。
変換失敗時の NUL 後にも、先行する候補が書いたバイトが残ることがある。
`encoding_rs` の Shift_JIS が独自に写す U+203E、U+2212 は、旧版の CP932 計測では既定文字への置換となった。

`GetWindowTextA` や `WideToAnsi` の編集欄とアクセサリ名は従来どおり一文字ごとの変換を使う。
旧 `ConvertAnsiToWide` の ANSI 起動引数に対する 2 件はこの経路に含まれない。Rust 側の起動は `std::env::args()` で Unicode を受け取る。
任意の ANSI 文字列を渡す旧 API と、システムのコードページによる復号の同等性は未検証。

## 旧版との比較

参照先は `6574722bfbb6a6b38c7d17b40f74edc8c3b9fcc3`。旧版を再計測する場合だけ対象ファイルを別に展開する。
Windows の x64 Native Tools 用 PowerShell で、Windows SDK と MSVC が入っている場合は次のように実行できる。

```powershell
$old = Join-Path $env:TEMP ("mds-charset-" + [guid]::NewGuid())
$sha = '6574722bfbb6a6b38c7d17b40f74edc8c3b9fcc3'
git archive --format=zip --output="$old.zip" $sha src/main/charset_conv.cpp tests/charset_conv_test.cpp include/mikudancestudio/charset_conv.hpp include/mikudancestudio/d3d_wrapper.hpp
Expand-Archive -LiteralPath "$old.zip" -DestinationPath $old
Push-Location $old
try {
    cl /nologo /std:c++17 /EHsc /O2 /MD /Iinclude tests/charset_conv_test.cpp src/main/charset_conv.cpp /Fe:charset_conv_test.exe
    if ($LASTEXITCODE -ne 0) { throw "旧試験をビルドできません" }
    .\charset_conv_test.exe
    if ($LASTEXITCODE -ne 0) { throw "旧試験が失敗しました" }
} finally {
    Pop-Location
}
```

## 非 Windows 用の基準値を再計測する手順

以下の基準は旧版を x86_64 MinGW-w64 と Wine 9.0 で計測したもの。Windows 実機の地域設定に依存する代替変換は含めていない。
検査側の Rust 出力は基準値の生成に使わない。各系列に別々の FNV-1a 64 ビットを使い、初期値を `cbf29ce484222325`、乗数を `100000001b3` とする。
各バイトを XOR してから乗算し、下位 64 ビットを残す。

1. U+0001 から U+FFFF まで昇順に、サロゲート U+D800～U+DFFF を除いた 63,487 文字を処理する。各系列に文字の UTF-16LE の 2 バイトを入れる。
2. 一次変換は `WideCharToMultiByte(932, 0, source, -1, …)` で 1 文字と終端 NUL を変換する。既定文字に置換されたら `00 00`、それ以外は終端を除く 1～2 バイトを右 0 埋めして 2 バイト入れる。置換なし 9,484 文字、ハッシュ `1fc3d42e642bbae9`。
3. 代替変換は旧版の `renderer->localeTable` で 4 枠とも `_create_locale(LC_ALL, "JPN")` を指定する。各回の出力を `abcdefg` と NUL の 8 バイトに戻し、`A`、対象の 1 文字、`😀` を連結して `WideToSjis` に渡す。終端以降も含む出力 8 バイトを入れる。ハッシュ `29cf1185c972acbf`。
4. 近似変換を含む 83 文字で、一次変換と日本語候補で使える接頭辞の長さが異なる。たとえば `ゔ` は一次変換で `83 94` になり、`Aゔ😀` の日本語候補は `00 62 63 64 65 66 67 00` を残す。
