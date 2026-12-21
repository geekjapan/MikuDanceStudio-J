# Linux の Help メニューで表示言語を往復する

[共通の準備](../SKILL.md#linux-の準備)で `MDS_APP`、`MDS_SKILL`、`MDS_EVIDENCE` を設定する。Ubuntu 24.04 では Python 3 に加えて次のパッケージが使える。既にそろっていればインストールは不要。

```bash
sudo apt-get install --no-install-recommends xvfb xauth xdotool imagemagick tesseract-ocr-eng tesseract-ocr fonts-noto-cjk libvulkan1 mesa-vulkan-drivers libwayland-client0 libasound2t64 libxkbcommon-x11-0 libxcb-xfixes0 libxcb-randr0
```

## 実行

[help-ui.py](../scripts/help-ui.py) は専用の X サーバーに空のシーンを開く。実行ファイル、PID、見えている `MikuDanceStudio` ウィンドウの所有 PID を照合し、`File`、`Help`、`MMEffect` を読み取ってからクリックする。

```bash
set -euo pipefail
test ! -e "$MDS_EVIDENCE/language"
test ! -e "$MDS_EVIDENCE/actions.log"
xvfb-run -a -s '-screen 0 1440x900x24 -nolisten tcp' \
  "$MDS_SKILL/scripts/help-ui.py" language "$MDS_APP" "$MDS_EVIDENCE/language" \
  2>&1 | tee "$MDS_EVIDENCE/actions.log"
for file in 01-ready 02-initial 03-switched 04-restored; do
  identify "$MDS_EVIDENCE/language/$file.png"
done
```

## 画面の読み方

起動時の設定は実行ファイルの隣の `Data/mmconfig.ini`、次いでロケールに依存する。`Help` の切替項目は選択すると移る先の言語を示す。

| 観測する画面 | 日本語で起動 | 英語で起動 |
|---|---|---|
| `02-initial.png` | `English Mode` | `Japanese Mode` と `About` |
| `03-switched.png` | `Japanese Mode` と `About` | `English Mode` |
| `04-restored.png` | `English Mode` | `Japanese Mode` と `About` |

ヘルパーは最初の表示から判定した切替項目を選び、もう一度 `Help` を開いて反対の表示を確認する。再度切り替え、初期表示への復帰と一時作業領域の PMM・EMM が 0 件であることを確認する。成功時も失敗時も起動したアプリを終了・回収する。

## 表示を読み取れないとき

クリック位置は OCR で検出する。画面の倍率、フォント、`language/app.log` と最後の画像を確認する。再試験には新しい証拠ディレクトリを使う。

別途起動したアプリを読み取るだけなら、同じ `DISPLAY` と `XAUTHORITY` のシェルで `"$MDS_SKILL/scripts/help-ui.py" doctor "$MDS_APP" "$app_pid"` を実行する。`app_pid` はそのプロセスの PID。ウィンドウが重なると背面のメニューを認識できない場合がある。対象の上端が見えるように並べてから実行する。`doctor` は入力やウィンドウの移動を行わない。
