# Rust 版の検証マップ

[起動と共通の準備](../SKILL.md)で実行ファイルを決め、変更した経路を選ぶ。Windows の保存試験は [PowerShell の準備](../windows.md)から始める。

| 操作 | 実行環境 | 合格の根拠 |
|---|---|---|
| [PMM の別名保存と再読込](win-project.md) | Windows の `mds-app.exe` | 元ファイルが変わらず、保存したコピーを新しいプロセスで開くと左上に `frame 600` が出る |
| [表示言語の切替](language.md) | Linux、Xvfb、`Help` メニュー | 起動時の表示を検出し、もう一方の言語に切り替えて元の表示に戻せる |
| [フレーム書き出し](frame-export.md) | Linux、`--frame-dump` | 指定した 4 枚が画像比較に合格し、逆順入力は出力前に失敗する |
| [AI エージェントからの操作](agent-api.md) | Linux、`--agent`、Xvfb の `--agent-listen` | 別のプロセスで開き直した値が一致し、断られた書出しでファイルが変わらない |
| [GIF テクスチャの再生](animated-texture.md) | Linux、MME、`--frame-dump` | モデル上の同じ画素が 5 コマで参照色に一致する |

言語切替は空のシーンで始める。ほかの手順は `tests/fixtures/rust/` の試料を使う。再試験は新しい出力先で行い、以前の結果や元の試料を上書きしない。
