"""probe_blender.py が一時フォルダーで呼び出す合成試験。実素材や外部サービスは使わない。"""
import json
import math
from pathlib import Path

import bpy
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Vector

if not bpy.app.background or bpy.data.filepath or Path("probe.blend").exists():
    raise RuntimeError("新規のバックグラウンド実行環境が必要です")
data = json.loads(Path("input.json").read_text(encoding="utf-8"))
camera = data["camera"]
bounds = data["measurement"]
start, end = data["frame_range"]
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = data["fps"]
scene.render.fps_base = 1
scene.render.resolution_percentage = 100
scene.render.pixel_aspect_x = 1
scene.render.pixel_aspect_y = 1
scene.frame_start, scene.frame_end = start - 1, end
rigs = []
for i, variant in enumerate(data["variants"]):
    name = f"Probe-{i}"
    rigs.append(name)
    lens = bpy.data.cameras.new(name)
    lens.type = "PERSP"
    lens.lens = camera["focal_length_mm"]
    lens.sensor_width = camera["sensor_width_mm"]
    lens.sensor_fit = camera["sensor_fit"]
    rig = bpy.data.objects.new(name, lens)
    scene.collection.objects.link(rig)
    rig.rotation_euler = (math.pi / 2, 0, 0)
    for frame, distance, glow in variant["samples"]:
        rig.location.y = -distance
        rig.keyframe_insert(data_path="location", index=1, frame=frame)
        # この値は発光用の制御信号。MME のシェーダーそのものは評価しない。
        rig["glow_factor"] = glow
        rig.keyframe_insert(data_path='["glow_factor"]', frame=frame)
    # Blender 5 で Action.fcurves がなくなったので、4.4 以降のレイヤーからたどる。
    bags = [bag for layer in rig.animation_data.action.layers for strip in layer.strips for bag in strip.channelbags]
    for curve in (curve for bag in bags for curve in bag.fcurves):
        for point in curve.keyframe_points:
            point.interpolation = "LINEAR"
path = str(Path("probe.blend").resolve())
if "FINISHED" not in bpy.ops.wm.save_as_mainfile(filepath=path):
    raise RuntimeError("一時保存に失敗しました")
if "FINISHED" not in bpy.ops.wm.open_mainfile(filepath=path):
    raise RuntimeError("再読込に失敗しました")
scene = bpy.context.scene
corners = [Vector((sx * bounds["subject_width_m"] / 2, 0, sz * bounds["subject_height_m"] / 2))
           for sx in (-1, 1) for sz in (-1, 1)]
out = {"blender": bpy.app.version_string, "tested_range": [start, end],
       "guard_frames": [start - 1, end], "safe_margin": bounds["safe_margin"],
       "max_distance_error_m": 0.0, "max_control_error": 0.0, "results": []}
for name, variant in zip(rigs, data["variants"]):
    rig = bpy.data.objects[name]
    scene.camera = rig
    for w, h in data["sizes"]:
        scene.render.resolution_x = w
        scene.render.resolution_y = h
        margins, failed, boxes = [], [], []
        for f, expected_m, expected_glow in variant["samples"]:
            scene.frame_set(f)
            distance = -rig.matrix_world.translation.y
            glow = rig["glow_factor"]
            out["max_distance_error_m"] = max(out["max_distance_error_m"], abs(distance - expected_m))
            out["max_control_error"] = max(out["max_control_error"], abs(glow - expected_glow))
            if not start <= f < end:
                if abs(distance - camera["distance_m"]) > 1e-5 or abs(glow - 1) > 1e-5:
                    raise RuntimeError("指定区間外が変化しました")
                continue
            points = [world_to_camera_view(scene, rig, point) for point in corners]
            if any(not rig.data.clip_start <= p.z <= rig.data.clip_end for p in points):
                raise RuntimeError("検査点がカメラのクリップ範囲外です")
            margin = min(min(p.x, 1 - p.x, p.y, 1 - p.y) for p in points)
            # 枠を変更したフレームを保存。表示側では次の変更まで保持する。
            edges = [min(p.x for p in points), min(p.y for p in points),
                     max(p.x for p in points), max(p.y for p in points)]
            box = [round(n, 7) for n in edges]
            if not boxes or boxes[-1][1:] != box:
                boxes.append([f, *box])
            margins.append(margin)
            if margin < bounds["safe_margin"]:
                failed.append(f)
        if len(margins) != end - start:
            raise RuntimeError("検査フレーム不足")
        out["results"].append({
            "variant": variant["id"], "size": [w, h], "frames": len(margins),
            "min_margin": round(min(margins), 7), "below_margin_frames": len(failed),
            "bounds_changes": boxes,
            "first_below": failed[0] if failed else None, "last_below": failed[-1] if failed else None,
        })
if out["max_distance_error_m"] > 1e-5 or out["max_control_error"] > 1e-5:
    raise RuntimeError("保存した制御値が一致しません")
with Path("report.json").open("x", encoding="utf-8") as report:
    json.dump(out, report, allow_nan=False)
