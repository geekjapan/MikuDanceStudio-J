"""Blender 4.5 で MMD 由来の 30fps GLB を保存・再読込・再出力する。"""
import argparse
from pathlib import Path
import sys

import bpy
from mathutils import Quaternion


parser = argparse.ArgumentParser()
parser.add_argument("source", type=Path)
parser.add_argument("output", type=Path)
parser.add_argument("--edit", type=int, help="指定フレームの右手首とまばたきを変更")
args = parser.parse_args(sys.argv[sys.argv.index("--") + 1:])
output = args.output.resolve()
blend = output.with_suffix(".blend")
if output.suffix.lower() != ".glb" or output.exists() or blend.exists():
    parser.error("出力には未使用の .glb と .blend が必要です")


def check(status):
    if "FINISHED" not in status:
        raise RuntimeError(str(status))


bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = 30
scene.frame_start = 0
check(bpy.ops.import_scene.gltf(filepath=str(args.source.resolve())))
# 秒からフレームへの変換で生じた丸め誤差を補正する。
for action in bpy.data.actions:
    curves = (curve for layer in action.layers for strip in layer.strips
              for bag in strip.channelbags for curve in bag.fcurves)
    for curve in curves:
        for point in curve.keyframe_points:
            frame = round(point.co.x)
            if abs(frame - point.co.x) > 0.001:
                raise ValueError("30fps の整数フレームが必要です")
            point.co.x = frame
        curve.update()
scene.frame_end = max([round(a.frame_range[1]) for a in bpy.data.actions] + [1])
if args.edit is not None:
    f = args.edit
    if not 0 <= f <= scene.frame_end:
        parser.error("編集フレームが範囲外です")
    scene.frame_set(f)
    arm = next(o for o in scene.objects if o.type == "ARMATURE")
    wrist = arm.pose.bones["右手首"]
    wrist.rotation_mode = "QUATERNION"
    wrist.rotation_quaternion.rotate(Quaternion((1, 0, 0), 0.25))
    wrist.keyframe_insert(data_path="rotation_quaternion", frame=f)
    mesh = next(o for o in scene.objects if o.type == "MESH")
    blink = mesh.data.shape_keys.key_blocks["まばたき"]
    blink.value = 0.1 if blink.value > 0.5 else 0.9
    blink.keyframe_insert(data_path="value", frame=f)
check(bpy.ops.wm.save_as_mainfile(filepath=str(blend)))
check(bpy.ops.wm.open_mainfile(filepath=str(blend)))
check(bpy.ops.export_scene.gltf(
    filepath=str(output), export_format="GLB", export_extras=True,
    export_frame_range=True, export_force_sampling=True,
    export_animation_mode="ACTIVE_ACTIONS", export_def_bones=False,
))
