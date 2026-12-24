use super::*;

#[derive(Clone, Copy)]
pub struct Pose {
    pub pos: Vec3,
    pub rot: Quat,
}
#[derive(Default)]
pub struct Motion {
    pub source: Option<String>,
    pub target: Option<String>,
    pub camera: Vec<camera::Sample>,
    pub camera_controls: Option<String>,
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

pub(super) fn rest_track(track: &[(u32, Pose)]) -> bool {
    // 微小回転は f32 の w が 1 に丸められる。未編集判定と同じく全成分で比較する。
    track
        .iter()
        .all(|(_, p)| p.pos.length() < 1e-5 && same_rotation(p.rot, Quat::IDENTITY))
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
    let all = grouped.len();
    for (i, (name, mut keys)) in grouped.into_iter().enumerate() {
        step(i, all)?;
        keys.sort_by_key(|k| k.frame);
        // 同じ姿勢と補間を複数回保存した VMD がある。評価時だけ 1 点として扱い、
        // 値や物理フラグが異なる重複は従来どおりエラーにする。
        keys.dedup_by(|a, b| {
            a.frame == b.frame
                && a.position.map(f32::to_bits) == b.position.map(f32::to_bits)
                && a.rotation.map(f32::to_bits) == b.rotation.map(f32::to_bits)
                && a.interpolation == b.interpolation
        });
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
                    ensure!(total <= LIMIT, excess("補間サンプル過多"));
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
        a.dedup_by(|x, y| x.0 == y.0 && x.1.to_bits() == y.1.to_bits());
        ensure!(a.windows(2).all(|p| p[0].0 < p[1].0), "表情キー重複");
    }
    Ok(out)
}
pub fn from_vmd(m: &Pmx, v: &Vmd) -> Result<Motion> {
    let t = tracks(v)?;
    for n in t.bones.keys() {
        if !m.bones.iter().any(|b| b.name.text == *n) {
            tell(Note::UnknownBone(n.clone()))
        }
    }
    for n in t.morphs.keys() {
        if !m.morphs.iter().any(|b| b.name.text == *n && b.kind == 1) {
            tell(Note::UnknownMorph(n.clone()))
        }
    }
    if v.lights.as_ref().is_some_and(|a| !a.is_empty())
        || v.shadows.as_ref().is_some_and(|a| !a.is_empty())
        || v.ik.as_ref().is_some_and(|a| !a.is_empty())
    {
        tell(Note::LightShadowIkLost)
    }
    Ok(t)
}
pub fn bake(m: &Pmx, bake: &Bake, with_camera: bool) -> Result<Motion> {
    let end = bake.end;
    let scene = match &bake.scene {
        Scene::File(path) => mds_formats::pmm::Pmm::read(&load(path)?)?,
        Scene::Bytes(data) => mds_formats::pmm::Pmm::read(data)?,
    };
    let mut motion = if let Some(path) = &bake.recording {
        check_bake(m, &scene, end, 0)?;
        recording::read(m, path, end)?
    } else {
        bake_scene(m, &scene, end, bake.settle)?
    };
    if with_camera {
        match camera::bake_pmm(&scene, end) {
            Ok((samples, keys)) => {
                motion.camera = samples;
                motion.camera_controls = keys;
            }
            Err(e) => tell(Note::CameraLeftOut(e.to_string())),
        }
    }
    Ok(motion)
}

fn check_bake(m: &Pmx, scene: &mds_formats::pmm::Pmm, end: u32, settle: u32) -> Result<()> {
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
        (end as u64 + 1 + settle as u64) * (m.bones.len() + m.morphs.len()) as u64 <= LIMIT as u64,
        excess("ベイク範囲過大")
    );
    Ok(())
}

pub(super) fn bake_scene(
    m: &Pmx,
    scene: &mds_formats::pmm::Pmm,
    end: u32,
    settle: u32,
) -> Result<Motion> {
    check_bake(m, scene, end, settle)?;
    let bytes = m.write()?;
    let mut sim = mds_physics::PhysicsScene::first_paint(scene, |_| Ok(bytes.clone()))
        .map_err(anyhow::Error::msg)?;
    // 再生カーソルを動かさず、髪や衣装の初期状態だけを馴染ませる。
    let all = settle as usize + end as usize + 1;
    for i in 0..settle {
        step(i as usize, all)?;
        sim.tick(1. / 60.).map_err(anyhow::Error::msg)?;
    }
    sim.arm_frame_step();
    let mut motion = Motion::default();
    for f in 0..=end {
        step(settle as usize + f as usize, all)?;
        if f != 0 {
            sim.step().map_err(anyhow::Error::msg)?;
        }
        let model = &sim.scene.models[0];
        // mat_init はバインド姿勢を除いたスキニング行列。
        // ボーン原点を戻してから親の逆行列を掛け、glTF の局所姿勢を求める。
        let world: Vec<_> = model
            .bones
            .iter()
            .zip(&m.bones)
            .map(|(b, rest)| {
                Mat4::from_cols_array(&b.mat_init.0) * Mat4::from_translation(rest.position.into())
            })
            .collect();
        motion.push_world(m, f, &world, model.morphs.iter().map(|v| v.value))?;
    }
    Ok(motion)
}

impl Motion {
    /// 新規 VMD 用に範囲を切り出す。疎なトラックでは境界の姿勢を補間する。
    pub(super) fn trim(&mut self, start: u32, end: u32) -> Result<()> {
        let last = self
            .bones
            .values()
            .filter_map(|a| a.last().map(|k| k.0))
            .chain(self.morphs.values().filter_map(|a| a.last().map(|k| k.0)))
            .chain(self.camera.len().checked_sub(1).map(|n| n as u32))
            .max()
            .context("空のアニメーションです")?;
        ensure!(
            start <= end && end <= last,
            "切り出す範囲が不正です（最終フレーム {last}）"
        );
        fn range<T: Copy>(
            a: &mut Vec<(u32, T)>,
            start: u32,
            end: u32,
            sample: fn(&[(u32, T)], u32) -> T,
        ) {
            if a.is_empty() {
                return;
            }
            let first = sample(a, start);
            let last = sample(a, end);
            a.retain(|k| start < k.0 && k.0 < end);
            for k in a.iter_mut() {
                k.0 -= start;
            }
            a.insert(0, (0, first));
            if end > start {
                a.push((end - start, last));
            }
        }
        for a in self.bones.values_mut() {
            range(a, start, end, pose);
        }
        for a in self.morphs.values_mut() {
            range(a, start, end, weight);
        }
        camera::trim(self, start, end)
    }

    /// ワールド行列を親基準の局所姿勢に変換する。記録値では既に原点が復元されている。
    pub(super) fn push_world(
        &mut self,
        m: &Pmx,
        f: u32,
        world: &[Mat4],
        weights: impl ExactSizeIterator<Item = f32>,
    ) -> Result<()> {
        ensure!(
            world.len() == m.bones.len() && weights.len() == m.morphs.len(),
            "ボーンまたは表情数の不一致（フレーム {f}）"
        );
        for (i, b) in m.bones.iter().enumerate() {
            let parent = world
                .get(b.parent as usize)
                .copied()
                .unwrap_or(Mat4::IDENTITY);
            let (_, rot, pos) = (parent.inverse() * world[i]).to_scale_rotation_translation();
            let pos = pos - Vec3::from(b.position) + parent_pos(m, b);
            ensure!(pos.is_finite(), "不正なボーン位置（フレーム {f}）");
            self.bones.entry(b.name.text.clone()).or_default().push((
                f,
                Pose {
                    rot: norm(rot)?,
                    pos,
                },
            ));
        }
        for (morph, val) in m.morphs.iter().zip(weights) {
            ensure!(val.is_finite(), "不正な表情値（フレーム {f}）");
            if morph.kind == 1 {
                self.morphs
                    .entry(morph.name.text.clone())
                    .or_default()
                    .push((f, val));
            }
        }
        Ok(())
    }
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

fn same_rotation(x: Quat, y: Quat) -> bool {
    (x - y).length().min((x + y).length()) < 1e-4
}

fn same_pose(x: Pose, y: Pose) -> bool {
    x.pos.distance(y.pos) < 1e-4 && same_rotation(x.rot, y.rot)
}

fn same_weight(x: f32, y: f32) -> bool {
    (x - y).abs() < 1e-5
}

/// 元ファイルの順序と補間バイトを保つため、変更対象だけを時刻で索引する。
fn key_indices<'a, 'b>(
    changed: &HashSet<&'a str>,
    keys: impl Iterator<Item = (&'b str, u32)>,
    duplicates: &mut Vec<(usize, usize)>,
) -> HashMap<&'a str, BTreeMap<u32, usize>> {
    let mut indices = HashMap::new();
    for (index, (name, frame)) in keys.enumerate() {
        if let Some(&name) = changed.get(name) {
            let first = indices
                .entry(name)
                .or_insert_with(BTreeMap::new)
                .entry(frame)
                .or_insert(index);
            if *first != index {
                duplicates.push((*first, index));
            }
        }
    }
    indices
}

/// 元の疎なキーの間で、編集した区間の整数フレームだけを差し替える。
/// 非線形区間にキーを挿入すると補間の始点まで動くため、その区間は展開する。
/// 線形区間では差分とその両隣を加えるだけで、ほかの点は元の補間を使える。
fn edits<T: Copy>(
    incoming: &[(u32, T)],
    previous: &[(u32, T)],
    keys: &BTreeMap<u32, usize>,
    sample: fn(&[(u32, T)], u32) -> T,
    eq: fn(T, T) -> bool,
) -> Vec<(u32, T)> {
    let mut frames: Vec<_> = incoming.iter().chain(previous).map(|(f, _)| *f).collect();
    frames.sort_unstable();
    frames.dedup();
    let changed: Vec<_> = frames
        .iter()
        .map(|&f| !eq(sample(incoming, f), sample(previous, f)))
        .collect();
    let mut include = vec![false; frames.len()];
    for (i, &modified) in changed.iter().enumerate() {
        if modified {
            include[i.saturating_sub(1)..(i + 2).min(frames.len())].fill(true);
        }
    }
    let mut left = 0;
    for &end in keys.keys() {
        let right = frames.partition_point(|&f| f < end);
        let start = frames[left];
        if changed[left..=right].contains(&true)
            && previous.partition_point(|p| p.0 < end) > previous.partition_point(|p| p.0 <= start)
        {
            include[left..=right].fill(true);
        }
        left = right;
    }
    frames
        .into_iter()
        .enumerate()
        .filter_map(|(i, f)| {
            if changed[i] {
                Some((f, sample(incoming, f)))
            } else if include[i] && !keys.contains_key(&f) {
                Some((f, sample(previous, f)))
            } else {
                None
            }
        })
        .collect()
}

/// Blender の毎フレームの表情値を線形区間にまとめる。始点からこれまでの
/// 全サンプルを誤差 0.000001 以内で通る傾きの範囲を更新する。
fn linear_weights(points: &[(u32, f32)]) -> Vec<(u32, f32)> {
    if points.len() <= 2 {
        return points.to_vec();
    }
    let mut result = vec![points[0]];
    let mut start = points[0];
    let bounds = (f64::NEG_INFINITY, f64::INFINITY);
    let (mut low, mut high) = bounds;
    for (i, &(f, v)) in points.iter().enumerate().skip(1) {
        let slope = (v as f64 - start.1 as f64) / (f - start.0) as f64;
        if slope < low || slope > high {
            start = points[i - 1];
            result.push(start);
            (low, high) = bounds;
        }
        let delta = v as f64 - start.1 as f64;
        let duration = (f - start.0) as f64;
        low = low.max((delta - 1e-6) / duration);
        high = high.min((delta + 1e-6) / duration);
    }
    result.push(points[points.len() - 1]);
    result
}

/// 新規 VMD 2 の対象モデル名。文字の途中で切ったり、別の名前に化けたりするのを避ける。
fn target_name(name: Option<&str>) -> Sjis {
    if let Some(name) = name {
        let (bytes, _, bad) = encoding_rs::SHIFT_JIS.encode(name);
        if !bad && bytes.len() <= 20 && !name.contains('\0') && name != "カメラ・照明" {
            let mut raw = vec![0; 20];
            raw[..bytes.len()].copy_from_slice(&bytes);
            let field = Sjis::from_raw(raw);
            if field.text == name {
                return field;
            }
        }
        tell(Note::TargetNameLost);
    }
    Sjis::from_raw(vec![0; 20])
}

pub fn to_vmd(
    mut t: Motion,
    original: Option<&Path>,
    reduction: Option<reduce::Tolerance>,
) -> Result<Vec<u8>> {
    if let Some(tolerance) = reduction {
        ensure!(
            original.is_none(),
            "原本を指定した場合はボーンを間引けません"
        );
        tolerance.apply(&mut t)?;
    }
    encode(t, original, reduction.is_none(), Default::default())
}

// 許容差を判定した後に静止に近いキーを取り除くと、ごく小さい編集が失われる。
pub(super) fn encode_reduced(t: Motion, curves: reduce::bezier::Curves) -> Result<Vec<u8>> {
    encode(t, None, false, curves)
}

fn encode(
    t: Motion,
    original: Option<&Path>,
    skip_rest: bool,
    curves: reduce::bezier::Curves,
) -> Result<Vec<u8>> {
    let mut v = if let Some(path) = original {
        let v = Vmd::read(&load(path)?)?;
        if let Some(expected) = t.source.as_ref() {
            ensure!(
                *expected == fingerprint(&v.write()?)?,
                "指定した元VMDのハッシュが一致しません"
            );
        } else {
            tell(Note::NoSourceHash);
        }
        v
    } else {
        Vmd {
            header: *b"Vocaloid Motion Data 0002\0\0\0\0\0",
            model_name: target_name(t.target.as_deref()),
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
    let all = 2 * (t.bones.len() + t.morphs.len());
    let mut done = 0;
    let mut next = || {
        done += 1;
        step(done, all)
    };
    for (n, a) in &t.bones {
        next()?;
        if old
            .bones
            .get(n)
            .is_some_and(|b| same(a, b, pose, same_pose))
        {
            continue;
        }
        if skip_rest && !old.bones.contains_key(n) && rest_track(a) {
            continue;
        }
        bones.insert(n.as_str());
    }
    for (n, a) in &t.morphs {
        next()?;
        if old
            .morphs
            .get(n)
            .is_some_and(|b| same(a, b, weight, same_weight))
        {
            continue;
        }
        if !old.morphs.contains_key(n) && a.iter().all(|x| x.1.abs() < 1e-6) {
            continue;
        }
        morphs.insert(n.as_str());
    }
    let mut duplicate_bones = Vec::new();
    let mut duplicate_morphs = Vec::new();
    let bone_keys = key_indices(
        &bones,
        v.bones.iter().map(|k| (k.name.text.as_str(), k.frame)),
        &mut duplicate_bones,
    );
    let morph_keys = key_indices(
        &morphs,
        v.morphs.iter().map(|k| (k.name.text.as_str(), k.frame)),
        &mut duplicate_morphs,
    );
    for (n, a) in &t.bones {
        next()?;
        if bones.contains(n.as_str()) {
            let name = fixed(n)?;
            let keys = bone_keys.get(n.as_str());
            let patch = keys.map(|k| edits(a, &old.bones[n], k, pose, same_pose));
            for (f, p) in patch.as_ref().unwrap_or(a) {
                if let Some(&idx) = keys.and_then(|k| k.get(f)) {
                    let key = &mut v.bones[idx];
                    if p.pos.distance(key.position.into()) >= 1e-4 {
                        key.position = p.pos.to_array();
                    }
                    if !same_rotation(p.rot, norm(Quat::from_array(key.rotation))?) {
                        key.rotation = p.rot.to_array();
                    }
                    continue;
                }
                let controls = curves.get(n).and_then(|c| c.get(f));
                let interpolation = reduce::bezier::pack(controls);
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
        next()?;
        if morphs.contains(n.as_str()) {
            let name = fixed(n)?;
            let keys = morph_keys.get(n.as_str());
            let points = linear_weights(a);
            let patch = keys.map(|k| edits(&points, &old.morphs[n], k, weight, same_weight));
            for (f, value) in patch.as_ref().unwrap_or(&points) {
                if let Some(&idx) = keys.and_then(|k| k.get(f)) {
                    v.morphs[idx].value = *value;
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
    // 同一時刻の複製にも編集結果を反映し、元の順序、名前の余白、補間は残す。
    for (first, copy) in duplicate_bones {
        v.bones[copy].position = v.bones[first].position;
        v.bones[copy].rotation = v.bones[first].rotation;
    }
    for (first, copy) in duplicate_morphs {
        v.morphs[copy].value = v.morphs[first].value;
    }
    ensure!(
        v.bones.len() <= 600000 && v.morphs.len() <= 20000,
        excess(format!(
            "VMDキー数上限超過 (ボーン {}/600000、表情 {}/20000)",
            v.bones.len(),
            v.morphs.len()
        ))
    );
    tell(Note::Updated {
        bones: bones.len(),
        morphs: morphs.len(),
        bezier: !curves.is_empty(),
    });
    camera::write(
        &mut v,
        &t.camera,
        t.camera_controls.as_deref(),
        original.is_none(),
    )?;
    v.write().map_err(Into::into)
}
