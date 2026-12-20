"""同じモデルの 30 fps ベイクを、調整済みの Blender 4.5 シーンで差し替える。"""
import bpy
import numpy as np

from interop_msaa import is_output_camera, source_camera


def _single(items, label):
    if len(items) != 1:
        raise ValueError(f"{label} が 1 件必要です（検出数 {len(items)}）")
    return items[0]


def _root(scene):
    return _single([o for o in scene.objects if "mdsPmx" in o], "PMX 識別情報")


def _profile(scene, tracks):
    if scene.frame_start != 0 or scene.render.fps / scene.render.fps_base != 30:
        raise ValueError("開始 0、30 fps のシーンを指定してください")
    root = _root(scene)
    signature = (root["mdsPmx"], float(root["mdsScale"]), scene.frame_end)
    owners = {}
    if tracks != "camera":
        rig = _single([o for o in scene.objects if o.type == "ARMATURE"], "アーマチュア")
        owners["bone"] = rig
        shapes = [o.data.shape_keys for o in scene.objects
                  if o.type == "MESH" and o.data.shape_keys]
        if shapes:
            owners["morph"] = _single(shapes, "表情用シェイプキー")
        signature += (tuple((b.name, b.parent and b.parent.name,
                             tuple(v for row in b.matrix_local for v in row))
                            for b in rig.data.bones),)
    if tracks != "model":
        cam = source_camera(scene)
        if (not cam or "mdsCameraV1" not in cam or cam.data.type != "PERSP"
                or cam.data.sensor_fit != "VERTICAL"):
            raise ValueError("MMD の距離と画角を持つ透視カメラが必要です")
        owners.update(camera=cam, lens=cam.data)
    curves = {}
    for role, owner in owners.items():
        anim = owner.animation_data
        if not anim or not anim.action or not anim.action_slot or not anim.action.is_editable:
            raise ValueError(f"{role} に編集できるアクションがありません")
        bags = [bag for layer in anim.action.layers for strip in layer.strips
                for bag in strip.channelbags if bag.slot == anim.action_slot]
        for curve in _single(bags, role).fcurves:
            key = (role, curve.data_path, curve.array_index)
            if (key in curves or curve.modifiers or curve.mute or curve.lock or curve.sampled_points
                    or not curve.keyframe_points):
                raise ValueError(f"通常のキーを持つベイク済みの曲線が必要です {key}")
            owner.path_resolve(curve.data_path)
            curves[key] = curve
    if not curves:
        raise ValueError("差し替えるアニメーションがありません")
    return signature, curves


def _samples(curve):
    keys = curve.keyframe_points
    points = np.empty((len(keys), 2), dtype=np.float32)
    modes = np.empty(len(keys), dtype=np.int32)
    keys.foreach_get("co", points.ravel())
    keys.foreach_get("interpolation", modes)
    linear = bpy.types.Keyframe.bl_rna.properties["interpolation"].enum_items["LINEAR"].value
    if not np.all(modes == linear):
        raise ValueError(f"線形補間でベイクした GLB が必要です {curve.data_path}")
    return points, modes


def replace_tracks(source, template, tracks):
    # open_mainfile 後に元の RNA オブジェクトへアクセスできないため、
    # 元のファイルから持ち越すものは数値と文字列だけにする。
    signature, curves = _profile(source, tracks)
    take = {key: _samples(curve) for key, curve in curves.items()}
    motion_hash = _root(source).get("mdsVmd")
    optics = {}
    if tracks != "model":
        height = source_camera(source).data.sensor_height
        optics = {key: source_camera(source).get(key) for key in ("mdsCameraV1", "mdsCameraKeysV1")}
    status = bpy.ops.wm.open_mainfile(filepath=str(template), load_ui=True, use_scripts=False)
    if "FINISHED" not in status:
        raise ValueError("テンプレートを開けません")
    scene = bpy.context.scene
    target, curves = _profile(scene, tracks)
    if signature != target:
        raise ValueError("PMX、倍率、終了フレームまたは骨格がテンプレートと異なります")
    if take.keys() != curves.keys():
        raise ValueError("差し替える曲線の種類が異なります。同じ PMX のベイクを指定してください")
    root = _root(scene)
    # 動きとカメラを別の入力から合成すると、単一の元 VMD として照合できない。
    if tracks != "all" and motion_hash != root.get("mdsVmd"):
        motion_hash = None
    if motion_hash is not None:
        root["mdsVmd"] = motion_hash
    elif "mdsVmd" in root:
        del root["mdsVmd"]
    # 既存のアクションとスロットへの参照を保ち、別シーンの合成・材質・音声を残す。
    for key, curve in curves.items():
        points, modes = take[key]
        keys = curve.keyframe_points
        if len(keys) != len(points):
            keys.clear()
            keys.add(len(points))
        keys.foreach_set("co", points.ravel())
        keys.foreach_set("interpolation", modes)
        curve.update()
    camera = source_camera(scene) if optics else None
    if camera and camera.data.sensor_height != height:
        camera.data.sensor_height = height
        for obj in scene.objects:
            if is_output_camera(obj) and any(getattr(c, "target", None) == camera for c in obj.constraints):
                if "sensor_mm" not in obj.data.cycles_custom and height != 36:
                    raise ValueError("広角に対応する 4X カメラをテンプレートに作成し直してください")
                obj.data.sensor_height = height
                if "sensor_mm" in obj.data.cycles_custom:
                    obj.data.cycles_custom["sensor_mm"] = height
    for key, value in optics.items():
        if value is not None:
            camera[key] = value
        elif key in camera:
            del camera[key]
    scene.frame_set(scene.frame_current)
    print(f"テンプレートで {len(take)} 本の曲線を差し替えました（{tracks}）")
    return scene
