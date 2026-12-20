"""仮の音声と黒地を一時フォルダーに作って、仕上げ処理を確認する。"""
from pathlib import Path
import subprocess as sp
import sys
import tempfile


root = Path(__file__).resolve().parent
finish = [sys.executable, "-I", "-S", "-B", "-X", "utf8", str(root / "finish.py")]
ff = ["ffmpeg", "-nostdin", "-hide_banner", "-v", "error", "-f", "lavfi", "-i"]


def reject(reason, *args):
    process = sp.run(finish + list(args), capture_output=True, encoding="utf-8")
    if process.returncode == 0 or reason not in process.stderr or "Traceback" in process.stderr:
        raise RuntimeError(f"想定したエラーがありません。{reason}\n{process.stderr}")


def check():
    with tempfile.TemporaryDirectory(prefix="mmd-test-") as tmp:
        example = Path(tmp)
        sound = example / "test.wav"
        movie = example / "映像 原本.mp4"
        final = example / "完成.mp4"
        one = example / "1.mp4"
        test = example / "一部.mp4"
        # 64秒を越えて端数のある長さにし、両チャンネルで異なる周波数を使う。
        n = 3841
        sp.run(ff + ["aevalsrc=0.04*sin(2*PI*311*t)|0.04*sin(2*PI*463*t):s=48000",
                     "-af", f"atrim=end_sample={n * 800}", "-c:a", "pcm_f32le", sound], check=True)
        for count, file in [(n, movie), (1, one)]:
            sp.run(ff + ["color=black:s=96x64:r=60", "-frames:v", str(count),
                         "-c:v", "libx264", "-threads", "2", file], check=True)
        sp.run(finish + [movie, final, "--wav", sound], check=True)
        sp.run(finish + [final], check=True)
        sp.run(finish + [one, test, "--wav", sound, "--first", str(n - 1)], check=True)
        sp.run(finish + [test, "--wav", sound, "--first", str(n - 1)], check=True)
        reject("AACと内容が異なります", test, "--wav", sound, "--first", str(n - 2))
        reject("保存先はすでにあります", movie, final, "--wav", sound)
        reject("部分出力だけ", one, example / "long.mp4", "--wav", sound)
        reject("範囲外", one, example / "past.mp4", "--wav", sound, "--first", str(n))
        reject("範囲外", one, example / "early.mp4", "--wav", sound, "--first", "-1")
        reject("--wav が必要です", movie, example / "missing.mp4")
        reject("--wav と一緒に", final, "--first", "1")
        if set(example.glob("*.mp4")) != {movie, one, final, test}:
            raise RuntimeError("誤指定した出力ファイルが作成されました。")
    print("動作テスト完了。全編、最終1コマ、音源位置のずれ、上書き、誤った範囲を確認しました。")


if __name__ == "__main__":
    try:
        check()
    except (ValueError, OSError, RuntimeError, sp.CalledProcessError) as error:
        sys.exit(f"検査を終了しました。{error}")
