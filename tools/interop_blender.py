"""Blender 4.5 で MMD 由来の 30 fps GLB を編集用に保存、または GLB に再出力する。"""
import argparse
import json
import math
from pathlib import Path
import sys

import bpy
import numpy as np
from mathutils import Quaternion

sys.path.insert(0, str(Path(__file__).resolve().parent))
from interop_msaa import is_output_camera, source_camera
from interop_sdef import restore_bdef_sums, restore_sdef


parser = argparse.ArgumentParser()
parser.add_argument("source", type=Path)
parser.add_argument("output", type=Path)
parser.add_argument("--edit", type=int, help="指定フレームの右手首とまばたきを変更")
parser.add_argument("--template", type=Path, help="同じ PMX から用意した編集用 blend")
parser.add_argument("--tracks", choices=("model", "camera", "all"),
                    help="テンプレートで差し替える動き。既定は model")
parser.add_argument("--optimize-animation", action="store_true",
                    help="GLB 再出力時に Blender の定数キー最適化を有効にする。微小な移動を省略する場合があります")
args = parser.parse_args(sys.argv[sys.argv.index("--") + 1:])
editing_blend = args.source.suffix.lower() == ".blend"
output = args.output.resolve()
blend_only = output.suffix.lower() == ".blend"
blend = output if blend_only else output.with_suffix(".blend")
if output.suffix.lower() not in (".glb", ".blend") or output.exists() or blend.exists():
    parser.error("出力には未使用の .glb と .blend が必要です")
if args.optimize_animation and blend_only:
    parser.error("--optimize-animation は GLB への再出力専用です")
if args.tracks and not args.template:
    parser.error("--tracks の指定には --template が必要です")
if args.template:
    if (args.source.suffix.lower() != ".glb" or args.template.suffix.lower() != ".blend"
            or not args.template.is_file()):
        parser.error("アニメーションを持つ GLB と既存の .blend テンプレートを指定してください")
    if not blend_only:
        parser.error("差し替え先は新規の .blend を指定し、GLB への再出力は別途行ってください")


def check(status):
    if "FINISHED" not in status:
        raise RuntimeError(str(status))


def focal_length(frame, angle):
    if not 0 < angle < 180:
        raise ValueError(f"フレーム {frame} の垂直画角が不正です")
    return 18 / math.tan(math.radians(angle) / 2)


def active_lens_curve(data):
    anim = data.animation_data
    if not anim or not anim.action:
        return None
    return next((curve for layer in anim.action.layers for strip in layer.strips
                 for bag in strip.channelbags if bag.slot == anim.action_slot
                 for curve in bag.fcurves if curve.data_path == "lens" and not curve.mute), None)


if editing_blend:
    check(bpy.ops.wm.open_mainfile(filepath=str(args.source.resolve()),
                                   load_ui=False, use_scripts=False))
    scene = bpy.context.scene
    if scene.frame_start != 0 or scene.render.fps / scene.render.fps_base != 30:
        parser.error("GLB から作成した 30 fps、開始 0 の blend を指定してください")
else:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.fps = 30
    scene.frame_start = 0
    check(bpy.ops.import_scene.gltf(filepath=str(args.source.resolve())))
    restore_sdef(scene)
    restore_bdef_sums(scene)
# 秒からフレームへの変換で生じた丸め誤差を補正する。
for action in bpy.data.actions:
    curves = (curve for layer in action.layers for strip in layer.strips
              for bag in strip.channelbags for curve in bag.fcurves)
    for curve in curves:
        points = curve.keyframe_points
        if not points:
            continue
        values = np.empty((len(points), 2), dtype=np.float32)
        points.foreach_get("co", values.ravel())
        frames = np.rint(values[:, 0])
        if not np.isfinite(values).all() or np.any(np.abs(values[:, 0] - frames) > 0.001):
            raise ValueError("30fps の整数フレームと有限なキー値が必要です")
        values[:, 0] = frames
        points.foreach_set("co", values.ravel())
        curve.update()
scene.frame_end = max([round(a.frame_range[1]) for a in bpy.data.actions] + [0])
# 透視カメラの画角と回転中心までの距離は glTF のノード変換から独立している。
# モデル側のアクションはそのままにして、レンズのキーを 30 fps で復元する。
for camera in scene.objects:
    if camera.type != "CAMERA" or "mdsCameraV1" not in camera:
        continue
    optics = json.loads(camera["mdsCameraV1"])
    if not isinstance(optics, list) or not 0 < len(optics) <= 1_000_000:
        raise ValueError("カメラのサンプル数が範囲外です")
    if camera.data.type != "PERSP":
        raise ValueError("MMD カメラは透視投影のみ対応しています")
    scene.frame_end = max(scene.frame_end, len(optics) - 1)
    if editing_blend:
        # 元のベイク範囲を保持し、本体・レンズの編集で延長された区間も評価する。
        # 別シーンや無関係なアクションの末尾までは延長しない。
        end = len(optics) - 1
        for owner in (camera, camera.data):
            anim = owner.animation_data
            if anim and anim.action:
                end = max(end, round(anim.action.frame_range[1]))
        if end >= 1_000_000:
            raise ValueError("編集後のカメラの最終フレームは 999999 以下にしてください")
        # 標準の glTF ノード変換だけではレンズや回転中心への距離を渡せない。
        lens_curve = active_lens_curve(camera.data)
        updated = []
        for frame in range(end + 1):
            scene.frame_set(frame)
            data = camera.data
            if data.type != 'PERSP' or data.sensor_fit != 'VERTICAL':
                raise ValueError("垂直画角の透視カメラを指定してください")
            # 旧版の blend や直接編集した F カーブでは丸め前の値も確認する。
            if data.lens == 1 and lens_curve and lens_curve.evaluate(frame) < 1:
                raise ValueError(f"フレーム {frame} の焦点距離が Blender の下限 1 mm を下回ります")
            angle = math.degrees(2 * math.atan(data.sensor_height / (2 * data.lens)))
            focal_length(frame, angle)
            updated.append([camera["MMD distance"], angle])
        camera["mdsCameraV1"] = json.dumps(updated, separators=(',', ':'), allow_nan=False)
        scene.frame_set(0)
        continue
    # 36 mm 換算で焦点距離が Blender の下限 1 mm を割る広角では、
    # 全キーとセンサー高を同じ倍率で拡大し、焦点距離の線形補間も保つ。
    shortest = min(focal_length(i, pair[1]) for i, pair in enumerate(optics))
    scale = 2 ** max(0, math.ceil(-math.log2(shortest)))
    lens = []
    distance = []
    for frame, (d, angle) in enumerate(optics):
        if not math.isfinite(d):
            raise ValueError("カメラの距離が不正です")
        lens.extend((frame, scale * focal_length(frame, angle)))
        distance.extend((frame, d))
    scene.camera = camera
    camera.data.sensor_fit = "VERTICAL"
    camera.data.sensor_height = 36 * scale
    camera["MMD distance"] = optics[0][0]
    for owner, path, samples in [(camera.data, "lens", lens),
                                 (camera, '["MMD distance"]', distance)]:
        owner.keyframe_insert(data_path=path, frame=0)
        channel = owner.animation_data
        curve = next(c for layer in channel.action.layers for strip in layer.strips
                     for bag in strip.channelbags if bag.slot == channel.action_slot
                     for c in bag.fcurves if c.data_path == path)
        curve.keyframe_points.add(len(optics) - 1)
        curve.keyframe_points.foreach_set("co", samples)
        for point in curve.keyframe_points:
            point.interpolation = "LINEAR"
        curve.update()
    scene.frame_set(0)

if args.template:
    from interop_template import replace_tracks
    scene = replace_tracks(scene, args.template.resolve(), args.tracks or "model")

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
    mesh = next(o for o in scene.objects if o.type == "MESH" and o.data.shape_keys)
    blink = mesh.data.shape_keys.key_blocks["まばたき"]
    blink.value = 0.1 if blink.value > 0.5 else 0.9
    blink.keyframe_insert(data_path="value", frame=f)
check(bpy.ops.wm.save_as_mainfile(filepath=str(blend), compress=blend_only))
if not blend_only:
    check(bpy.ops.wm.open_mainfile(filepath=str(blend), use_scripts=False))
    # 合成で参照する別シーンのカメラも依存グラフに入ることがある。
    # 保存済みの blend は変更せず、書き出しの対象を編集シーンに限定する。
    # 画素位置を合わせる補助カメラは描画専用。交換用には追従元の透視カメラを残す。
    scene = bpy.context.scene
    if scene.camera and is_output_camera(scene.camera):
        scene.camera = source_camera(scene)
    active_objects = set(scene.objects)
    for obj in bpy.data.objects:
        if obj not in active_objects or is_output_camera(obj):
            obj.hide_render = True
    # Blender の定数判定は 0.0001 m 未満の移動も両端のキーにまとめる。
    # 既定では微小な並進と表情の途中のキーを保持する。最適化を選ぶと
    # Blender 4.5 の標準設定に合わせて定数ボーンも最小限のキーで残す。
    check(bpy.ops.export_scene.gltf(
        filepath=str(output), export_format="GLB", export_extras=True,
        export_attributes=True, use_renderable=True, use_active_scene=True,
        export_armature_object_remove=True,
        export_cameras=True, export_frame_range=True, export_force_sampling=True,
        export_optimize_animation_size=args.optimize_animation,
        export_optimize_animation_keep_anim_armature=args.optimize_animation,
        export_optimize_animation_keep_anim_object=False,
        export_animation_mode="ACTIVE_ACTIONS", export_def_bones=False,
    ))
