# GIF テクスチャを割り当てたモデルを描画する

Linux の [共通の準備](../SKILL.md#linux-の準備)と ImageMagick の `identify`、`convert` が必要。Rust 版の `mds-app --frame-dump` は PMM と同じ場所にある同名の EMM からエフェクトを読み込む。

## 確認する動作

- プロジェクトを開くと `anime.emm` に従って `chain8.pmx` に `anime.fx` が適用される。
- フレーム 0、3、4、9、30 を書き出し、同じ場所の色から GIF のコマ送りと静止区間を識別する。

## 実行と判定

配布物と同じ条件で試すため、実行ファイルの隣にあるパッチ適用済み vkd3d-shader 2.1 を使う。単体ビルドの場合は下の注意点を参照。Bash でリポジトリ直下から実行する。

```bash
(
  set -euo pipefail
  out="${MDS_EVIDENCE:?}/animated-texture"
  mkdir "$out"
  exec > >(tee "$out/actions.log") 2>&1
  set -x
  app=$(realpath "${MDS_APP:?}")
  sha256sum "$(dirname "$app")/libvkd3d-shader.so.1"
  scene=$(mktemp -d)
  trap 'rm -rf -- "$scene"' EXIT
  fx=tests/fixtures/rust
  cp "$fx"/mmegold/anime.{pmm,fx} "$fx"/{chain8,morph4}.pmx "$scene/"
  cp rust/crates/mds-mmert/tests/data/blink.gif "$scene/"
  sed 's/^Pmd0 = .*anime\.fx/Pmd0 = anime.fx/' "$fx/mmegold/anime.emm" >"$scene/anime.emm"
  grep -Fx 'Pmd0 = anime.fx' "$scene/anime.emm"
  sha256sum "$scene"/*
  env -u MDS_VKD3D_LIB "$app" --frame-dump "$scene/anime.pmm" "$out/png" 0 3 4 9 30
  sha256sum "$out"/png/*.png
  test "$(find "$out/png" -type f | wc -l)" -eq 5
  python3 - "$out/png" "$fx/mmegold" <<'PY'
from pathlib import Path
from subprocess import check_output
import sys

actual, reference = map(Path, sys.argv[1:])
for frame in (0, 3, 4, 9, 30):
    name = f"anime-{frame}.png"
    image = actual / name
    if check_output(["identify", "-format", "%m %wx%h", image]) != b"PNG 640x360":
        raise SystemExit(f"{name}: 画像の形式または寸法が一致しない")
    def rgb(path):
        return tuple(check_output(["convert", path, "-crop", "1x1+330+161",
                                   "+repage", "-depth", "8", "rgb:-"]))
    observed, expected = rgb(image), rgb(reference / name)
    print(f"{name} (330, 161): {observed}, reference {expected}")
    if len(observed) != 3 or len(expected) != 3 or max(abs(a - b) for a, b in zip(observed, expected)) > 4:
        raise SystemExit(f"{name}: モデル表面の色が参照画像と一致しない")
PY
)
```

合格条件は 5 枚の PNG が生成され、モデルの内側にある画素 (330, 161) がフレーム順に赤・赤・緑・青・青となること。`tests/fixtures/rust/mmegold/` の参照画像と比べ、各 RGB チャンネルで差を 4 まで許容する。入力のハッシュ、実行ログ、生成した 5 枚を残す。

## 注意点

- `anime.emm` の配布元テンプレートには Windows の検証ホスト向けパスが入っている。上記は `tools/package/smoke.sh` と同じ方法で、検証用のコピーだけを相対パスに直す。
- Linux の配布物では実行ファイルの隣に `libvkd3d-shader.so.1` が必要。単体バイナリの CI 成果物から出発する場合、Docker のある Linux x86-64 ホストでリポジトリのルートから `bash tools/vkd3d/build.sh linux-amd64` を実行する。`${MDS_VKD3D_OUT:-${TMPDIR:-/tmp}/mds-vkd3d}/linux-amd64/lib/libvkd3d-shader.so.1` の実体を検証用のバイナリの隣にコピーする。ライブラリ、FX、GIF、またはモデルが不足した場合は、その名前と実行時のエラーを記録する。
- フレーム 0 と 3 は両方赤い。フレーム 4 と 9 まで進めると、テクスチャが時刻に応じて切り替わったことが画素に現れる。
