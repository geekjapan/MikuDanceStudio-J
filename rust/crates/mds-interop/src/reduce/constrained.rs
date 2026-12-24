//! ボーンの総キー数と局所誤差を同時に指定したときの区間選択。
use super::*;
use glam::DMat4;

// 同次座標 x の外積の和 M = Σ w x xᵀ を各関節の座標系で持つ。
// 子の変換 T を反映した和は T M Tᵀ。毎コマ全頂点を変形する必要がない。
fn moments<'a>(
    m: &'a Pmx,
    motion: &Motion,
    joint_weight: f32,
) -> Result<HashMap<&'a str, Vec<Mat4>>> {
    let order = leaves_first(m)?;
    let rest: Vec<_> = m.bones.iter().map(|b| Vec3::from(b.position)).collect();
    let mut local = vec![DMat4::ZERO; order.len()];
    for v in &m.vertices {
        for (k, w) in v.bones.into_iter().zip(skin_weights(v)) {
            if w == 0. {
                continue;
            }
            let i = k as usize;
            let a = local.get_mut(i).context("ウェイトの参照先がありません")?;
            let x = (Vec3::from(v.position) - rest[i]).as_dvec3().extend(1.);
            *a += DMat4::from_cols(x * x.x, x * x.y, x * x.z, x) * f64::from(w);
        }
    }
    ensure!(
        local.iter().any(|x| x.w_axis.w > 0.),
        "頂点ウェイトが必要です"
    );
    // 各ボーンの原点 (0,0,0,1) も変位の評価点に含める。メッシュを
    // 動かさない末端でも、親のわずかな角度差が大きな位置差になり得る。
    for matrix in &mut local {
        matrix.w_axis.w += f64::from(joint_weight);
    }
    let tracks: Vec<_> = m
        .bones
        .iter()
        .map(|b| motion.bones.get(&b.name.text))
        .collect();
    let mut times: Vec<_> = motion.bones.values().flatten().map(|k| k.0).collect();
    times.sort_unstable();
    times.dedup();
    // 時刻がボーンごとに極端に異なる素材で、時刻数×全ボーン数の膨張を防ぐ。
    let fixed = order.len().saturating_mul(times.len()) > 4 * LIMIT;
    if fixed {
        tell(Note::RestWeights);
        times.truncate(1);
    }
    let mut out: Vec<Vec<Mat4>> = tracks.iter().map(|_| Vec::new()).collect();
    let mut world = local.clone();
    let all = 3 * times.len();
    for (i, f) in times.into_iter().enumerate() {
        step(i, all)?;
        world.copy_from_slice(&local);
        for &i in &order {
            let mut transform = Mat4::IDENTITY;
            if let Some(track) = tracks[i] {
                let sample = track.get(out[i].len()).filter(|k| k.0 == f);
                if fixed || sample.is_some() {
                    let value = world[i].as_mat4();
                    ensure!(value.is_finite(), "頂点の影響が範囲外です");
                    out[i].push(value);
                }
                if !fixed {
                    let p = sample.map_or_else(|| pose(track, f), |k| k.1);
                    transform = Mat4::from_rotation_translation(p.rot, p.pos);
                }
            }
            let parent = m.bones[i].parent;
            if parent >= 0 {
                let j = parent as usize;
                transform.w_axis += (rest[i] - rest[j]).extend(0.);
                let t = transform.as_dmat4();
                let child = t * world[i] * t.transpose();
                world[j] += child;
            }
        }
    }
    Ok(m.bones
        .iter()
        .zip(out)
        .map(|(b, v)| (b.name.text.as_str(), v))
        .collect())
}

// 変換差 D に対し Σ w |Dx|² = trace(D M Dᵀ)。複数ボーン間の相殺と
// SDEF は近似になる。補助ボーンにも小さな重みと回転半径を与える。
fn displacement(a: Pose, b: Pose, m: Mat4) -> f64 {
    let d = Mat4::from_rotation_translation(a.rot, a.pos)
        - Mat4::from_rotation_translation(b.rot, b.pos);
    let e = (0..3)
        .map(|i| {
            let r = d.row(i);
            r.dot(m * r)
        })
        .sum::<f32>();
    let sine_sq = (b.rot.conjugate() * a.rot).xyz().length_squared();
    f64::from(e.max(0.) + 0.2 * (a.pos.distance_squared(b.pos) + 0.64 * sine_sq))
}

fn best_segment(
    track: &[(u32, Pose)],
    weights: &[Mat4],
    lo: usize,
    hi: usize,
    tol: Tolerance,
) -> (f64, Option<[u8; 16]>) {
    let ends = [track[lo], track[hi]];
    let score = |ctrl: Option<&[u8; 16]>| {
        let mut sum = 0.;
        for i in lo + 1..hi {
            let (f, b) = track[i];
            let a = match ctrl {
                Some(c) => bezier::sample(ends[0], ends[1], f, c),
                None => pose(&ends, f),
            };
            if tol.error(a, b) > 1. {
                return f64::INFINITY;
            }
            sum += displacement(a, b, weights[if weights.len() == 1 { 0 } else { i }]);
        }
        sum
    };
    let linear = score(None);
    if tol.bezier && linear > 0. {
        if let Some(ctrl) = bezier::proposal(&track[lo..=hi]) {
            let cost = score(Some(&ctrl));
            if cost < linear {
                return (cost, Some(ctrl));
            }
        }
    }
    (linear, None)
}

// 全候補に制御点を保存するとメモリ消費が大きい。採用区間だけ再計算し、
// FK の検証と VMD の書き出しに同じ量子化済みの補間曲線を渡す。
fn selected_curves(
    t: &Motion,
    weights: &HashMap<&str, Vec<Mat4>>,
    keep: &[bool],
    tol: Tolerance,
) -> Result<bezier::Curves> {
    let mut curves = bezier::Curves::new();
    if !tol.bezier {
        return Ok(curves);
    }
    let mut first = 0;
    for (name, track) in &t.bones {
        check()?;
        let m = &weights[name.as_str()];
        let mut lo = 0;
        let mut map = BTreeMap::new();
        for hi in 1..track.len() {
            if keep[first + hi] {
                if let (_, Some(c)) = best_segment(track, m, lo, hi, tol) {
                    map.insert(track[hi].0, c);
                }
                lo = hi;
            }
        }
        if !map.is_empty() {
            curves.insert(name.clone(), map);
        }
        first += track.len();
    }
    Ok(curves)
}

#[derive(Default)]
struct Segments {
    // 各入力キーで終わる候補区間の始点と二乗誤差の総和。
    offsets: Vec<usize>,
    edges: Vec<(u32, f32)>,
}

impl Segments {
    fn add(&mut self, track: &[(u32, Pose)], weights: &[Mat4], tol: Tolerance) -> Result<()> {
        ensure!(
            weights.len() == 1 || weights.len() == track.len(),
            "頂点の評価時刻が不一致です"
        );
        let base = self.offsets.len();
        let anchors = tol.anchors(track)?;
        let mut last = 0;
        for (hi, &anchor) in anchors.iter().enumerate() {
            self.offsets.push(self.edges.len());
            check()?;
            let mut consider = |lo: usize| -> Result<()> {
                if hi - lo > bezier::MAX_SPAN {
                    check()?;
                }
                let (sum, _) = best_segment(track, weights, lo, hi, tol);
                if sum == f64::INFINITY {
                    return Ok(());
                }
                ensure!((sum as f32).is_finite(), "補間の誤差が範囲外です");
                self.edges.push(((base + lo) as u32, sum as f32));
                Ok(())
            };
            // 短区間は全探索。長区間は長さに応じて候補の間隔を開き、
            // 許容差だけで間引いた結果の区間と全体を結ぶ候補も残す。
            for len in 1..=hi.min(bezier::MAX_SPAN) {
                consider(hi - len)?;
            }
            let mut step = 4;
            while 3 * step <= hi {
                if hi % step == 0 {
                    for len in [3 * step, 4 * step, 5 * step] {
                        if len <= hi {
                            consider(hi - len)?;
                        }
                    }
                }
                step *= 2;
            }
            if anchor {
                if hi - last > bezier::MAX_SPAN {
                    consider(last)?;
                }
                if hi + 1 == track.len() && last > 0 && hi > bezier::MAX_SPAN {
                    consider(0)?;
                }
                last = hi;
            }
        }
        Ok(())
    }

    // 1 キーあたりの費用を固定すると、各トラックは独立な最短経路になる。
    // 費用なしの場合と最少キーの場合から始め、総数の上限へ近づける。
    fn solve(&self, price: Option<f64>) -> Result<Solution> {
        let mut cells = Vec::<(usize, f64, usize)>::with_capacity(self.offsets.len());
        for (i, span) in self.offsets.windows(2).enumerate() {
            if i % 4096 == 0 {
                check()?;
            }
            let mut best = (usize::MAX, f64::INFINITY, i);
            for &(lo, e) in &self.edges[span[0]..span[1]] {
                let (count, error, _) = cells[lo as usize];
                let next = (count + 1, error + f64::from(e), lo as usize);
                let improve = match price {
                    None => (next.0, next.1) < (best.0, best.1),
                    Some(p) => {
                        (next.1 + p * next.0 as f64, next.0) < (best.1 + p * best.0 as f64, best.0)
                    }
                };
                if improve {
                    best = next;
                }
            }
            cells.push(if span[0] == span[1] { (1, 0., i) } else { best });
        }
        let mut solution = Solution {
            keep: vec![false; cells.len()],
            count: 0,
            error: 0.,
        };
        let mut end = cells.len();
        while end > 0 {
            let mut i = end - 1;
            solution.count += cells[i].0;
            solution.error += cells[i].1;
            loop {
                solution.keep[i] = true;
                let prev = cells[i].2;
                if prev == i {
                    break;
                }
                i = prev;
            }
            end = i;
        }
        Ok(solution)
    }

    // 固定したキーをまたぐ区間だけを候補から外す。前回の固定も維持する。
    fn pin(&mut self, pins: &[bool]) {
        let mut required = 0;
        let mut write = 0;
        for (i, &pin) in pins.iter().enumerate() {
            let range = self.offsets[i]..self.offsets[i + 1];
            self.offsets[i] = write;
            for j in range {
                if self.edges[j].0 >= required {
                    self.edges[write] = self.edges[j];
                    write += 1;
                }
            }
            if pin {
                required = i as u32;
            }
        }
        self.edges.truncate(write);
        self.offsets[pins.len()] = write;
    }

    fn choose(&self, budget: usize) -> Result<Vec<bool>> {
        let mut compact = self.solve(None)?;
        ensure!(compact.count <= budget,
            "指定した許容差で見つかった最少の候補は {} キーです。区間を分けるか、上限または許容差を調整してください", compact.count);
        let mut accurate = self.solve(Some(0.))?;
        if accurate.count <= budget {
            return Ok(accurate.keep);
        }
        for _ in 0..32 {
            if compact.count == budget {
                break;
            }
            let price = (compact.error - accurate.error) / (accurate.count - compact.count) as f64;
            let next = self.solve(Some(price))?;
            if next.count <= compact.count || next.count >= accurate.count {
                break;
            }
            if next.count > budget {
                accurate = next;
            } else {
                compact = next;
            }
        }
        // 左右対称の動きなどで同点の区間が多いと、費用を変えても総数が
        // 飛び越える。両経路の共通キー間だけを入れ替え、残りの枠を使う。
        let mut start = 0;
        for end in 0..compact.keep.len() {
            if compact.count == budget {
                break;
            }
            if compact.keep[end] && accurate.keep[end] {
                let old = &mut compact.keep[start..end];
                let new = &accurate.keep[start..end];
                let count = |mask: &[bool]| mask.iter().filter(|&&keep| keep).count();
                let extra = count(new).saturating_sub(count(old));
                if extra > 0 && extra <= budget - compact.count {
                    old.copy_from_slice(new);
                    compact.count += extra;
                }
                start = end + 1;
            }
        }
        Ok(compact.keep)
    }
}

struct Solution {
    keep: Vec<bool>,
    count: usize,
    error: f64,
}

pub(crate) fn fit(
    t: &mut Motion,
    model: &Pmx,
    budget: usize,
    tol: Tolerance,
    joint_weight: f32,
) -> Result<bezier::Curves> {
    t.bones.retain(|_, a| {
        if tol.joint_sq.is_some() || tol.kept_frames.is_some() {
            // 長い子ボーンや保護区間では、ごく微小な回転も無視できない。
            a.iter()
                .any(|(_, p)| p.pos != Vec3::ZERO || p.rot.xyz() != Vec3::ZERO)
        } else {
            !(rest_track(a) && tol.neutral(a))
        }
    });
    let before = t.bones.values().map(Vec::len).sum::<usize>();
    ensure!(
        before > 0 && before <= LIMIT,
        "間引くボーンキーの数が範囲外です"
    );
    // 入力に既にあるキーだけを保護する。疎なトラックに新しいキーは追加しない。
    let required = if let Some((lo, hi)) = tol.kept_frames {
        ensure!(
            t.bones
                .values()
                .any(|track| track.last().is_some_and(|p| p.0 >= hi)),
            "--keep-frames がボーンの最終時刻を超えています"
        );
        let pins: Vec<bool> = t
            .bones
            .values()
            .flatten()
            .map(|(f, _)| (lo..=hi).contains(f))
            .collect();
        let count = pins.iter().filter(|p| **p).count();
        ensure!(
            count > 0,
            "--keep-frames の範囲に動きのあるトラックのキーがありません"
        );
        ensure!(
            count <= budget,
            "保護対象の {count} キーが --bone-keys の上限を超えています"
        );
        Some(pins)
    } else {
        None
    };
    if before <= budget {
        return Ok(Default::default());
    }
    let mut weights = moments(model, t, joint_weight)?;
    let mut graph = Segments::default();
    for (name, track) in &t.bones {
        let m = weights
            .get(name.as_str())
            .context("対応するボーンがありません")?;
        graph.add(track, m, tol)?;
        if !tol.bezier {
            weights.remove(name.as_str());
        }
    }
    graph.offsets.push(graph.edges.len());
    if let Some(pins) = required {
        graph.pin(&pins);
    }
    let mut keep = graph.choose(budget)?;
    let mut curves = selected_curves(t, &weights, &keep, tol)?;
    if let Some(limit) = tol.joint_sq {
        // ほかの区間の選択が変わるため、再配分のたびに全コマを検査する。
        // 収束しない場合は誤差超過のデータを書かずに終了する。
        for pass in 0.. {
            let pins = world::violations(model, t, &keep, limit, &curves)?;
            if !pins.iter().any(|&p| p) {
                break;
            }
            let new = pins.iter().zip(&keep).filter(|(p, k)| **p && !**k).count();
            ensure!(pass < 24 && new > 0, "関節位置の許容差を満たす候補が見つかりません。区間を分けるか上限を調整してください");
            tell(Note::Pinned(new));
            graph.pin(&pins);
            keep = graph.choose(budget)?;
            curves = selected_curves(t, &weights, &keep, tol)?;
        }
    }
    if tol.bezier {
        tell(Note::Bezier(curves.values().map(BTreeMap::len).sum()));
    }
    let mut mask = keep.into_iter();
    let mut count = 0;
    for track in t.bones.values_mut() {
        track.retain(|_| mask.next().unwrap());
        count += track.len();
    }
    tell(Note::Chosen {
        before,
        after: count,
    });
    Ok(curves)
}
