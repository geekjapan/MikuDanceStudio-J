"""D3DX9 のメッシュ読み込みと行列変換を、同じ入力を使った旧版と比較する。"""

from pathlib import Path, PureWindowsPath
import shutil

from common import (CASES, HERE, ORACLE, ROOT, VERSION, command, executable, require,
                    sample, sha, write_json)
from measure import bits, check_mxcsr, direct_reference, f32, refine, SEEDS

DLL = "d3dx9_43.dll"
DLL_SHA256 = "84b900dbd7fa978d6e0caee26fc54f2f61d92c9c75d10b35f00e3e82cd1d67b4"
RVAS = [645152, 249004, 247904]


def acquire(out, work, env, opt, wrapper, dll):
    require(sha(dll) == DLL_SHA256, "DirectX June 2010 の x64 d3dx9_43.dll が必要です")
    fx = work / "fx"
    shutil.copytree(ROOT / "tools/oracle/fx", fx, ignore=shutil.ignore_patterns("target"))
    shutil.copyfile(HERE / "native.rs", fx / "src/bin/renderer_profile.rs")
    command(out, "build-native", ["cargo", VERSION, "build", "--locked", "--manifest-path",
            fx / "Cargo.toml", "--release", "--bin", "renderer_profile", "--message-format=json",
            "--config", f"profile.release.package.fx-oracles.opt-level={opt}"], env)
    binary = executable(out, "build-native", "renderer_profile", False)
    program = work / "native.exe"
    shutil.copyfile(binary, program)
    shutil.copyfile(dll, work / DLL)
    args = [*wrapper, program, "input"]
    command(out, "native", args, env, cwd=out.parent)
    loaded = rows(out)[0]
    path = PureWindowsPath(loaded["path"])
    if wrapper:
        # Wine の Z: ドライブを通じて読み込んだ一時コピーを照合する。
        require(path.drive.lower() == "z:", "Wine の DLL の読み込み先が不明")
        path = Path("/", *path.parts[1:])
    else:
        path = Path(path)
    require(path.samefile(work / DLL) and sha(path) == DLL_SHA256, "読み込まれた DLL が違う")
    shutil.copyfile(program, out / "native.exe")
    write_json(out / "dll.json", {"path": loaded["path"], "sha256": DLL_SHA256})


def rows(directory):
    lines = (directory / "native.stdout").read_text(encoding="utf-8").splitlines()
    require(lines and all(s.startswith("DX ") for s in lines), "D3DX の標準出力が不完全")
    return [sample.load_json(s[3:]) for s in lines]


def verify(directory, observed):
    stream = iter(rows(directory))

    def take(stage, **fields):
        row = next(stream, None)
        require(row is not None and row.pop("stage") == stage, f"D3DX の計測点が違う {stage}")
        for key, value in fields.items():
            require(row.pop(key) == value, f"D3DX の {stage} の {key} が違う")
        return row

    dll = take("dll", rvas=RVAS)
    require(dll["site"] > dll["base"] > 0, "D3DX 呼び出しの計測位置が不明")
    identity = sample.load_json((directory / "dll.json").read_bytes())
    require(identity == {"path": dll["path"], "sha256": DLL_SHA256} and
            PureWindowsPath(dll["path"]).name.lower() == DLL, "D3DX の DLL が違う")
    device = take("device")["kind"]
    require(device in ("hal", "nullref"), "D3D9 のデバイスが不明")
    reference = sample.load_json((ORACLE / "native.json").read_bytes())
    require(list(reference) == list(CASES), "旧版のメッシュが不足")
    meshes = {}
    for name in CASES:
        for stage in ("raw", "record"):
            snapshot = take("observed-" + stage, id=name) if observed else None
            mesh = take(stage, id=name)
            require(not observed or mesh == snapshot, f"計測でメッシュが変化した {name}")
            if stage == "raw":
                meshes[name] = mesh
            else:
                require(mesh == meshes[name], f"FVF 変換で位置・面・属性・材質数が変化した {name}")

    direct = []
    vectors = direct_reference()

    def read(i, stage):
        row = take(stage, i=i)
        check_mxcsr(row["samples"])
        return [row["coord"], row["vector"]]

    for i, (_, vector) in enumerate(vectors):
        result = read(i, "direct")
        require(result[1] == vector, f"同次座標の値が違う {i}")
        direct.append(result)
    for index, which in enumerate((4, 14)):
        require(read(index, "operation") == direct[which], "実行時に渡した入力の結果が違う")
    require(take("end") == {} and next(stream, None) is None, "D3DX の記録が不完全")

    # W=1 と W=3 の各単位座標から実際の逆数を特定し、全座標を別に再計算する。
    ratios = {}
    for w, which in ((1., 4), (3., 14)):
        ratio = direct[which][0][0]
        require(ratio in (vectors[which][0][0], refine(w, SEEDS[w])), "旧版の参照と異なる逆数")
        ratios[w] = f32(ratio)
    for i, (coord, vector) in enumerate(direct):
        expected = [bits(f32(v) * ratios[f32(vector[3])]) for v in vector[:3]]
        require(coord == expected, f"D3DX の座標変換が違う {i}")
    changed = {}
    for name, old in reference.items():
        expected = [[bits(f32(x) * ratios[1.]) for x in pos] for pos in old["positions"]]
        require(meshes[name] == {**old, "positions": expected}, f"D3DX の読み込み結果が違う {name}")
        changed[name] = sum(a != b for a, b in zip(expected, old["positions"]))
    return {"device": device, "rvas": RVAS, "reciprocals": list(map(bits, ratios.values())),
            "mesh_vertices_changed": changed, "direct": direct,
            "coordinate_changes": [i for i in range(len(direct)) if direct[i] != vectors[i]]}
