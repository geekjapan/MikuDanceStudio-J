"""既存の 4 カットを保持し、音声との対応を OTIO の再読込後に検査する。"""
import argparse
from pathlib import Path
import opentimelineio as otio

rt = otio.opentime.RationalTime
tr = otio.opentime.TimeRange
FPS = 30
SAMPLE_RATE = 48_000
START = 900
END = 1200
CUTS = [
    ("C01", "全景", 900, 960),
    ("C02", "上半身", 960, 1050),
    ("C03", "手元", 1050, 1110),
    ("C04", "全景へ戻る", 1110, 1200),
]


def samples(frame):
    count, remainder = divmod(frame * SAMPLE_RATE, FPS)
    if remainder:
        raise ValueError("サンプルの整数境界に一致しません")
    return count


def clip(name, asset_id, start, end, rate):
    return otio.schema.Clip(
        name=name,
        media_reference=otio.schema.MissingReference(name=asset_id),
        source_range=tr(rt(start, rate), rt(end - start, rate)),
        metadata={"mds": {"asset_id": asset_id, "editing": "locked", "media": "placeholder"}},
    )


def make():
    result = otio.schema.Timeline(name="サビの既存カット例", global_start_time=rt(0, FPS))
    v = otio.schema.Track(name="V1", kind=otio.schema.TrackKind.Video)
    a = otio.schema.Track(name="A1", kind=otio.schema.TrackKind.Audio)
    for key, label, first, stop in CUTS:
        v.append(clip(label, key, first, stop, FPS))
    a.append(clip("楽曲・連続", "music-01", samples(START), samples(END), SAMPLE_RATE))
    result.tracks.extend([v, a])
    return result


def expect(condition, message):
    if not condition:
        raise ValueError(message)


def verify(timeline):
    expect(timeline.global_start_time == rt(0, FPS), "試写の先頭が移動しています")
    expect(len(timeline.tracks) == 2, "トラック構成が変わっています")
    v, a = timeline.tracks
    expect(v.kind == otio.schema.TrackKind.Video and a.kind == otio.schema.TrackKind.Audio, "トラック種別の不一致")
    expect(len(v) == len(CUTS) and len(a) == 1, "カット数の不一致")
    expect(timeline.duration() == rt(END - START, FPS), "尺の不一致")
    for obj in [timeline.tracks, v, a]:
        expect(obj.enabled and not obj.effects and obj.source_range is None, "トラックの有効状態・効果・区間が変更されました")
    for item, (_, _, first, stop) in zip(v, CUTS):
        expect(item.range_in_parent() == tr(rt(first - START, FPS), rt(stop - first, FPS)), "編集点が移動しました")
        expect(item.source_range == tr(rt(first, FPS), rt(stop - first, FPS)), "元映像の時刻が移動しました")
        expect(item.source_range.start_time.rate == FPS and item.source_range.duration.rate == FPS, "映像レートの不一致")
    ids = [c[0] for c in CUTS] + ["music-01"]
    for c, asset_id in zip([*v, *a], ids):
        expect(c.enabled and not c.effects, "クリップが無効か、効果が追加されています")
        expect(c.metadata["mds"]["asset_id"] == asset_id and c.metadata["mds"]["editing"] == "locked", "参照または固定条件の不一致")
        expect(isinstance(c.media_reference, otio.schema.MissingReference) and c.media_reference.name == asset_id, "外部素材への置換")
    audio = a[0]
    expect(audio.source_range.start_time.rate == SAMPLE_RATE and audio.source_range.duration.rate == SAMPLE_RATE, "音声レートの不一致")
    expect(audio.source_range == tr(rt(samples(START), SAMPLE_RATE), rt(samples(END - START), SAMPLE_RATE)), "音声開始または尺の不一致")
    for c, (key, label, first, stop) in zip(v, CUTS):
        absolute = audio.source_range.start_time + c.range_in_parent().start_time.rescaled_to(SAMPLE_RATE)
        expect(absolute == rt(samples(first), SAMPLE_RATE), "音楽とカットの位置がずれています")
        print(key, label, f"映像 [{first}, {stop})", f"音声 [{samples(first)}, {samples(stop)})")
    print("映像 300 フレームと音声 480,000 サンプルの時刻が一致しました")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--create", type=Path, help="既存ファイルと別名で .otio を新規生成")
    args = parser.parse_args()
    target = Path(__file__).with_name("chorus.otio")
    if args.create:
        target = args.create
        with target.open("x", encoding="utf-8") as f:
            f.write(otio.adapters.write_to_string(make(), adapter_name="otio_json"))
    loaded = otio.adapters.read_from_string(target.read_text(encoding="utf-8"), adapter_name="otio_json")
    verify(loaded)
    for item, rate in [(loaded.tracks[0][1], FPS), (loaded.tracks[1][0], SAMPLE_RATE)]:
        initial = item.source_range
        item.source_range = tr(initial.start_time + rt(1, rate), initial.duration)
        try:
            verify(loaded)
        except ValueError as exc:
            print("1 単位のずれを検出", exc)
        else:
            raise SystemExit("試験異常")
        finally:
            item.source_range = initial
