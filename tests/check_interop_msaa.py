"""Blender 4.5・5.2 の変換コピーを実際に描き、4 点の寄与率を確認する。"""
from math import pi
from pathlib import Path
import sys
import tempfile

import bpy
from cycles.osl import update_custom_camera_shader
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import interop_msaa


def setup():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    bpy.ops.object.camera_add()
    scene.camera = bpy.context.object
    scene.camera.data.sensor_fit = "VERTICAL"
    scene.camera.data.sensor_height = 36
    scene.world = bpy.data.worlds.new("White")
    # Blender 5 の World は color を見ず、必ずノードを使う。
    if not scene.world.node_tree:
        scene.world.use_nodes = True
    background = next(n for n in scene.world.node_tree.nodes if n.type == "BACKGROUND")
    background.inputs["Color"].default_value = (1, 1, 1, 1)
    return scene


def check_render(folder):
    scene = setup()
    scene.cycles.samples = 8
    scene.cycles.use_sample_subset = True
    scene.cycles.sample_offset = 2
    scene.cycles.sample_subset_length = 1
    scene.cycles.time_limit = 0.001
    scene.view_layers[0].samples = 1
    scene.view_layers.new("Other").samples = 7
    scene.view_layers["Other"].use = False
    camera = interop_msaa.install(scene, size=(64, 36)).data
    # 最初の 3 点で順に赤・緑・青を 1 だけ増やし、4 点目は白のままにする。
    # 白い背景で全成分が 1.25 なら、4 点の寄与は各 1/4。
    source = camera.custom_shader
    mark = "direction = normalize"
    colors = "throughput = color(k == 0 ? 2 : 1, k == 1 ? 2 : 1, k == 2 ? 2 : 1);"
    source.clear()
    source.write(interop_msaa.OSL.replace(mark, colors + "\n    " + mark))
    assert update_custom_camera_shader(camera, print)
    dst = str(folder / "copy.blend")
    bpy.ops.wm.save_as_mainfile(filepath=dst)
    bpy.ops.wm.open_mainfile(filepath=dst, use_scripts=False)
    scene = bpy.context.scene
    assert scene.cycles.samples == 4 and scene.cycles.time_limit == 0
    assert not scene.cycles.use_sample_subset
    assert scene.cycles.use_layer_samples == "IGNORE"
    assert [layer.samples for layer in scene.view_layers] == [1, 7]
    scene.render.image_settings.file_format = "OPEN_EXR"
    scene.render.image_settings.color_depth = "32"
    for i, layer in enumerate(scene.view_layers):
        for other in scene.view_layers:
            other.use = other == layer
        scene.render.filepath = str(folder / f"points-{i}.exr")
        bpy.ops.render.render(write_still=True)
        image = bpy.data.images.load(scene.render.filepath)
        colors = np.asarray(image.pixels[:]).reshape(36, 64, 4)[:, :, :3]
        np.testing.assert_allclose(colors, 1.25, rtol=0, atol=1.e-5)
        bpy.data.images.remove(image)


def render_materials(folder, cull):
    scene = setup()
    scene.render.film_transparent = True
    scene.camera.data.lens = 36
    for x, backface, one_sided, textured in [
        (-1.5, True, True, False),
        (-0.5, True, False, False),
        (0.5, False, True, False),
        (1.5, False, True, True),
    ]:
        bpy.ops.mesh.primitive_plane_add(size=0.8, location=(x, 0, -3))
        plane = bpy.context.object
        if backface:
            plane.rotation_euler.x = pi
        material = bpy.data.materials.new("Plane")
        material.use_nodes = True
        material.use_backface_culling = cull and one_sided
        plane.data.materials.append(material)
        tree = material.node_tree
        output = tree.get_output_node("CYCLES")
        emission = tree.nodes.new("ShaderNodeEmission")
        if textured:
            image = bpy.data.images.new("Semi-transparent", 1, 1, alpha=True, float_buffer=True)
            image.pixels[:] = (1, 1, 1, 0.5)
            image.pack()
            texture = tree.nodes.new("ShaderNodeTexImage")
            texture.image = image
            transparent = tree.nodes.new("ShaderNodeBsdfTransparent")
            mix = tree.nodes.new("ShaderNodeMixShader")
            tree.links.new(texture.outputs["Alpha"], mix.inputs[0])
            tree.links.new(transparent.outputs[0], mix.inputs[1])
            tree.links.new(emission.outputs[0], mix.inputs[2])
            tree.links.new(mix.outputs[0], output.inputs["Surface"])
        else:
            tree.links.new(emission.outputs[0], output.inputs["Surface"])
    transparent_limit = scene.cycles.transparent_max_bounces
    interop_msaa.install(scene, size=(64, 36))
    assert scene.cycles.transparent_max_bounces == transparent_limit
    blend = str(folder / f"material-{cull}.blend")
    bpy.ops.wm.save_as_mainfile(filepath=blend)
    bpy.ops.wm.open_mainfile(filepath=blend, use_scripts=False)
    scene = bpy.context.scene
    scene.render.image_settings.file_format = "OPEN_EXR"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.image_settings.color_depth = "32"
    scene.render.filepath = str(folder / f"material-{cull}.exr")
    bpy.ops.render.render(write_still=True)
    image = bpy.data.images.load(scene.render.filepath)
    return np.asarray(image.pixels[:]).reshape(36, 64, 4)


def check_backfaces(folder):
    original = render_materials(folder, cull=False)
    culled = render_materials(folder, cull=True)
    assert original[18, 14, 3] == 1
    assert culled[18, 14, 3] == 0
    assert original[18, 26, 3] == original[18, 38, 3] == 1
    assert 0 < original[18, 50, 3] < 1
    np.testing.assert_array_equal(culled[:, 20:], original[:, 20:])
    np.testing.assert_array_equal(culled[:, :20], 0)


def check_override(kind):
    scene = setup()
    camera = scene.camera
    if kind == "driver":
        scene.cycles.driver_add("samples").driver.expression = "1"
    else:
        scene.cycles.keyframe_insert("samples", frame=1)
        if kind == "nla":
            anim = scene.animation_data
            action = anim.action
            anim.action = None
            anim.nla_tracks.new().strips.new("Override", 1, action)
    try:
        interop_msaa.install(scene)
    except ValueError as exc:
        assert "cycles.samples" in str(exc)
        assert scene.camera == camera
    else:
        raise AssertionError(kind)


def check_compositor():
    scene = setup()
    if hasattr(scene, "compositing_node_group"):
        scene.compositing_node_group = bpy.data.node_groups.new("Comp", "CompositorNodeTree")
    else:
        scene.use_nodes = True
    try:
        interop_msaa.install(scene)
    except ValueError as exc:
        assert "--foreground" in str(exc)
    else:
        raise AssertionError("合成ノードのあるシーンを受け付けた")
    interop_msaa.install(scene, foreground=True)
    assert not scene.render.use_compositing


if __name__ == "__main__":
    check_compositor()
    for kind in ("key", "driver", "nla"):
        check_override(kind)
    with tempfile.TemporaryDirectory() as tmp:
        check_render(Path(tmp))
        check_backfaces(Path(tmp))
    print("4 点の寄与率と既存設定の検査に合格しました")
