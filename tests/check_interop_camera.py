"""合成カメラ VMD を Blender 4.5 で往復し、広角、単一キー、終端の編集を確認する。"""
import argparse
from pathlib import Path
import struct
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[1]
KEY = struct.Struct("<I7f24sIB")


def synthetic(angles):
    header = b"Vocaloid Motion Data 0002".ljust(30, b"\0")
    header += "カメラ・照明".encode("cp932").ljust(20, b"\0")
    header += struct.pack("<III", 0, 0, len(angles))
    interpolation = bytes([20, 107, 20, 107]) * 6
    keys = (KEY.pack(i * 10, -4 - i, 2, 1 + i, 0, 0, 0, 0, interpolation, angle, 0)
            for i, angle in enumerate(angles))
    return header + b"".join(keys) + bytes(12)


def verify(tool, blender, folder):
    def run(*args):
        subprocess.run(args, cwd=folder, check=True)

    def convert(source, output, *flags):
        run(*blender, "-P", ROOT / "tools/interop_blender.py", "--", source, output, *flags)

    for name, angles in (("single", [45]), ("usual", [45, 52, 59]), ("wide", [45, 175, 179])):
        source = synthetic(angles)
        (folder / f"{name}.vmd").write_bytes(source)
        run(tool, f"{name}.vmd", f"{name}.glb", "--model", ROOT / "tests/fixtures/rust/morph4.pmx")
        convert(f"{name}.glb", f"{name}.blend")
        convert(f"{name}.blend", f"{name}-back.glb")
        run(tool, f"{name}-back.glb", f"{name}-back.vmd", "--original", f"{name}.vmd")
        assert (folder / f"{name}-back.vmd").read_bytes() == source, name

    # 通常の 4 点描画用シーンへ広角の動きを移し、補助カメラの画角も検査する。
    run(*blender, "-P", ROOT / "tools/interop_msaa.py", "--", "usual.blend", "four.blend")
    convert("wide.glb", "swapped.blend", "--template", "four.blend", "--tracks", "camera")
    run(*blender, folder / "swapped.blend", "--python-expr", """
import bpy, math
scene = bpy.context.scene
out = scene.camera
camera = next(c.target for c in out.constraints if c.type == "COPY_TRANSFORMS")
for i, target in enumerate((45, 175, 179)):
    scene.frame_set(i * 10)
    custom = out.data.cycles_custom
    assert custom["sensor_mm"] == camera.data.sensor_height
    assert custom["focal_mm"] == camera.data.lens >= 1
    fov = math.degrees(2 * math.atan(custom["sensor_mm"] / 2 / custom["focal_mm"]))
    assert abs(fov - target) < 0.0001
scene.frame_set(22)
camera.data.lens = camera.data.sensor_height / 2 / math.tan(math.radians(65.7) / 2)
camera.data.keyframe_insert("lens", frame=22)
bpy.ops.wm.save_as_mainfile(filepath=bpy.path.abspath("//extended.blend"))
""")
    convert("extended.blend", "extended-back.glb")
    run(tool, "extended-back.glb", "extended.vmd", "--tracks", "camera")
    edited = (folder / "extended.vmd").read_bytes()
    assert struct.unpack_from("<III", edited, 50) == (0, 0, 5)
    assert edited[62:62 + KEY.size * 3] == synthetic([45, 175, 179])[62:-12]
    last = KEY.unpack_from(edited, 62 + KEY.size * 4)
    assert last[0] == 22 and last[-2:] == (66, 0), last
    print("広角、単一キー、4 点カメラの差し替えと終端の編集に合格")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tool", type=Path, help="mds-interop の実行ファイル")
    parser.add_argument("--blender", default="blender")
    options = parser.parse_args()
    command = [options.blender, "-b", "--factory-startup", "--disable-autoexec",
               "-t", "1", "--python-exit-code", "1"]
    with tempfile.TemporaryDirectory() as temp:
        verify(options.tool.resolve(), command, Path(temp))
