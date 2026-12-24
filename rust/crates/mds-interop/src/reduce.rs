//! 新規 VMD のボーンを局所誤差または総キー数を基準に間引く。
use super::*;
use glam::DVec3;
use std::collections::BinaryHeap;
pub(super) mod bezier;
pub(super) mod constrained;
mod world;

#[derive(Clone, Copy)]
pub(super) struct Tolerance {
    pub(super) bezier: bool,
    position_sq: f32,
    chord_sq: f32,
    joint_sq: Option<f32>,
    kept_frames: Option<(u32, u32)>,
}

impl Tolerance {
    pub(super) fn new(mm: f32, degrees: f32, scale: f32) -> Result<Self> {
        let position_sq = (mm / (1000. * scale)).powi(2);
        // q と -q は同じ回転。小角度で acos(dot) の丸めを避ける。
        let chord_sq = (2. * (degrees.to_radians() / 4.).sin()).powi(2);
        ensure!(
            mm > 0.
                && position_sq.is_normal()
                && degrees > 0.
                && degrees <= 180.
                && chord_sq.is_normal(),
            "ボーン位置と回転の許容差に正の有限値を指定してください（回転は 180 度以下）"
        );
        Ok(Self {
            position_sq,
            chord_sq,
            joint_sq: None,
            kept_frames: None,
            bezier: false,
        })
    }

    pub(super) fn with_kept_frames(self, range: &str) -> Result<Self> {
        let message = "--keep-frames には 開始-終了 を指定してください";
        let (lo, hi) = range.split_once('-').context(message)?;
        let first: u32 = lo.parse().context(message)?;
        let last: u32 = hi.parse().context(message)?;
        self.keep(first, last)
    }

    pub(super) fn keep(mut self, first: u32, last: u32) -> Result<Self> {
        ensure!(
            first <= last,
            "--keep-frames の終了は開始以降にしてください"
        );
        self.kept_frames = Some((first, last));
        Ok(self)
    }

    pub(super) fn with_joints(mut self, mm: f32, scale: f32) -> Result<Self> {
        let sq = (mm / (1000. * scale)).powi(2);
        ensure!(
            mm > 0. && sq.is_normal(),
            "--joint-mm には正の有限値を指定してください"
        );
        self.joint_sq = Some(sq);
        Ok(self)
    }

    fn error(self, a: Pose, b: Pose) -> f32 {
        let chord_sq = (a.rot - b.rot)
            .length_squared()
            .min((a.rot + b.rot).length_squared());
        (a.pos.distance_squared(b.pos) / self.position_sq).max(chord_sq / self.chord_sq)
    }

    fn neutral(self, track: &[(u32, Pose)]) -> bool {
        let rest = Pose {
            pos: Vec3::ZERO,
            rot: Quat::IDENTITY,
        };
        track.iter().all(|&(_, p)| self.error(p, rest) <= 1.)
    }

    fn simplify(self, track: &mut Vec<(u32, Pose)>) -> Result<()> {
        if self.neutral(track) {
            track.clear();
        }
        if track.len() > 2 {
            let mut mask = self.anchors(track)?.into_iter();
            track.retain(|_| mask.next().unwrap());
        }
        Ok(())
    }

    fn anchors(self, track: &[(u32, Pose)]) -> Result<Vec<bool>> {
        // 最も大きな誤差が残る位置で区間を分割する。深い再帰と偏った分割を避ける。
        let last = track.len() - 1;
        let mut spans = vec![(0, last)];
        let mut keep = vec![false; track.len()];
        keep[0] = true;
        keep[last] = true;
        while let Some((lo, hi)) = spans.pop() {
            check()?;
            if let Some(i) = self.worst(track, lo, hi) {
                let margin = (hi - lo) / 8;
                let i = i.clamp(lo + margin, hi - margin);
                keep[i] = true;
                spans.push((lo, i));
                spans.push((i, hi));
            }
        }
        Ok(keep)
    }

    /// 両端の間で、許容差を最も大きく超えるキー。
    fn worst(self, track: &[(u32, Pose)], lo: usize, hi: usize) -> Option<usize> {
        // `pose` と同じ値。全キーを何度も通るので、毎回の区間の検索を省く。
        let ((first, a), (last, b)) = (track[lo], track[hi]);
        let length = (last - first) as f32;
        let mut worst = 1.;
        let mut split = None;
        for (i, &(frame, value)) in track[lo + 1..hi].iter().enumerate() {
            let t = (frame - first) as f32 / length;
            let line = Pose {
                pos: a.pos.lerp(b.pos, t),
                rot: a.rot.slerp(b.rot, t),
            };
            let error = self.error(line, value);
            if error > worst {
                worst = error;
                split = Some(lo + i + 1);
            }
        }
        split
    }

    pub(super) fn apply(self, motion: &mut Motion) -> Result<()> {
        let mut before = 0;
        let mut after = 0;
        for track in motion.bones.values_mut() {
            before += track.len();
            self.simplify(track)?;
            after += track.len();
        }
        motion.bones.retain(|_, track| !track.is_empty());
        tell(Note::WithinTolerance { before, after });
        Ok(())
    }
}

// 子の変形は親の回転にも影響される。頂点を全親について列挙する代わりに、
// ウェイトと座標の一次・二次モーメントを葉から根へ一度だけ加算する。
#[derive(Clone, Copy, Default)]
struct Moments {
    mass: f64,
    sum: DVec3,
    sum_sq: f64,
}

struct Influence {
    mass: f64,
    radius_sq: f64,
}

fn leaves_first(model: &Pmx) -> Result<Vec<usize>> {
    let mut children = vec![0usize; model.bones.len()];
    for b in &model.bones {
        if b.parent >= 0 {
            *children
                .get_mut(b.parent as usize)
                .context("親ボーンがありません")? += 1;
        }
    }
    let mut leaves: Vec<_> = (0..children.len()).filter(|&i| children[i] == 0).collect();
    let mut order = Vec::with_capacity(children.len());
    while let Some(i) = leaves.pop() {
        order.push(i);
        let parent = model.bones[i].parent;
        if parent >= 0 {
            let j = parent as usize;
            children[j] -= 1;
            if children[j] == 0 {
                leaves.push(j);
            }
        }
    }
    ensure!(
        order.len() == model.bones.len(),
        "ボーンの親子関係が循環しています"
    );
    Ok(order)
}

fn influences(model: &Pmx) -> Result<HashMap<&str, Influence>> {
    let n = model.bones.len();
    let mut moments = vec![Moments::default(); n];
    for vertex in &model.vertices {
        let p = Vec3::from(vertex.position).as_dvec3();
        for (bone, w) in vertex.bones.into_iter().zip(skin_weights(vertex)) {
            if w == 0. {
                continue;
            }
            let m = moments
                .get_mut(bone as usize)
                .context("ウェイトの参照先がありません")?;
            let w = f64::from(w);
            m.mass += w;
            m.sum += w * p;
            m.sum_sq += w * p.length_squared();
        }
    }
    ensure!(
        moments.iter().any(|m| m.mass > 0.),
        "頂点ウェイトが必要です"
    );
    let mut result = HashMap::new();
    for i in leaves_first(model)? {
        let m = moments[i];
        let b = &model.bones[i];
        if b.parent >= 0 {
            let j = b.parent as usize;
            moments[j].mass += m.mass;
            moments[j].sum += m.sum;
            moments[j].sum_sq += m.sum_sq;
        }
        let p = Vec3::from(b.position).as_dvec3();
        let sum_sq = m.sum_sq - 2. * p.dot(m.sum) + m.mass * p.length_squared();
        // 補助ボーンや短い指先も、局所姿勢に応じてキーを残す。
        let radius_sq = if m.mass > 0. { sum_sq / m.mass } else { 0. };
        result.insert(
            b.name.text.as_str(),
            Influence {
                mass: m.mass.max(4.),
                radius_sq: radius_sq.max(0.6f64.powi(2)),
            },
        );
    }
    ensure!(result.len() == n, "ボーンの親子関係または名前が不正です");
    Ok(result)
}

impl Influence {
    // 区間を両端のキーで補間したときの位置差と、回転による変位の近似。
    // スキニング後の誤差の上限ではない。
    fn split(&self, track: &[(u32, Pose)], lo: usize, hi: usize) -> Option<(f64, usize)> {
        if hi <= lo + 1 {
            return None;
        }
        let endpoints = [track[lo], track[hi]];
        let mut peak = 0.;
        let mut total = 0.;
        let mut cut = lo;
        for (i, &(frame, b)) in track[lo + 1..hi].iter().enumerate() {
            let a = pose(&endpoints, frame);
            let chord = (a.rot - b.rot)
                .length_squared()
                .min((a.rot + b.rot).length_squared());
            let e =
                f64::from(a.pos.distance_squared(b.pos)) + 4. * self.radius_sq * f64::from(chord);
            total += e;
            if e > peak {
                peak = e;
                cut = lo + 1 + i;
            }
        }
        if peak == 0. {
            return None;
        }
        let margin = (hi - lo) / 12;
        Some((
            self.mass * (peak * total).sqrt(),
            cut.clamp(lo + margin, hi - margin),
        ))
    }
}

/// 最初と最後を確保し、変形への影響が大きい区間から全ボーン共通の枠を使う。
pub(super) fn fit(motion: &mut Motion, model: &Pmx, budget: usize) -> Result<()> {
    motion.bones.retain(|_, a| !rest_track(a));
    let before = motion.bones.values().map(Vec::len).sum::<usize>();
    ensure!(before > 0, "間引くボーントラックがありません");
    if before <= budget {
        return Ok(());
    }
    let weights = influences(model)?;
    let mut count = motion.bones.values().map(|a| a.len().min(2)).sum::<usize>();
    ensure!(
        count <= budget,
        "全トラックの両端を残すには {count} キー以上が必要です"
    );
    let mut keep = Vec::new();
    let mut tracks = Vec::new();
    for (name, track) in &motion.bones {
        tracks.push((
            track,
            weights
                .get(name.as_str())
                .context("対応するボーンがありません")?,
        ));
        let mut mask = vec![false; track.len()];
        mask[0] = true;
        mask[track.len() - 1] = true;
        keep.push(mask);
    }
    let mut heap = BinaryHeap::new();
    let enqueue = |heap: &mut BinaryHeap<_>, i: usize, lo, hi| -> Result<()> {
        let (track, influence) = tracks[i];
        if let Some((score, cut)) = influence.split(track, lo, hi) {
            ensure!(score.is_finite(), "キー間引きの変位が範囲外です");
            // 非負の有限数ではビット列の大小と数値の大小が一致する。
            heap.push((score.to_bits(), i, lo, hi, cut));
        }
        Ok(())
    };
    for (i, (track, _)) in tracks.iter().enumerate() {
        enqueue(&mut heap, i, 0, track.len() - 1)?;
    }
    while count < budget {
        let Some((_, i, lo, hi, cut)) = heap.pop() else {
            break;
        };
        step(count, budget)?;
        keep[i][cut] = true;
        count += 1;
        enqueue(&mut heap, i, lo, cut)?;
        enqueue(&mut heap, i, cut, hi)?;
    }
    for (track, mask) in motion.bones.values_mut().zip(keep) {
        let mut mask = mask.into_iter();
        track.retain(|_| mask.next().unwrap());
    }
    tell(Note::ByInfluence {
        before,
        after: count,
    });
    Ok(())
}
