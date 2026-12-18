use super::*;

#[derive(Clone, Copy)]
pub struct Pose {
    pub pos: Vec3,
    pub rot: Quat,
}
#[derive(Default)]
pub struct Motion {
    pub source: Option<String>,
    pub bones: BTreeMap<String, Vec<(u32, Pose)>>,
    pub morphs: BTreeMap<String, Vec<(u32, f32)>>,
}
pub const LIMIT: usize = 4_000_000;
pub fn span<T>(a: &[(u32, T)], t: u32) -> (&T, &T, f32) {
    let i = a.partition_point(|x| x.0 < t);
    let (l, r) = (&a[i.saturating_sub(1)], &a[i.min(a.len() - 1)]);
    (
        &l.1,
        &r.1,
        if l.0 == r.0 {
            0.
        } else {
            (t - l.0) as f32 / (r.0 - l.0) as f32
        },
    )
}
pub fn pose(a: &[(u32, Pose)], f: u32) -> Pose {
    let (l, r, t) = span(a, f);
    Pose {
        pos: l.pos.lerp(r.pos, t),
        rot: l.rot.slerp(r.rot, t),
    }
}
pub fn weight(a: &[(u32, f32)], f: u32) -> f32 {
    let (l, r, t) = span(a, f);
    l + (r - l) * t
}

fn fixed(s: &str) -> Result<FixedSjis<15>> {
    let (bytes, _, bad) = encoding_rs::SHIFT_JIS.encode(s);
    ensure!(
        !bad && bytes.len() <= 15 && !s.is_empty() && !s.contains('\0'),
        "VMD名がCP932の15バイトに収まりません: {s}"
    );
    let mut raw = [0; 15];
    raw[..bytes.len()].copy_from_slice(&bytes);
    Ok(FixedSjis {
        raw,
        text: s.into(),
    })
}
fn tracks(v: &Vmd) -> Result<Motion> {
    let mut out = Motion::default();
    let mut grouped = BTreeMap::<String, Vec<&BoneKey>>::new();
    for k in &v.bones {
        grouped.entry(k.name.text.clone()).or_default().push(k);
    }
    let mut total = 0;
    for (name, mut keys) in grouped {
        keys.sort_by_key(|k| k.frame);
        let mut points = vec![];
        for (i, k) in keys.iter().enumerate() {
            let end = k.frame;
            let p = Pose {
                pos: k.position.into(),
                rot: norm(Quat::from_array(k.rotation))?,
            };
            ensure!(p.pos.is_finite(), "不正な位置");
            if i > 0 {
                let a = keys[i - 1];
                ensure!(end > a.frame, "同一フレームに重複キー {name}");
                let start = Vec3::from(a.position);
                let rot = norm(Quat::from_array(a.rotation))?;
                let curve = std::array::from_fn(|j| k.interpolation[(j % 4) * 16 + (j / 4) * 4]);
                let nonlinear =
                    (0..4).any(|j| curve[j] != curve[j + 4] || curve[j + 8] != curve[j + 12]);
                if nonlinear || rot.dot(p.rot).abs() < 0.995 {
                    total += (end - a.frame) as usize;
                    ensure!(total <= LIMIT, "補間サンプル過多");
                    for f in a.frame + 1..end {
                        let ease = |j| {
                            mds_scene::curve::bone_ease(
                                &curve,
                                j,
                                (f - a.frame) as f32 / (end - a.frame) as f32,
                            )
                        };
                        points.push((
                            f,
                            Pose {
                                pos: start + (p.pos - start) * Vec3::new(ease(0), ease(1), ease(2)),
                                rot: norm(rot.slerp(p.rot, ease(3)))?,
                            },
                        ));
                    }
                }
            }
            points.push((end, p));
        }
        out.bones.insert(name, points);
    }
    for k in &v.morphs {
        ensure!(k.value.is_finite(), "不正な表情");
        out.morphs
            .entry(k.name.text.clone())
            .or_default()
            .push((k.frame, k.value));
    }
    for a in out.morphs.values_mut() {
        a.sort_by_key(|x| x.0);
        ensure!(a.windows(2).all(|p| p[0].0 < p[1].0), "表情キー重複");
    }
    Ok(out)
}
pub fn from_vmd(m: &Pmx, v: &Vmd) -> Result<Motion> {
    let t = tracks(v)?;
    for n in t.bones.keys() {
        if !m.bones.iter().any(|b| b.name.text == *n) {
            eprintln!("未対応ボーン: {n}")
        }
    }
    for n in t.morphs.keys() {
        if !m.morphs.iter().any(|b| b.name.text == *n && b.kind == 1) {
            eprintln!("未対応モーフ: {n}")
        }
    }
    if v.cameras.as_ref().is_some_and(|a| !a.is_empty())
        || v.lights.as_ref().is_some_and(|a| !a.is_empty())
        || v.shadows.as_ref().is_some_and(|a| !a.is_empty())
        || v.ik.as_ref().is_some_and(|a| !a.is_empty())
    {
        eprintln!("カメラ・照明・影・IK切替トラックは交換対象外です")
    }
    Ok(t)
}
pub fn bake(m: &Pmx, path: &Path, end: u32) -> Result<Motion> {
    let scene = mds_formats::pmm::Pmm::read(&load(path)?)?;
    ensure!(
        scene.models.len() == 1
            && scene.models[0]
                .bone_names
                .iter()
                .map(|n| &n.text)
                .eq(m.bones.iter().map(|b| &b.name.text)),
        "単一モデルで同じ骨格のPMMが必要です"
    );
    ensure!(
        (end as u64 + 1) * (m.bones.len() + m.morphs.len()) as u64 <= LIMIT as u64,
        "ベイク範囲過大"
    );
    let bytes = m.write()?;
    let mut sim = mds_physics::PhysicsScene::new(&scene, |_| Ok(bytes.clone()))
        .map_err(anyhow::Error::msg)?;
    let mut motion = Motion::default();
    for f in 0..=end {
        if f != 0 {
            sim.step().map_err(anyhow::Error::msg)?;
        }
        let model = &sim.scene.models[0];
        let world: Vec<_> = model
            .bones
            .iter()
            .map(|b| Mat4::from_cols_array(&b.mat_init.0))
            .collect();
        for (i, b) in m.bones.iter().enumerate() {
            let parent = world
                .get(b.parent as usize)
                .copied()
                .unwrap_or(Mat4::IDENTITY);
            let (_, rot, pos) = (parent.inverse() * world[i]).to_scale_rotation_translation();
            motion.bones.entry(b.name.text.clone()).or_default().push((
                f,
                Pose {
                    rot: norm(rot)?,
                    pos: pos - Vec3::from(b.position) + parent_pos(m, b),
                },
            ));
        }
        for (morph, val) in m.morphs.iter().zip(&model.morphs) {
            if morph.kind == 1 {
                motion
                    .morphs
                    .entry(morph.name.text.clone())
                    .or_default()
                    .push((f, val.value));
            }
        }
    }
    Ok(motion)
}
fn same<T>(
    a: &[(u32, T)],
    b: &[(u32, T)],
    sample: fn(&[(u32, T)], u32) -> T,
    eq: impl Fn(T, T) -> bool,
) -> bool {
    a.iter()
        .chain(b)
        .all(|(f, _)| eq(sample(a, *f), sample(b, *f)))
}
pub fn to_vmd(t: Motion, original: Option<&str>) -> Result<Vec<u8>> {
    let mut v = if let Some(path) = original {
        let v = Vmd::read(&load(Path::new(path))?)?;
        if let Some(expected) = t.source.as_ref() {
            ensure!(
                *expected == fingerprint(&v.write()?),
                "指定した元VMDのハッシュが一致しません"
            );
        } else {
            eprintln!("元VMDのハッシュなし。トラック名で照合します");
        }
        v
    } else {
        Vmd {
            header: *b"Vocaloid Motion Data 0002\0\0\0\0\0",
            model_name: Sjis::from_raw(vec![0; 20]),
            bones: vec![],
            morphs: vec![],
            cameras: Some(vec![]),
            lights: Some(vec![]),
            shadows: Some(vec![]),
            ik: Some(vec![]),
            trailing: vec![],
        }
    };
    let old = tracks(&v)?;
    if original.is_some() && (!old.bones.is_empty() || !old.morphs.is_empty()) {
        ensure!(
            old.bones.keys().any(|n| t.bones.contains_key(n))
                || old.morphs.keys().any(|n| t.morphs.contains_key(n)),
            "元VMDと共通のトラックがありません"
        );
    }
    let mut bones = HashSet::new();
    let mut morphs = HashSet::new();
    for (n, a) in &t.bones {
        if old.bones.get(n).is_some_and(|b| {
            same(a, b, pose, |x, y| {
                x.pos.distance(y.pos) < 1e-4
                    && (x.rot - y.rot).length().min((x.rot + y.rot).length()) < 1e-4
            })
        }) {
            continue;
        }
        if !old.bones.contains_key(n)
            && a.iter()
                .all(|(_, p)| p.pos.length() < 1e-5 && p.rot.w.abs() > 1. - 1e-7)
        {
            continue;
        }
        bones.insert(n.as_str());
    }
    for (n, a) in &t.morphs {
        if old
            .morphs
            .get(n)
            .is_some_and(|b| same(a, b, weight, |x, y| (x - y).abs() < 1e-5))
        {
            continue;
        }
        if !old.morphs.contains_key(n) && a.iter().all(|x| x.1.abs() < 1e-6) {
            continue;
        }
        morphs.insert(n.as_str());
    }
    v.bones.retain(|k| !bones.contains(k.name.text.as_str()));
    v.morphs.retain(|k| !morphs.contains(k.name.text.as_str()));
    let interpolation = std::array::from_fn(|i| {
        if i % 16 + i / 16 < 8 {
            20
        } else if i % 16 + i / 16 < 16 {
            107
        } else {
            0
        }
    });
    for (n, a) in &t.bones {
        if bones.contains(n.as_str()) {
            let name = fixed(n)?;
            for (f, p) in a {
                v.bones.push(BoneKey {
                    name: name.clone(),
                    frame: *f,
                    rotation: p.rot.to_array(),
                    position: p.pos.to_array(),
                    interpolation,
                });
            }
        }
    }
    for (n, a) in &t.morphs {
        if morphs.contains(n.as_str()) {
            let name = fixed(n)?;
            // 全表情に共通の時間軸から、値が一定の区間の内側だけを取り除く。
            for (i, (f, value)) in a.iter().enumerate() {
                if i > 0 && i + 1 < a.len() && a[i - 1].1 == *value && *value == a[i + 1].1 {
                    continue;
                }
                v.morphs.push(MorphKey {
                    name: name.clone(),
                    frame: *f,
                    value: *value,
                });
            }
        }
    }
    ensure!(
        v.bones.len() <= 600000 && v.morphs.len() <= 20000,
        "VMDキー数上限超過 (ボーン {}/600000、表情 {}/20000)",
        v.bones.len(),
        v.morphs.len()
    );
    eprintln!(
        "更新ボーン {} / 表情 {}、変更トラックは線形補間",
        bones.len(),
        morphs.len()
    );
    v.write().map_err(Into::into)
}
