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


def supports_face_split(material):
    if material is None or material.node_tree is None or material.animation_data:
        return False
    tree = material.node_tree
    if tree.animation_data:
        return False
    output = tree.get_output_node("CYCLES")
    if (output is None or output.inputs["Displacement"].is_linked
            or output.inputs["Volume"].is_linked or not output.inputs["Surface"].is_linked):
        return False
    # Object-dependent inputs can produce different values on the shadow copy.
    supported = {
        "OUTPUT_MATERIAL", "BSDF_PRINCIPLED", "EMISSION", "TEX_IMAGE",
        "UVMAP", "NORMAL_MAP", "RGB", "VALUE", "MIX_SHADER", "BSDF_TRANSPARENT",
    }
    # Object copies retain their color and pass index, and follow the original location.
    # Per-instance and random values can differ for the shadow copy.
    copied_outputs = {"Location", "Color", "Alpha", "Object Index"}
    return all(
        node.type in supported or (
            node.type == "OBJECT_INFO" and all(
                not socket.is_linked or socket.identifier in copied_outputs
                for socket in node.outputs
            )
        )
        for node in tree.nodes
    )


def supports_mesh_split(obj):
    if (obj.type != "MESH" or obj.is_instancer or obj.library or obj.override_library
            or len(obj.users_scene) != 1 or obj.hide_render or not obj.visible_camera):
        return False
    if any(modifier.type != "ARMATURE" for modifier in obj.modifiers):
        return False
    paths = animated_paths(obj)
    if (paths & {"hide_render", "hide_viewport", "visible_camera", "active_shape_key_index", "show_only_shape_key"}
            or any(path.startswith("modifiers[") for path in paths)):
        return False
    parent = obj
    while parent:
        if (parent.matrix_world.to_3x3().determinant() <= 0 or parent.constraints
                or parent.rigid_body or animated_paths(parent) & {"scale", "delta_scale"}):
            return False
        parent = parent.parent
    return all(supports_face_split(slot.material) for slot in obj.material_slots)


def face_split_nodes(camera, materials, preserve_normals):
    tree = bpy.data.node_groups.new("MMD camera and shadow faces", "GeometryNodeTree")
    tree.interface.new_socket(name="Geometry", in_out="INPUT", socket_type="NodeSocketGeometry")
    tree.interface.new_socket(name="Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")
    shadow = tree.interface.new_socket(name="Shadow copy", in_out="INPUT", socket_type="NodeSocketBool")
    nodes, links = tree.nodes, tree.links
    source = nodes.new("NodeGroupInput")
    output = nodes.new("NodeGroupOutput")
    eye = nodes.new("GeometryNodeObjectInfo")
    eye.transform_space = "RELATIVE"
    eye.inputs["Object"].default_value = camera
    point = nodes.new("GeometryNodeInputPosition")
    normal = nodes.new("GeometryNodeInputNormal")
    direction = nodes.new("ShaderNodeVectorMath")
    direction.operation = "SUBTRACT"
    links.new(eye.outputs["Location"], direction.inputs[0])
    links.new(point.outputs["Position"], direction.inputs[1])
    dot = nodes.new("ShaderNodeVectorMath")
    dot.operation = "DOT_PRODUCT"
    links.new(direction.outputs["Vector"], dot.inputs[0])
    links.new(normal.outputs["True Normal"], dot.inputs[1])
    backface = nodes.new("ShaderNodeMath")
    backface.operation = "LESS_THAN"
    links.new(dot.outputs["Value"], backface.inputs[0])

    match = None
    for material in materials:
        selected = nodes.new("GeometryNodeMaterialSelection")
        selected.inputs["Material"].default_value = material
        socket = selected.outputs["Selection"]
        if match is None:
            match = socket
        else:
            either = nodes.new("FunctionNodeBooleanMath")
            either.operation = "OR"
            links.new(match, either.inputs[0])
            links.new(socket, either.inputs[1])
            match = either.outputs[0]
    selected = nodes.new("FunctionNodeBooleanMath")
    selected.operation = "AND"
    links.new(backface.outputs["Value"], selected.inputs[0])
    links.new(match, selected.inputs[1])
    invert = nodes.new("FunctionNodeBooleanMath")
    invert.operation = "XOR"
    links.new(selected.outputs[0], invert.inputs[0])
    links.new(source.outputs[shadow.name], invert.inputs[1])
    delete = nodes.new("GeometryNodeDeleteGeometry")
    delete.domain = "FACE"
    delete.mode = "ONLY_FACE"
    geometry = source.outputs["Geometry"]
    if preserve_normals:
        # Evaluate the split normals before deleting neighboring faces.
        capture = nodes.new("GeometryNodeCaptureAttribute")
        capture.domain = "CORNER"
        capture.capture_items.new("VECTOR", "Prior normal")
        links.new(geometry, capture.inputs["Geometry"])
        links.new(normal.outputs["Normal"], capture.inputs["Prior normal"])
        geometry = capture.outputs["Geometry"]
    links.new(geometry, delete.inputs["Geometry"])
    links.new(invert.outputs[0], delete.inputs["Selection"])
    geometry = delete.outputs["Geometry"]
    if preserve_normals:
        restore = nodes.new("GeometryNodeSetMeshNormal")
        restore.mode = "FREE"
        restore.domain = "CORNER"
        links.new(geometry, restore.inputs["Mesh"])
        links.new(capture.outputs["Prior normal"], restore.inputs["Custom Normal"])
        geometry = restore.outputs["Mesh"]
    links.new(geometry, output.inputs["Geometry"])
    shadow_tree = tree.copy()
    shadow_tree.name = "MMD shadow faces"
    shadow_tree.interface.items_tree[shadow.name].default_value = True
    return tree, shadow_tree


def may_consume_transparency(material):
    if material is None or material.node_tree is None:
        return False
    if material.use_backface_culling:
        return True
    output = material.node_tree.get_output_node("CYCLES")
    if output is None or not output.inputs["Surface"].is_linked:
        return True
    surface = output.inputs["Surface"].links[0].from_node
    if surface.type == "EMISSION":
        return False
    if surface.type == "BSDF_PRINCIPLED":
        alpha = surface.inputs["Alpha"]
        return alpha.is_linked or alpha.default_value < 1.0
    return True


def split_backface_layers(scene, camera):
    candidates = []
    for obj in scene.objects:
        if not supports_mesh_split(obj):
            continue
        materials = [slot.material for slot in obj.material_slots]
        sided = {
            material for material in materials if material.use_backface_culling
        }
        if sided:
            candidates.append((obj, sorted(sided, key=lambda item: item.name)))
    # Dense overlaps can exhaust Cycles' transparent events before reaching the receiver.
    if not candidates:
        return
    transparent_faces = 0
    for obj in scene.objects:
        if obj.type != "MESH" or obj.hide_render or not obj.visible_camera:
            continue
        slots = [may_consume_transparency(slot.material) for slot in obj.material_slots]
        if not any(slots):
            continue
        if any(modifier.type != "ARMATURE" for modifier in obj.modifiers):
            transparent_faces = scene.cycles.transparent_max_bounces
            break
        transparent_faces += sum(slots[face.material_index] for face in obj.data.polygons
                                 if face.material_index < len(slots))
    if transparent_faces < scene.cycles.transparent_max_bounces:
        return

    for obj, materials in candidates:
        preserve_normals = any(face.use_smooth for face in obj.data.polygons)
        faces, shadows = face_split_nodes(camera, materials, preserve_normals)
        shadow = obj.copy()
        shadow.name = f"{obj.name} | MMD shadows"
        # Keep the copied animation for shader data and ray visibility. The
        # world-space Copy Transforms constraint replaces its transform.
        shadow.parent = None
        shadow.visible_camera = False
        shadow.hide_select = True
        shadow.hide_viewport = True
        transform = shadow.constraints.new("COPY_TRANSFORMS")
        transform.target = obj
        for collection in obj.users_collection:
            collection.objects.link(shadow)
        for item, tree in ((obj, faces), (shadow, shadows)):
            modifier = item.modifiers.new("MMD camera and shadow faces", "NODES")
            modifier.node_group = tree
            modifier.show_viewport = False


def cull_camera_backfaces(scene):
    """Wrap Cycles surfaces so backfaces remain available to non-camera rays."""
    materials = {
        slot.material
        for obj in scene.objects
        for slot in obj.material_slots
        if slot.material and slot.material.use_backface_culling
    }
    for material in sorted(materials, key=lambda item: item.name):
        tree = material.node_tree
        if tree is None:
            continue
        output = tree.get_output_node("CYCLES")
        if output is None or not output.inputs["Surface"].is_linked:
            continue
        surface = output.inputs["Surface"]
        original = surface.links[0].from_socket
        geometry = tree.nodes.new("ShaderNodeNewGeometry")
        light_path = tree.nodes.new("ShaderNodeLightPath")
        camera_backface = tree.nodes.new("ShaderNodeMath")
        camera_backface.operation = "MULTIPLY"
        transparent = tree.nodes.new("ShaderNodeBsdfTransparent")
        mix = tree.nodes.new("ShaderNodeMixShader")
        mix.label = "MMD camera backface culling"
        tree.links.new(geometry.outputs["Backfacing"], camera_backface.inputs[0])
        tree.links.new(light_path.outputs["Is Camera Ray"], camera_backface.inputs[1])
        tree.links.new(camera_backface.outputs[0], mix.inputs[0])
        tree.links.new(original, mix.inputs[1])
        tree.links.new(transparent.outputs[0], mix.inputs[2])
        tree.links.new(mix.outputs[0], surface)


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
    split_backface_layers(scene, source)
    cull_camera_backfaces(scene)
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
