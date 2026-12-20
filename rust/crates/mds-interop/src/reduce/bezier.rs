//! 連続する短いベイク区間の VMD 補間。4 軸で制御点を別々に選ぶ。
use super::*;
use glam::Vec4;
use std::sync::LazyLock;

/// ボーン名、区間の終端フレーム、4 軸の制御点。線形の区間は含めない。
pub(crate) type Curves = BTreeMap<String, BTreeMap<u32, [u8; 16]>>;

const LINEAR: [u8; 16] = [
    20, 20, 20, 20, 20, 20, 20, 20, 107, 107, 107, 107, 107, 107, 107, 107,
];
pub(super) const MAX_SPAN: usize = 10;
// 中間値の探索表は 1/8192 刻み。格納値はすべて VMD の 7 ビット。
const MID: usize = 8192;

/// VMD では各軸の制御点を 16 バイトおきの 4 行に重複して格納する。
/// 先頭ブロックの 2、3 バイト目（0 始まり）は物理 OFF 指定にも使われる。
/// 実際の Z と回転の第 1 制御点は 32、48 バイト目に残す。
pub(crate) fn pack(curve: Option<&[u8; 16]>) -> [u8; 64] {
    let c = curve.unwrap_or(&LINEAR);
    let mut bytes = std::array::from_fn(|i| c.get(i % 16 + i / 16).copied().unwrap_or(0));
    if bytes[2..4] == 3939_u16.to_le_bytes() {
        bytes[2..4].fill(0);
    }
    bytes
}

fn align(q: Quat, a: Quat) -> Quat {
    if q.dot(a) < 0. {
        -q
    } else {
        q
    }
}

fn axis([x, y, z, w]: [u8; 4], t: f32) -> f32 {
    let mut a = LINEAR;
    [a[0], a[4], a[8], a[12]] = [x, y, z, w];
    mds_scene::curve::bone_ease(&a, 0, t)
}

// 中間に 1 点だけある区間では制御点が一意に定まらない。
// 両制御点の横間隔を約 1/3 に保ちながら、単調な候補の中で中央の値を合わせる。
static HALF: LazyLock<Vec<[u8; 4]>> = LazyLock::new(|| {
    let mut opts = Vec::new();
    for j in 0u8..=127 {
        let x = j.saturating_sub(21);
        let z = (j + 22).min(127);
        for sum in 0..=254i16 {
            let y = ((sum - 43) / 2).clamp((sum - 127).max(0), 127);
            let c = [x, y as u8, z, (sum - y) as u8];
            opts.push((axis(c, 0.5), c));
        }
    }
    opts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut i = 0;
    (0..=MID)
        .map(|k| {
            let t = k as f32 / MID as f32;
            while i + 1 < opts.len() && (opts[i + 1].0 - t).abs() <= (opts[i].0 - t).abs() {
                i += 1;
            }
            let [x1, y1, x2, y2] = opts[i].1;
            // 同じ直線を表す制御点は一つに揃える。これで局所姿勢の
            // 計算順による微小な丸め差を、曲線の改善として数えずに済む。
            if k == MID / 2 || (x1 == y1 && x2 == y2) {
                [20, 20, 107, 107]
            } else {
                opts[i].1
            }
        })
        .collect()
});

struct Basis {
    p: f32,
    q: f32,
    bias: f32,
    eval: Vec<f32>,
}

fn index(n: usize, k: usize) -> usize {
    (n - 2) * (n - 1) / 2 + k - 1
}

// 固定した X に対して候補を事前計算する。二分探索の丸めも含めて本家の式に揃える。
static TABLE: LazyLock<Vec<Basis>> = LazyLock::new(|| {
    let mut table = Vec::new();
    for n in 2..=MAX_SPAN {
        for k in 1..n {
            let t = k as f32 / n as f32;
            let eval: Vec<_> = (0..128)
                .flat_map(|y| (0..128).map(move |w| axis([42, y, 85, w], t)))
                .collect();
            table.push(Basis {
                p: eval[127 * 128] - eval[0],
                q: eval[127] - eval[0],
                bias: eval[0],
                eval,
            });
        }
    }
    table
});

// 始点・終点の回転を結ぶ四元数の弦に射影し、量子化後の誤差を slerp で判定する。
pub(super) fn proposal(track: &[(u32, Pose)]) -> Option<[u8; 16]> {
    let n = track.len() - 1;
    if !(2..=MAX_SPAN).contains(&n) || track[n].0 - track[0].0 != n as u32 {
        return None;
    }
    let a = track[0].1;
    let b = track[n].1;
    let dir = align(b.rot, a.rot) - a.rot;
    let denom = (b.pos - a.pos).extend(dir.length_squared());
    let displacement = |p: Pose| (p.pos - a.pos).extend((align(p.rot, a.rot) - a.rot).dot(dir));
    let mut c = LINEAR;
    if n == 2 {
        let p = displacement(track[1].1);
        for j in 0..4 {
            if denom[j].abs() > 1e-15 {
                let i = ((p[j] / denom[j]).clamp(0., 1.) * MID as f32).round() as usize;
                [c[j], c[j + 4], c[j + 8], c[j + 12]] = HALF[i];
            }
        }
    } else {
        // 固定した X では、各時刻の値が Y1、Y2 の一次式になる。
        // 4 軸について同じ 2 × 2 の正規方程式を使う。
        let mut l = Vec4::ZERO;
        let mut r = Vec4::ZERO;
        let (mut ll, mut lr, mut rr) = (0., 0., 0.);
        for (k, &(_, p)) in track[1..n].iter().enumerate() {
            let basis = &TABLE[index(n, k + 1)];
            let (x, y) = (basis.p, basis.q);
            let val = displacement(p) - denom * basis.bias;
            l += x * val;
            r += y * val;
            ll += x * x;
            lr += x * y;
            rr += y * y;
        }
        for j in 0..4 {
            if denom[j].abs() < 1e-15 {
                continue;
            }
            let s = 127. * l[j] / denom[j];
            let t = 127. * r[j] / denom[j];
            let d = ll * rr - lr * lr;
            let mut u = (rr * s - lr * t) / d;
            let mut v = (ll * t - lr * s) / d;
            // 制御点が 0 ≤ Y1 ≤ Y2 ≤ 127 から外れたら境界上で解き直す。
            if u < 0. {
                u = 0.;
                v = t / rr;
            }
            if v > 127. {
                v = 127.;
                u = (s - lr * 127.) / ll;
            }
            if u > v {
                u = (s + t) / (ll + 2. * lr + rr);
                v = u;
            }
            let (u, v) = (
                u.round().clamp(0., 127.) as u8,
                v.round().clamp(0., 127.) as u8,
            );
            if u == 42 && v == 85 {
                continue;
            }
            [c[j], c[j + 4], c[j + 8], c[j + 12]] = [42, u, 85, v];
        }
    }
    (c != LINEAR).then_some(c)
}

pub(super) fn sample(a: (u32, Pose), b: (u32, Pose), f: u32, ctrl: &[u8; 16]) -> Pose {
    let n = (b.0 - a.0) as usize;
    let k = (f - a.0) as usize;
    let t = k as f32 / n as f32;
    let weight = |i: usize| {
        if ctrl[i] == ctrl[i + 4] && ctrl[i + 8] == ctrl[i + 12] {
            t
        } else if ctrl[i] == 42 && ctrl[i + 8] == 85 && n <= MAX_SPAN {
            TABLE[index(n, k)].eval[ctrl[i + 4] as usize * 128 + ctrl[i + 12] as usize]
        } else {
            mds_scene::curve::bone_ease(ctrl, i, t)
        }
    };
    Pose {
        pos: a.1.pos + (b.1.pos - a.1.pos) * Vec3::new(weight(0), weight(1), weight(2)),
        rot: a.1.rot.slerp(b.1.rot, weight(3)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midpoint_table_is_monotone_and_canonical() {
        let mut previous = 0.;
        for &c in HALF.iter() {
            let [x1, y1, x2, y2] = c;
            assert!(x1 <= x2 && x2 <= 127 && y1 <= y2 && y2 <= 127);
            let current = axis(c, 0.5);
            assert!(current >= previous);
            if x1 == y1 && x2 == y2 {
                assert_eq!(c, [20, 20, 107, 107]);
            }
            previous = current;
        }
    }
}
