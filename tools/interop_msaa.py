"""Blender 4.5 の編集用 .blend から MMD の画素配置で描画するコピーを作る。"""
import argparse
from pathlib import Path
import sys

import bpy


# MMD と同じ半画素の移動を施す。ラスターの Y 軸は上向き。
OSL = """shader mmd_msaa4(
    float focal_mm = 50.0,
    float sensor_mm = 36.0,
    float width_px = 1280.0,
    float height_px = 720.0,
    output point position = 0.0,
    output vector direction = 0.0,
    output color throughput = 1.0)
{
    point uv = camera_shader_raster_position();
    vector rng = camera_shader_random_sample();
    int k = min(3, (int)floor(rng[0] * 4.0));
    float sx = (2.0 * k - 3.0) / 8.0;
    float sy = (k == 0 ? -1.0 : (k == 1 ? 3.0 : (k == 2 ? -3.0 : 1.0))) / 8.0;
    float scale = sensor_mm / (height_px * focal_mm);
    float x = floor(uv[0] * width_px) - width_px * 0.5 + sx;
    float y = floor(uv[1] * height_px) - height_px * 0.5 + 1.0 + sy;
    direction = normalize(vector(x * scale, y * scale, 1.0));
}
"""


def is_output_camera(obj):
    return obj.type == "CAMERA" and obj.data.type == "CUSTOM" and obj.get("mdsMsaa4")


def source_camera(scene):
    """テンプレートで曲線を更新するときも、透視カメラを編集する。"""
    camera = scene.camera
    if not camera or not is_output_camera(camera):
        return camera
    links = [c for c in camera.constraints if c.type == "COPY_TRANSFORMS" and not c.mute]
    if len(links) != 1 or not links[0].target:
        raise ValueError("4X の追従先に編集用カメラを指定してください")
    source = links[0].target
    if source.type != "CAMERA" or source.name not in scene.objects or source.data.type != "PERSP":
        raise ValueError("4X と同じシーンの透視カメラを指定してください")
    return source


def follow_lens(dest, path, source):
    driver = dest.driver_add(path).driver
    driver.type = "AVERAGE"
    var = driver.variables.new()
    var.type = "SINGLE_PROP"
    target = var.targets[0]
    target.id_type = "CAMERA"
    target.id = source
    target.data_path = "lens"


def animated_paths(owner):
    """選択中のアクションスロット、NLA、ドライバーが変更するプロパティを返す。"""
    anim = owner.animation_data
    if not anim:
        return set()
    paths = {curve.data_path for curve in anim.drivers}
    sources = [anim]
    for track in anim.nla_tracks:
        sources.extend(track.strips)
    while sources:
        source = sources.pop()
        if getattr(source, "type", None) == "META":
            sources.extend(source.strips)
        action = getattr(source, "action", None)
        if action:
            for layer in action.layers:
                for strip in layer.strips:
                    for bag in strip.channelbags:
                        if bag.slot == source.action_slot:
                            paths.update(curve.data_path for curve in bag.fcurves)
    return paths


def check_scene(scene, foreground):
    if not getattr(bpy.app.build_options, "cycles_osl", False):
        raise ValueError("OSL を含む Cycles が必要です")
    c = scene.camera
    if c is None or c.data.type != "PERSP" or c.data.sensor_fit != "VERTICAL":
        raise ValueError("垂直合わせの透視カメラが必要です")
    if c.data.dof.use_dof or any(m.camera for m in scene.timeline_markers):
        raise ValueError("被写界深度またはカメラ切替を使用するシーンには対応していません")
    if any(is_output_camera(obj) for obj in scene.objects):
        raise ValueError("出力カメラを追加済みです")
    r = scene.render
    if r.use_border or r.use_multiview or r.pixel_aspect_x != r.pixel_aspect_y:
        raise ValueError("正方画素で、領域指定とマルチビューを解除してください")
    if r.use_motion_blur:
        raise ValueError("モーションブラーを解除してください")
    if scene.sequence_editor and r.use_sequencer and scene.sequence_editor.strips:
        raise ValueError("合成タイムラインから参照する 3D シーンを指定してください")
    # Blender 5 では use_nodes が常に真で、合成の有無は compositing_node_group が示す。
    composited = scene.compositing_node_group if hasattr(scene, "compositing_node_group") else scene.use_nodes
    if composited and r.use_compositing and not foreground:
        raise ValueError("既存のコンポジットがあります。前景を直接使う場合は --foreground を指定してください")
    locked = {
        "cycles.samples", "cycles.use_sample_subset", "cycles.use_layer_samples",
        "cycles.time_limit", "cycles.pixel_filter_type", "cycles.sampling_pattern",
        "cycles.use_adaptive_sampling", "cycles.use_denoising", "cycles.device",
        "render.resolution_x", "render.resolution_y", "render.resolution_percentage",
    }
    changed = animated_paths(scene) & locked
    if changed:
        raise ValueError("4 点描画の設定を変更するアニメーションがあります " + ", ".join(sorted(changed)))
    shift = c.data.shift_x * r.resolution_y, c.data.shift_y * r.resolution_y
    if not any(max(abs(i-j) for i, j in zip(shift, v)) < 1.e-4 for v in [(0, 0), (-.5, .5)]):
        raise ValueError("カメラのシフトは 0 または MMD 用の半画素補正に限定しています")
    anim = c.data.animation_data
    if (anim and anim.nla_tracks) or animated_paths(c.data) & {"shift_x", "shift_y", "sensor_height", "sensor_fit"}:
        raise ValueError("レンズの NLA、シフトとセンサーサイズのアニメーションは対象外です")


def install(scene, foreground=False, size=None):
    """位置・回転と焦点距離を元のカメラから受け取る出力カメラを追加する。"""
    check_scene(scene, foreground)
    from cycles.osl import update_custom_camera_shader
    source = scene.camera
    r = scene.render
    if size:
        if any(n < 4 or n > 65536 for n in size):
            raise ValueError("出力サイズは各軸 4〜65536 ピクセルを指定してください")
        r.resolution_x, r.resolution_y = size
    r.resolution_percentage = 100
    r.engine = "CYCLES"
    r.use_persistent_data = True
    if foreground:
        r.use_compositing = False
    scene.cycles.device = "CPU"
    scene.cycles.samples = 4
    # 元のレイヤーの設定値は残し、出力にはシーンの 4 サンプルを使用する。
    scene.cycles.use_layer_samples = "IGNORE"
    scene.cycles.use_sample_subset = False
    scene.cycles.time_limit = 0.0
    scene.cycles.pixel_filter_type = "BOX"
    scene.cycles.use_adaptive_sampling = False
    scene.cycles.use_denoising = False
    # サンプリング方式を明示的に選択する間だけデバッグ用の設定を使う。
    prefs = bpy.context.preferences
    show = prefs.view.show_developer_ui
    prefs.view.show_developer_ui = True
    flag = prefs.experimental.use_cycles_debug
    try:
        prefs.experimental.use_cycles_debug = True
        scene.cycles.sampling_pattern = "SOBOL_BURLEY"
    finally:
        prefs.experimental.use_cycles_debug = flag
        prefs.view.show_developer_ui = show
    data = source.data.copy()
    data.animation_data_clear()
    for key in list(data.keys()):
        if key.startswith("mds"):
            del data[key]
    data.background_images.clear()
    data.name = "MMD 4X"
    data.type = "CUSTOM"
    data.shift_x = data.shift_y = 0
    text = bpy.data.texts.new("MMD 4X.osl")
    text.write(OSL)
    data.custom_mode = "INTERNAL"
    data.custom_shader = text
    camera = bpy.data.objects.new("4X  |  MMD", data)
    scene.collection.objects.link(camera)
    camera.constraints.new("COPY_TRANSFORMS").target = source
    camera.hide_select = True
    camera["mdsMsaa4"] = True
    scene.camera = camera
    if not update_custom_camera_shader(data, print):
        raise RuntimeError("出力カメラの OSL をコンパイルできません")
    data.cycles_custom["width_px"] = float(r.resolution_x)
    data.cycles_custom["height_px"] = float(r.resolution_y)
    data.cycles_custom["sensor_mm"] = float(source.data.sensor_height)
    data.cycles_custom["focal_mm"] = float(source.data.lens)
    follow_lens(data, 'cycles_custom["focal_mm"]', source.data)
    follow_lens(data, "lens", source.data)
    if bpy.context.screen:
        for area in bpy.context.screen.areas:
            if area.type == "VIEW_3D":
                space = area.spaces.active
                space.use_local_camera = True
                space.camera = source
    bpy.context.view_layer.update()
    return camera


def main(argv):
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("source", type=Path)
    p.add_argument("output", type=Path)
    p.add_argument("--size", type=int, nargs=2, metavar=("幅", "高さ"))
    p.add_argument("--scene", help="対象の 3D シーン。省略時は開いたときのシーン")
    p.add_argument("--foreground", action="store_true", help="3D シーンの既存コンポジットを描画に使用しない")
    a = p.parse_args(argv)
    src, dst = a.source.resolve(), a.output.resolve()
    if src.suffix.lower() != ".blend" or not src.is_file():
        p.error("既存の .blend を指定してください")
    if dst.suffix.lower() != ".blend" or dst.exists() or a.output.is_symlink() or not dst.parent.is_dir():
        p.error("出力先は既存のディレクトリ内の未使用の .blend を指定してください")
    if "FINISHED" not in bpy.ops.wm.open_mainfile(filepath=str(src), use_scripts=False):
        raise RuntimeError("入力を開けません")
    if a.scene:
        if a.scene not in bpy.data.scenes:
            p.error("対象シーンが見つかりません")
        bpy.context.window.scene = bpy.data.scenes[a.scene]
    scene = bpy.context.scene
    result = install(scene, a.foreground, a.size)
    scene.render.filepath = "//renders/" + dst.stem + "-####"
    if "FINISHED" not in bpy.ops.wm.save_as_mainfile(filepath=str(dst), relative_remap=True, compress=True):
        raise RuntimeError("出力ファイルを保存できません")
    print("編集用", result.constraints[0].target.name, "出力用", result.name, "保存先", dst)


if __name__ == "__main__":
    main(sys.argv[sys.argv.index("--") + 1:])
