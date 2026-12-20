"""Blender 4.5 の標準ノードで PMX の SDEF と BDEF4 を補正する。"""
import bpy
import numpy as np


def _points(mesh, name):
    attr = mesh.attributes.get(name)
    if attr is None or attr.domain != "POINT" or attr.data_type != "FLOAT_VECTOR":
        raise ValueError(f"PMX の頂点属性が不正です {name}")
    array = np.empty((len(mesh.vertices), 3), dtype=np.float32)
    attr.data.foreach_get("vector", array.ravel())
    if not np.isfinite(array).all():
        raise ValueError(f"PMX の頂点属性に非有限値があります {name}")
    return array


def _markers(scene, rig, bones):
    # 変形された原点、X 軸上、Y 軸上の点からバインド姿勢に対する回転を得る。
    mesh = bpy.data.meshes.new("MMD • Joint axes")
    mesh.from_pydata([(0, 0, 0), (1, 0, 0), (0, 1, 0)] * len(bones), [], [])
    mesh.update()
    ref = bpy.data.objects.new("MMD • SDEF", mesh)
    scene.collection.objects.link(ref)
    ref.parent = rig
    for i, bone in enumerate(bones):
        ref.vertex_groups.new(name=bone.name).add([3*i, 3*i+1, 3*i+2], 1., 'ADD')
    ref.modifiers.new("MMD • Joint axes", 'ARMATURE').object = rig
    ref.hide_render = True
    ref.hide_select = True
    bpy.context.view_layer.update()
    ref.hide_set(True)
    return ref


def _graph(obj, name):
    tree = bpy.data.node_groups.new(name, "GeometryNodeTree")
    tree.is_modifier = True
    for direction in ("INPUT", "OUTPUT"):
        tree.interface.new_socket(name="Geometry", in_out=direction,
                                  socket_type="NodeSocketGeometry")
    obj.modifiers.new(name, 'NODES').node_group = tree
    rows = {}

    def node(kind, inputs=None, **params):
        n = tree.nodes.new(kind)
        for key, value in params.items():
            setattr(n, key, value)
        col = 0
        for key, value in (inputs or {}).items():
            if isinstance(value, bpy.types.NodeSocket):
                tree.links.new(value, n.inputs[key])
                col = max(col, round(value.node.location.x / 245) + 1)
            else:
                n.inputs[key].default_value = value
        n.location = (col * 245, -325 * rows.get(col, 0))
        n.width = 190
        rows[col] = rows.get(col, 0) + 1
        return n.outputs

    return node


def _modifiers(obj, armature, ref):
    # シェイプキー適用後、通常スキニングの前に頂点座標を保存する。
    index = obj.modifiers.find(armature.name)
    node = _graph(obj, "MMD • 変形前の座標")
    geo = node('NodeGroupInput')[0]
    position = node('GeometryNodeInputPosition')[0]
    stored = node('GeometryNodeStoreNamedAttribute',
                  {'Geometry': geo, 'Name': 'mdsRest', 'Value': position},
                  data_type='FLOAT_VECTOR', domain='POINT')[0]
    node('NodeGroupOutput', {0: stored})
    obj.modifiers.move(len(obj.modifiers)-1, index)

    node = _graph(obj, "MMD • SDEF")
    obj.modifiers.move(len(obj.modifiers)-1, index+2)
    geo = node('NodeGroupInput')[0]
    points = node('GeometryNodeObjectInfo', {'Object': ref, 'As Instance': False},
                  transform_space='ORIGINAL')['Geometry']
    position = node('GeometryNodeInputPosition')[0]

    def attr(name, kind='FLOAT_VECTOR'):
        return node('GeometryNodeInputNamedAttribute', {'Name': name}, data_type=kind)[0]

    def scalar(op, a, b):
        return node('ShaderNodeMath', {0: a, 1: b}, operation=op)[0]

    def vector(op, a, b):
        return node('ShaderNodeVectorMath', {0: a, 3 if op == 'SCALE' else 1: b},
                    operation=op)[0]

    def rotate(v, q):
        return node('FunctionNodeRotateVector', {0: v, 1: q})[0]

    def sample(i):
        return node('GeometryNodeSampleIndex',
                    {'Geometry': points, 'Value': position, 'Index': i},
                    data_type='FLOAT_VECTOR', domain='POINT')[0]

    def joint(i):
        base = attr(f'mdsAxis{i}', 'INT')
        origin = sample(base)
        x = vector('SUBTRACT', sample(scalar('ADD', base, 1.)), origin)
        y = vector('SUBTRACT', sample(scalar('ADD', base, 2.)), origin)
        rot = node('FunctionNodeAxesToRotation', {0: x, 1: y},
                   primary_axis='X', secondary_axis='Y')[0]
        pivot = vector('ADD', rotate(attr(f'mdsC{i}'), rot), origin)
        return pivot, node('FunctionNodeRotationToQuaternion', {0: rot})

    p, q = joint(0)
    r, s = joint(1)
    a = attr('mdsWeight', 'FLOAT')
    b = scalar('SUBTRACT', 1., a)
    pivot = vector('ADD', vector('SCALE', p, a), vector('SCALE', r, b))
    # 四元数を同じ半球に揃え、MMD と同じ正規化線形補間を行う。
    dot = [scalar('MULTIPLY', x, y) for x, y in zip(q, s)]
    product = scalar('ADD', scalar('ADD', *dot[:2]), scalar('ADD', *dot[2:]))
    sign = scalar('SUBTRACT', 1., scalar('MULTIPLY', 2., scalar('LESS_THAN', product, 0.)))
    signed = scalar('MULTIPLY', sign, b)
    components = {i: scalar('ADD', scalar('MULTIPLY', x, a), scalar('MULTIPLY', y, signed))
                  for i, (x, y) in enumerate(zip(q, s))}
    rotation = node('FunctionNodeQuaternionToRotation', components)[0]
    delta = vector('SUBTRACT', attr('mdsRest'), attr('mdsC'))
    result = vector('ADD', pivot, rotate(delta, rotation))
    out = node('GeometryNodeSetPosition',
               {'Geometry': geo, 'Selection': attr('mdsSdef', 'BOOLEAN'), 'Position': result})[0]
    node('NodeGroupOutput', {0: out})


def restore_sdef(scene):
    """頂点の分割・並べ替えに追従するカスタム属性を読む。"""
    for obj in list(scene.objects):
        if obj.type != 'MESH' or '_MDS_SDEF' not in obj.data.attributes:
            continue
        mesh = obj.data
        arms = [m for m in obj.modifiers if m.type == 'ARMATURE' and m.object]
        if len(arms) != 1 or not np.allclose(np.array(obj.matrix_local), np.eye(4), atol=1e-6):
            raise ValueError("SDEF には標準のアーマチュアと未変換のメッシュが必要です")
        rig = arms[0].object
        mapping = {b.get('mdsBone'): b for b in rig.data.bones}
        if set(mapping) != set(range(len(rig.data.bones))):
            raise ValueError("ボーンと SDEF の対応情報がありません")
        tags = _points(mesh, '_MDS_SDEF')
        active = tags[:, 0] != 0
        ids = tags[active, :2]
        if (np.any(ids != np.floor(ids)) or np.any(ids < 1) or np.any(ids > len(mapping))
                or np.any(tags[~active] != 0) or np.any((tags[:, 2] < 0) | (tags[:, 2] > 1))):
            raise ValueError("SDEF のボーン番号またはウェイトが不正です")
        if not active.any():
            continue
        # カスタム属性には glTF の右手 Y 上座標がそのまま入っている。
        c, r0, r1 = (_points(mesh, '_MDS_SDEF_' + key)[:, [0, 2, 1]] * np.array(
            [1, -1, 1], dtype=np.float32) for key in ('C', 'R0', 'R1'))
        w = tags[:, 2:3]
        mid = w*r0 + (1-w)*r1

        def store(name, kind, data):
            if name in mesh.attributes:
                raise ValueError(f"メッシュの既存属性と競合します {name}")
            attr = mesh.attributes.new(name, kind, 'POINT')
            attr.data.foreach_set('vector' if kind == 'FLOAT_VECTOR' else 'value',
                                  np.ascontiguousarray(data).ravel())

        store('mdsSdef', 'BOOLEAN', active)
        store('mdsC', 'FLOAT_VECTOR', c)
        store('mdsC0', 'FLOAT_VECTOR', c + 0.5*(r0-mid))
        store('mdsC1', 'FLOAT_VECTOR', c + 0.5*(r1-mid))
        store('mdsWeight', 'FLOAT', w)
        for i in (0, 1):
            store(f'mdsAxis{i}', 'INT', 3*np.maximum(tags[:, i].astype(np.int32)-1, 0))
        ref = _markers(scene, rig, [mapping[i] for i in range(len(mapping))])
        _modifiers(obj, arms[0], ref)
        print(f"{obj.name} の SDEF {active.sum()} 頂点を復元")


def restore_bdef_sums(scene):
    """BDEF4 の総和が 1 からずれていた頂点だけ、変形後の座標に倍率を戻す。"""
    for obj in list(scene.objects):
        if obj.type != 'MESH' or '_MDS_BDEF_SUM' not in obj.data.attributes:
            continue
        sums = _points(obj.data, '_MDS_BDEF_SUM')
        if np.any(sums[:, 0] <= 0) or np.any(sums[:, 1:] != 0):
            raise ValueError("BDEF4 のウェイト総和が不正です")
        active = sums[:, 0] != 1.
        if not active.any():
            continue
        arms = [m for m in obj.modifiers if m.type == 'ARMATURE' and m.object]
        if len(arms) != 1 or not np.allclose(np.array(obj.matrix_local), np.eye(4), atol=1e-6):
            raise ValueError("BDEF4 の補正には標準のアーマチュアと未変換のメッシュが必要です")
        node = _graph(obj, "MMD • BDEF4")
        geo = node('NodeGroupInput')[0]
        position = node('GeometryNodeInputPosition')[0]
        attribute = node('GeometryNodeInputNamedAttribute', {'Name': '_MDS_BDEF_SUM'},
                         data_type='FLOAT_VECTOR')[0]
        total = node('ShaderNodeSeparateXYZ', {0: attribute})[0]
        corrected = node('ShaderNodeVectorMath', {0: position, 'Scale': total},
                         operation='SCALE')[0]
        out = node('GeometryNodeSetPosition',
                   {'Geometry': geo, 'Position': corrected})[0]
        node('NodeGroupOutput', {0: out})
        print(f"{obj.name} の BDEF4 {active.sum()} 頂点のウェイト総和を復元")
