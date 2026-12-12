# WAV の再生と停止を確認する

## 出力デバイスを開かずに確認する

リポジトリのルートで次を実行する。

```sh
(cd tests/fixtures/rust/media/wav && sha256sum -c ../SHA256SUMS)
cd rust
cargo test --locked -p mds-media --test wav_dump -- --nocapture --test-threads=1
cargo test --locked -p mds-app --lib --test app_media audio:: -- --test-threads=1
cargo test --locked -p mds-app --no-default-features --lib --test app_media audio:: -- --test-threads=1
```

- `wav_dump` は [旧 C++ 版の採取値](../tests/fixtures/rust/media/README.md) とファイル名順に照合する。受理 14 件、拒否 11 件を確認する。
- `app_media` は再生開始、手動停止、終端、繰り返し、メニュー 284・297、フレーム欄のクリック、読み込み失敗、シーンの切り替えと破棄を検査する。
- 既定機能では、8・16・24・32 bit PCM の左右の値、48 kHz への変換、停止直後の無音も検査する。`stop_publishes_the_in_flight_write_and_silences_the_next_buffer` は別スレッドに出力を書かせ、`stop` が戻った時点でその書き込みが見えることを確認する。

## Linux のウィンドウから実音声を流さずに確認する

ALSA の `file` と `null`、Vulkan、`xvfb-run`、Python 3 が使える環境で行う。次の例は出力が 48 kHz、ステレオ、リトルエンディアンの 32 bit 浮動小数点になる場合に使える。リポジトリのルートに戻り、同じシェルで順番に実行する。

```sh
set -eu
d=$(mktemp -d)
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/rust/target}"
(cd rust && cargo build --locked -p mds-app)
cp "$CARGO_TARGET_DIR/debug/mds-app" "$d/"
cp tests/fixtures/rust/media/wav/pcm24_mono_8000.wav "$d/tone.wav"
mkdir "$d/out"
printf 'load wav tone.wav\nframe 150\nregister camera\nsave pmm wave.pmm\n' >"$d/test.txt"
"$d/mds-app" --mds-script "$d/test.txt" "$d/out"
mkfifo "$d/sound"
printf 'pcm.!default { type file slave.pcm { type null } file "%s/sound" format "raw" }\n' "$d" >"$d/alsa.conf"
ALSA_CONFIG_PATH="$d/alsa.conf" MDS_APP_SCREENSHOT="$d/play.png" xvfb-run -a python3 - "$d" <<'PY'
import os, pathlib, struct, subprocess, sys, time, wave
d = pathlib.Path(sys.argv[1])
with wave.open(str(d / 'tone.wav')) as wav:
    pcm = wav.readframes(wav.getnframes())
want = b''.join(struct.pack('<f', int.from_bytes(pcm[i:i+3], 'little', signed=True) / 8388608) * 12
                for i in range(0, len(pcm), 3))
fd = os.open(d / 'sound', os.O_RDWR | os.O_NONBLOCK)
out = bytearray()
with subprocess.Popen([d / 'mds-app', d / 'out/wave.pmm']) as app:
    while app.poll() is None:
        try:
            out.extend(os.read(fd, 4096))
        except BlockingIOError:
            pass
        time.sleep(0.005)
    assert app.returncode == 0
os.close(fd)
at = out.find(want)
assert at >= 0 and at % 8 == 0
assert not any(out[:at]) and not any(out[at+len(want):])
print('PASS', len(want) // 8)
PY
```

`PASS 14400` を確認する。上の比較では 8 kHz のモノラルを左右に複製し、各サンプルを 6 回ずつ出力する。クリップの前後には無音だけを許す。旧版の採取値はヘッダー、波形とシーク位置までで、出力サンプルの期待値には WAV 本文を使う。

次に、存在しない出力を指定する。標準エラーに `mds-app: no sound:` が出て、画像 `failed.png` が保存されれば、出力の初期化失敗後も画面の処理は続いている。

```sh
printf 'pcm.!default { type mds_missing_device }\n' >"$d/missing.conf"
ALSA_CONFIG_PATH="$d/missing.conf" MDS_APP_SCREENSHOT="$d/failed.png" xvfb-run -a "$d/mds-app" "$d/out/wave.pmm" >"$d/error.log" 2>&1
grep 'mds-app: no sound:' "$d/error.log"
test -s "$d/failed.png"
```
