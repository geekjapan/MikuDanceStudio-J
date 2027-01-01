"""片面の多層、部分被覆と影を、編集後に保存・再読込して確認する。"""
from math import pi
from pathlib import Path
import sys
import tempfile

import bpy
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_interop_msaa import interop_msaa, setup


def material(name, color, lit, cull):
    result = bpy.data.materials.new(name)
    result.use_nodes = True
    result.use_backface_culling = cull
    tree = result.node_tree
    if lit:
        shader = tree.nodes.get("Principled BSDF")
        shader.inputs["Base Color"].default_value = (*color, 1)
        shader.inputs["Roughness"].default_value = 1
    else:
        shader = tree.nodes.new("ShaderNodeEmission")
        shader.inputs["Color"].default_value = (*color, 1)
        tree.links.new(shader.outputs[0], tree.get_output_node("CYCLES").inputs["Surface"])
    return result


def mesh_object(scene, name, mat, faces):
    vertices = []
    polygons = []
    for x, z, half_width, back in faces:
        start = len(vertices)
        vertices.extend((x + dx, dy, z) for dx, dy in (
            (-half_width, -half_width), (half_width, -half_width),
            (half_width, half_width), (-half_width, half_width),
        ))
        indices = tuple(range(start, start + 4))
        polygons.append(indices[::-1] if back else indices)
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(vertices, [], polygons)
    mesh.materials.append(mat)
    obj = bpy.data.objects.new(name, mesh)
    scene.collection.objects.link(obj)
    return obj


def animate_armature(actor, parent):
    rig_data = bpy.data.armatures.new("Layer armature")
    rig = bpy.data.objects.new("Layer armature", rig_data)
    actor.users_collection[0].objects.link(rig)
    rig.parent = parent
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    bone = rig_data.edit_bones.new("root")
    bone.tail.y = 1
    bpy.ops.object.mode_set(mode="OBJECT")
    group = actor.vertex_groups.new(name="root")
    group.add(list(range(len(actor.data.vertices))), 1, "REPLACE")
    actor.modifiers.new("Layer armature", "ARMATURE").object = rig
    bone = rig.pose.bones["root"]
    bone.rotation_mode = "XYZ"
    for frame, angle in ((1, 0), (2, .1), (3, -.1)):
        bone.rotation_euler.z = angle
        bone.keyframe_insert("rotation_euler", frame=frame)


def capture(folder, layout, lamp, count, mode, object_info=False, armature=False):
    scene = setup()
    scene.cycles.transparent_max_bounces = 8
    scene.render.film_transparent = True
    scene.camera.data.lens = 36
    lit = lamp != "NONE"
    front = material("Receiver", (.08, .6, .1), lit, False)
    back = material("Layers", (.8, .02, .02), lit, mode == "product")
    if object_info:
        tree = back.node_tree
        info = tree.nodes.new("ShaderNodeObjectInfo")
        shader = tree.get_output_node("CYCLES").inputs["Surface"].links[0].from_node
        socket = shader.inputs["Base Color"] if lit else shader.inputs["Color"]
        tree.links.new(info.outputs["Random"], socket)
        assert not interop_msaa.supports_face_split(back)
        tree.links.new(info.outputs["Color"], socket)
        assert interop_msaa.supports_face_split(back)
    mesh_object(scene, "Receiver", front, [(0, -4, 3, False)])
    # The overlap has a layered center and independently exposed strips on either side.
    layers = [((-.32, 0, .32)[i % 3], .028 * i, .7, True) for i in range(count)]
    parent = bpy.data.objects.new("Layer motion", None)
    scene.collection.objects.link(parent)
    actors = [
        mesh_object(scene, f"Layers {i}", back, group)
        for i, group in enumerate([layers] if layout == "single" else [[face] for face in layers])
    ]
    for actor in actors:
        actor.parent = parent
        if armature:
            animate_armature(actor, parent)
        if object_info:
            actor.color = (.42, .17, .67, 1.0)
    if layout == "multi":
        for actor in actors[::2]:
            for frame, x in ((1, 0), (2, .24), (3, .24)):
                actor.location.x = x
                actor.keyframe_insert("location", frame=frame)
    for frame, x, angle in ((1, 0, .05), (2, .62, -.05), (3, .62, pi)):
        parent.location = (x, 0, -3.4)
        parent.rotation_euler.x = angle
        parent.keyframe_insert("location", frame=frame)
        parent.keyframe_insert("rotation_euler", frame=frame)
    if lit:
        background = scene.world.node_tree.nodes.get("Background")
        background.inputs["Strength"].default_value = 0
        light = bpy.data.lights.new(lamp, lamp)
        light.energy = 3 if lamp == "SUN" else 500
        obj = bpy.data.objects.new(lamp, light)
        scene.collection.objects.link(obj)
        obj.location = (.8, 1, -1)
        obj.rotation_euler = (.25, .28, 0)

    scene.frame_set(1)
    interop_msaa.install(scene, size=(64, 36))
    stem = f"{layout}-{lamp}-{count}-{mode}"
    if object_info:
        stem += "-object-info"
    if armature:
        stem += "-armature"
    blend = str(folder / f"{stem}.blend")
    bpy.ops.wm.save_as_mainfile(filepath=blend)
    bpy.ops.wm.open_mainfile(filepath=blend, use_scripts=False)
    scene = bpy.context.scene
    assert scene.cycles.transparent_max_bounces == 8
    if object_info and mode == "product":
        assert scene.objects["Layers 0 | MMD shadows"].color[:] == scene.objects["Layers 0"].color[:]
    assert scene.objects["Layer motion"].animation_data.action is not None
    scene.render.image_settings.file_format = "OPEN_EXR"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.image_settings.color_depth = "32"
    images = []
    for frame in (1, 2, 3):
        scene.frame_set(frame)
        if mode == "reference":
            for actor in scene.objects:
                if actor.type == "MESH" and actor.name.startswith("Layers "):
                    actor.visible_camera = frame == 3
        scene.render.filepath = str(folder / f"{stem}-{frame}.exr")
        bpy.ops.render.render(write_still=True)
        image = bpy.data.images.load(scene.render.filepath)
        images.append(np.array(image.pixels[:]).reshape(36, 64, 4))
        bpy.data.images.remove(image)
    return images


def check_shadow_animation(folder):
    scene = setup()
    scene.cycles.transparent_max_bounces = 8
    mat = material("Animated layers", (.8, .02, .02), True, True)
    obj = mesh_object(scene, "Animated layers", mat, [(0, -3 - i / 30, 1, True)
                                                       for i in range(12)])
    colors = ((.42, .17, .67, 1.0), (.82, .13, .32, .45), (.25, .72, .17, .7))
    for frame, visible in enumerate((True, False, True), 1):
        obj.visible_shadow = visible
        obj.color = colors[frame - 1]
        obj.keyframe_insert(data_path="visible_shadow", frame=frame)
        obj.keyframe_insert(data_path="color", frame=frame)
    scene.frame_set(1)
    interop_msaa.install(scene, size=(64, 36))
    blend = str(folder / "shadow-properties.blend")
    bpy.ops.wm.save_as_mainfile(filepath=blend)
    bpy.ops.wm.open_mainfile(filepath=blend, use_scripts=False)
    scene = bpy.context.scene
    original = scene.objects["Animated layers"]
    shadow = scene.objects["Animated layers | MMD shadows"]
    assert not shadow.visible_camera
    # The stored copy is hidden in the interactive viewport.
    shadow.hide_viewport = False
    for frame, visible in enumerate((True, False, True), 1):
        scene.frame_set(frame)
        depsgraph = bpy.context.evaluated_depsgraph_get()
        source = original.evaluated_get(depsgraph)
        driven = shadow.evaluated_get(depsgraph)
        assert source.visible_shadow == driven.visible_shadow == visible
        assert source.color[:] == driven.color[:]


def main():
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        for layout, lamp, count in (
            ("single", "NONE", 12), ("multi", "NONE", 12),
            ("single", "SUN", 8 if bpy.app.version[:2] == (5, 2) else 9),
            ("multi", "SUN", 12),
            ("single", "POINT", 12), ("single", "AREA", 12), ("single", "SPOT", 12),
        ):
            actual = capture(folder, layout, lamp, count, "product")
            reference = capture(folder, layout, lamp, count, "reference")
            for frame, (got, want) in enumerate(zip(actual, reference), 1):
                np.testing.assert_array_equal(got, want, err_msg=f"{layout} {lamp} {count} {frame}")
            assert not np.array_equal(reference[0], reference[2]), (layout, lamp, count)
            print("片面多層と影の RGBA 一致", layout, lamp, count, flush=True)

        actual = capture(folder, "single", "SUN", 12, "product", object_info=True)
        reference = capture(folder, "single", "SUN", 12, "reference", object_info=True)
        for frame, (got, want) in enumerate(zip(actual, reference), 1):
            np.testing.assert_array_equal(got, want, err_msg=f"object-info SUN {frame}")
        assert not np.array_equal(reference[0], reference[2])
        print("Object Info ありの片面多層と影の RGBA 一致", flush=True)
        actual = capture(folder, "single", "SUN", 12, "product", armature=True)
        reference = capture(folder, "single", "SUN", 12, "reference", armature=True)
        for frame, (got, want) in enumerate(zip(actual, reference), 1):
            np.testing.assert_array_equal(got, want, err_msg=f"armature SUN {frame}")
        check_shadow_animation(folder)
        print("実変形と影用複製のアニメーションを再読込後に確認", flush=True)


if __name__ == "__main__":
    main()
