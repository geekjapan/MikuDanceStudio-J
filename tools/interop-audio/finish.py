"""60 fps のBlender映像に48 kHzの歌唱WAVを合わせる。Python 3.10以降とFFmpegで実行。"""
import argparse
from fractions import Fraction
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


FPS = 60
RATE = 48000
STEP = RATE // FPS
PACKET = 1024


def require(ok, text):
    if not ok:
        raise ValueError(text)


def probe(file, *flags):
    command = ["ffprobe", "-v", "error", *flags, "-of", "json", str(file)]
    return json.loads(subprocess.check_output(command))


def ffmpeg(*flags):
    subprocess.run(["ffmpeg", "-nostdin", "-hide_banner", "-v", "error", "-xerror",
                    "-threads", "1", *flags], check=True)


def streams(file):
    require(file.is_file(), f"入力ファイルが見つかりません。{file}")
    return probe(file, "-show_streams")["streams"]


def packets(file, track):
    return probe(file, "-select_streams", track, "-show_packets", "-show_entries",
                 "packet=pts,dts,duration,data_hash:packet_side_data=side_data_type,skip_samples,discard_padding",
                 "-show_data_hash", "sha256")["packets"]


def hashes(rows):
    return [p["data_hash"] for p in rows]


def ratio(value):
    return Fraction(str(value))


def video(file, tracks):
    candidates = [s for s in tracks if s["codec_type"] == "video"]
    require(len(candidates) == 1 and candidates[0]["codec_name"] == "h264",
            "H.264映像が1本あるMP4を指定してください。")
    v = candidates[0]
    require(ratio(v["avg_frame_rate"]) == FPS and int(v["start_pts"]) == 0,
            "先頭時刻0の60 fps映像に対応しています。")
    n = int(v["nb_frames"])
    scale = ratio(v["time_base"]) * FPS
    require(n > 0 and int(v["duration_ts"]) * scale == n, "映像の全長がコマ数と一致しません。")
    data = packets(file, "v:0")
    require(len(data) == n, "映像のコマ数が一致しません。")
    for i, row in enumerate(sorted(data, key=lambda r: r["pts"])):
        require(row["pts"] * scale == i and row["duration"] * scale == 1, f"映像の時刻にずれがあります。EDIT {i}")
    return n, hashes(data)


def audio(file, tracks, count):
    candidates = [s for s in tracks if s["codec_type"] == "audio"]
    require(len(candidates) == 1 and len(tracks) == 2, "完成MP4は映像1本、音声1本の構成にしてください。")
    t = candidates[0]
    require(t["codec_name"] == "aac" and t["profile"] == "LC"
            and int(t["sample_rate"]) == RATE and t["channels"] == 2
            and ratio(t["time_base"]) == Fraction(1, RATE),
            "AAC-LC 48 kHz ステレオの指定を確認してください。")
    require(int(t["start_pts"]) == 0 and int(t["duration_ts"]) == count,
            f"音声の開始・終了時刻が映像と異なります。必要な有効標本数は左右各{count:,}です。")
    data = packets(file, "a:0")
    require(len(data) == 1 + (count + PACKET - 1) // PACKET, "AACのパケット数が一致しません。")
    for i, row in enumerate(data):
        at = (i - 1) * PACKET
        require(row["pts"] == row["dts"] == at and row["duration"] == min(PACKET, count - at),
                f"AACパケットの時刻または長さが異なります。番号 {i}")
        skip = [s for s in row.get("side_data_list", []) if s["side_data_type"] == "Skip Samples"]
        if i == 0:
            require(len(skip) == 1 and skip[0]["skip_samples"] == PACKET and not skip[0]["discard_padding"],
                    "AACの先読み補正を確認してください。")
        else:
            require(not any(s["skip_samples"] or s["discard_padding"] for s in skip), "途中で音声標本を除外しています。")
    return hashes(data)


def encode(wave, path, count, first):
    info = streams(wave)
    require(len(info) == 1 and info[0]["codec_name"].startswith("pcm_")
            and info[0]["channels"] == 2 and int(info[0]["sample_rate"]) == RATE,
            "48 kHz・ステレオのPCM WAVを指定してください。")
    total = ratio(info[0]["time_base"]) * int(info[0]["duration_ts"]) * RATE
    require(total.denominator == 1, "音声の標本数が整数になりません。")
    if first is None:
        require(total == count, f"WAVは{int(total):,}標本、映像には{count:,}標本が必要です。部分出力だけ --first を指定してください。")
        start = 0
    else:
        start = first * STEP
        require(0 <= start and start + count <= total, "部分出力の開始コマが負、または終端がWAVの範囲外です。")
    ffmpeg("-i", str(wave), "-filter_threads", "1", "-map", "0:a:0", "-c:a", "aac", "-b:a", "256k",
           "-af", f"atrim=start_sample={start}:end_sample={start+count},asetpts=N",
           "-ar", str(RATE), "-ac", "2", "-movie_timescale", str(RATE), str(path))
    return hashes(packets(path, "a:0"))


def join(source, reference, output, count):
    # 初回はエンコーダーの先読み用。コンテナの時間単位とAACの表示時刻を整数の標本数で指定する。
    fix = (f"setts=pts=(N-1)*{PACKET}:dts=(N-1)*{PACKET}:"
           f"duration=min({PACKET}\\,{count}-(N-1)*{PACKET})")
    ffmpeg("-i", str(source), "-i", str(reference), "-map", "0:v:0", "-map", "1:a:0", "-c", "copy",
           "-bsf:a", fix, "-movflags", "+faststart", "-movie_timescale", str(RATE), str(output))


def install(file, dest):
    # 同名のファイルを上書きしない。ハードリンク非対応の保存先では排他作成に切り替える。
    try:
        os.link(file, dest)
    except FileExistsError:
        raise
    except OSError:
        with file.open("rb") as stream, dest.open("xb") as target:
            shutil.copyfileobj(stream, target, 1024 * 1024)


def run(args):
    source = args.movie.absolute()
    wave = args.wav.absolute() if args.wav else None
    save = args.output.absolute() if args.output else None
    require(not save or save.suffix.lower() == ".mp4", "保存先は新しい .mp4 ファイル名にしてください。")
    if save:
        require(not os.path.lexists(save), f"保存先はすでにあります。別の名前を指定してください。{save}")
        require(save.parent.is_dir(), "出力先の親フォルダーがありません。")
    tracks = streams(source)
    n, frames = video(source, tracks)
    count = n * STEP
    print(f"映像 {n:,} コマ、{n/FPS:.6f}秒、音声は左右各 {count:,} 有効標本。", flush=True)
    with tempfile.TemporaryDirectory(prefix="mmd-voice-", dir=save.parent if save else None) as tmp:
        ref = Path(tmp) / "reference.m4a"
        expected = encode(wave, ref, count, args.first) if wave else None
        if save:
            target = Path(tmp) / "movie.mp4"
            join(source, ref, target, count)
            tracks = streams(target)
            require(video(target, tracks) == (n, frames), "元映像と出力の映像パケットが異なります。")
        else:
            target = source
        content = audio(target, tracks, count)
        if expected is not None:
            require(content == expected, "指定したWAVから作成したAACと内容が異なります。音源、開始位置、FFmpegの版を確認してください。")
        # 終端までデコードし、破損パケットやデコード不能の検知を行う。
        ffmpeg("-i", str(target), "-map", "0:v:0", "-map", "0:a:0", "-f", "null", "-")
        h = hashlib.sha256()
        with target.open("rb") as f:
            for block in iter(lambda: f.read(1024*1024), b""):
                h.update(block)
        if save:
            install(target,save)
        print(f"映像 {n:,} コマとAAC {len(content):,} パケットの時刻、終端までの復号を確認しました。")
        if expected is not None:
            print("指定WAVから作成した音声と全AACパケットが一致しました。")
        print(h.hexdigest(), " ", (save or source).name, sep="")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("movie",type=Path, help="Blenderで書き出したMP4、または検査する完成MP4")
    parser.add_argument("output",type=Path,nargs="?",help="新規の出力MP4。省略すると検査のみ")
    parser.add_argument("--wav",type=Path,help="先頭を揃えた48 kHzステレオPCM WAV")
    parser.add_argument("--first",type=int,help="部分書き出し時のみ、元のEDIT先頭コマ。0始まり")
    args = parser.parse_args()
    if args.output and not args.wav:
        parser.error("音声の差し替えには --wav が必要です。")
    if args.first is not None and not args.wav:
        parser.error("--first は --wav と一緒に指定してください。")
    try:
        run(args)
    except (ValueError, KeyError, OSError, subprocess.CalledProcessError, ZeroDivisionError) as error:
        parser.exit(1, f"中止しました。{error}\n")


if __name__ == "__main__":
    main()
