//! 候補のキー列で FK を再計算し、位置差が大きい時刻のキーを特定する。
use super::*;

struct Track<'a> {
    first: usize,
    curves: Option<&'a BTreeMap<u32, [u8; 16]>>,
    source: &'a [(u32, Pose)],
    reduced: Vec<(u32, Pose)>,
}

impl Track<'_> {
    // 疎なトラックで入力キーがない時刻では、補間の両端が必要になる。
    fn pin(&self, frame: u32, pins: &mut [bool]) {
        match self.source.binary_search_by_key(&frame, |k| k.0) {
            Ok(i) => pins[self.first + i] = true,
            Err(i) if i > 0 && i < self.source.len() => {
                pins[self.first + i - 1] = true;
                pins[self.first + i] = true;
            }
            _ => {} // トラック外は保持済みの始点または終点
        }
    }
}

fn local(
    keys: &[(u32, Pose)],
    f: u32,
    rest: Vec3,
    curves: Option<&BTreeMap<u32, [u8; 16]>>,
) -> Mat4 {
    let value = match keys.binary_search_by_key(&f, |k| k.0) {
        Ok(i) => keys[i].1,
        Err(i) if i > 0 && i < keys.len() => match curves.and_then(|c| c.get(&keys[i].0)) {
            Some(ctrl) => bezier::sample(keys[i - 1], keys[i], f, ctrl),
            None => pose(&keys[i - 1..=i], f),
        },
        Err(0) => keys[0].1,
        Err(_) => keys[keys.len() - 1].1,
    };
    Mat4::from_rotation_translation(value.rot, rest + value.pos)
}

/// 比較対象は間引き前後のボーン原点。頂点や IK 再適用後の位置ではない。
/// 親をすべて固定すると多数の無関係なキーを消費する。親子を一つずつ
/// 元の局所姿勢に戻してみて、ずれを最も小さくするボーンを選ぶ。
pub(super) fn violations(
    model: &Pmx,
    motion: &Motion,
    keep: &[bool],
    limit_sq: f32,
    curves: &bezier::Curves,
) -> Result<Vec<bool>> {
    let order = leaves_first(model)?;
    let mut first = 0;
    let mut tracks = HashMap::new();
    let mut start = u32::MAX;
    let mut end = 0;
    for (name, keys) in &motion.bones {
        start = start.min(keys[0].0);
        end = end.max(keys[keys.len() - 1].0);
        let reduced = keys
            .iter()
            .zip(&keep[first..])
            .filter_map(|(&k, &use_key)| use_key.then_some(k))
            .collect();
        tracks.insert(
            name,
            Track {
                first,
                curves: curves.get(name),
                source: keys,
                reduced,
            },
        );
        first += keys.len();
    }
    let n = order.len();
    ensure!(
        (u64::from(end - start) + 1) * n as u64 <= 4 * LIMIT as u64,
        excess("関節位置の検証範囲が過大です。--frames で区間を分けてください")
    );
    let inputs: Vec<_> = model
        .bones
        .iter()
        .map(|b| {
            (
                tracks.get(&b.name.text),
                Vec3::from(b.position) - parent_pos(model, b),
            )
        })
        .collect();
    let mut pins = vec![false; keep.len()];
    let mut source = vec![Mat4::IDENTITY; n];
    let mut reduced = source.clone();
    let mut locals = vec![(Mat4::IDENTITY, Mat4::IDENTITY); n];
    let mut checks = 0;
    for f in start..=end {
        check()?;
        for &i in order.iter().rev() {
            let p = model.bones[i].parent as usize;
            let (track, rest) = inputs[i];
            let (a, b) = if let Some(t) = track {
                (
                    local(t.source, f, rest, None),
                    local(&t.reduced, f, rest, t.curves),
                )
            } else {
                let bind = Mat4::from_translation(rest);
                (bind, bind)
            };
            source[i] = if p < n { source[p] * a } else { a };
            reduced[i] = if p < n { reduced[p] * b } else { b };
            locals[i] = (a, b);
            let d = source[i].w_axis.distance_squared(reduced[i].w_axis);
            ensure!(d.is_finite(), "関節位置が範囲外です");
            if d <= limit_sq {
                continue;
            }
            let mut j = i;
            let mut point = glam::Vec4::W;
            let mut best = f32::INFINITY;
            let mut fix = None;
            while j < n {
                checks += 1;
                ensure!(
                    checks <= 16 * LIMIT,
                    excess("関節の検証範囲が過大です。区間を分けてください")
                );
                let parent = model.bones[j].parent as usize;
                let (original, current) = locals[j];
                if original != current {
                    let mut trial = original * point;
                    if parent < n {
                        trial = reduced[parent] * trial;
                    }
                    let error = source[i].w_axis.distance_squared(trial);
                    if error < best {
                        best = error;
                        fix = inputs[j].0;
                    }
                }
                point = current * point;
                j = parent;
            }
            fix.context("関節位置を修正できません")?.pin(f, &mut pins);
        }
    }
    Ok(pins)
}
