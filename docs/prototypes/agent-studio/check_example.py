"""10 秒の比較試写の契約を検査する。実行権限は付与しない。"""
from copy import deepcopy
import json
from math import isfinite
from pathlib import Path
import re

from jsonschema import Draft202012Validator, ValidationError

root = Path(__file__).resolve().parent


def read(name):
    def unique(pairs):
        result = {}
        for k, v in pairs:
            if k in result:
                raise ValueError("JSON のキーが重複しています")
            result[k] = v
        return result

    return json.loads((root / name).read_text(encoding="utf-8"), object_pairs_hook=unique)


schema = read("preview.schema.json")
Draft202012Validator.check_schema(schema)
validator = Draft202012Validator(schema)
example = read("example.json")
# 本番ではエージェントから独立した権限・版・対応表から取得する。
context = read("shot_policy.json")


def check(plan, policy=context):
    validator.validate(plan)
    for field in ("project", "base_revision", "shot", "frame_range", "fps"):
        if plan[field] != policy[field]:
            raise ValueError("対象・版・許可区間の不一致")
    if plan["preview"]["max_gpu_seconds"] > policy["max_gpu_seconds"]:
        raise ValueError("許可された試写予算の超過")
    ids = set()
    start, end = plan["frame_range"]
    for variant in plan["variants"]:
        if not re.fullmatch("[A-Za-z0-9_-]{1,64}", variant["id"]) or variant["id"] in ids:
            raise ValueError("不正な候補 ID または重複")
        ids.add(variant["id"])
        used = set()
        for op in variant["operations"]:
            allowed = policy["allow"].get(op["op"])
            if not allowed or op["target"] != allowed["target"] or op["target"] in used:
                raise ValueError("対象外または重複した操作")
            if op["op"] == "camera.distance.multiply" and policy["camera"]["projection"] != "PERSP":
                raise ValueError("正射影でカメラ距離を変えても構図は変わりません")
            if not isfinite(op["factor"]) or not allowed["minimum"] <= op["factor"] <= allowed["maximum"]:
                raise ValueError("許可された倍率を超えています")
            used.add(op["target"])
            a, b = op["range"]
            # 最初と最後のフレームに元値、中央に少なくとも 1 個の指定値が必要。
            if not start <= a < b <= end or b - a < 2 * op["ease_frames"] + 1:
                raise ValueError("許可区間外または緩和区間が長すぎます")


def multiplier(op, frame):
    a, b = op["range"]
    t = max(0, min(frame - a, b - 1 - frame, op["ease_frames"])) / op["ease_frames"]
    return 1 + (op["factor"] - 1) * t * t * (3 - 2 * t)


def controls(variant, frame):
    # 片方だけを指定した案では、未指定の対象の元値を保つ。
    factors = {op["op"]: multiplier(op, frame) for op in variant["operations"]}
    return factors.get("camera.distance.multiply", 1.0), factors.get("effect.bloom.multiply", 1.0)


if __name__ == "__main__":
    check(example)
    print("承認前の試写案として有効")
    cases = [
        ("版の不一致", {"base_revision": "rev-06"}, {}, {}),
        ("公開命令", {"publish": True}, {}, {}),
        ("固定の解除", {"locked": []}, {}, {}),
        ("振付の変更", {}, {"op": "motion.delete"}, {}),
        ("範囲外", {}, {"range": [890, 1200]}, {}),
        ("別カメラ", {}, {"target": "cam-other"}, {}),
        ("緩和区間の重複", {}, {"range": [900, 924]}, {}),
        ("上限超過", {}, {"factor": 10}, {}),
        ("撮影条件違反", {}, {"factor": 0.25}, {}),
        ("非有限値", {}, {"factor": float("nan")}, {}),
        ("投影方法の不一致", {}, {}, {"camera": {"projection": "ORTHO"}}),
        ("予算超過", {}, {}, {"max_gpu_seconds": 100}),
        ("発光の操作先なし", {}, {}, {"allow": {"camera.distance.multiply": context["allow"]["camera.distance.multiply"]}}),
    ]
    for name, top, operation, override in cases:
        plan = deepcopy(example)
        plan.update(top)
        plan["variants"][0]["operations"][0].update(operation)
        try:
            check(plan, {**context, **override})
        except (ValidationError, ValueError):
            print("拒否を確認", name)
        else:
            raise SystemExit("誤って受理しました " + name)
    for variant in example["variants"]:
        for op in variant["operations"]:
            a, b = op["range"]
            ease = op["ease_frames"]
            for frame, expected in [(a - 1, 1), (a, 1), (a + ease, op["factor"]),
                                    (b - 1 - ease, op["factor"]), (b - 1, 1), (b, 1)]:
                if abs(multiplier(op, frame) - expected) > 1e-9:
                    raise SystemExit("区間の評価に失敗しました")
    print("開始前・両端・最大変更・終了後の倍率を確認")
    for index, expected in enumerate([(0.9, 1.0), (1.0, 0.8)]):
        plan = deepcopy(example)
        variant = plan["variants"][0]
        variant["operations"] = [variant["operations"][index]]
        check(plan)
        if controls(variant, 1050) != expected:
            raise SystemExit("単一操作の倍率が一致しません")
    print("カメラだけ、発光だけを指定した場合の倍率を確認")
