//! 透視カメラを 30 fps の glTF ノードアニメーションと往復する。
//! MMD の回転中心と実際のレンズ位置は距離のぶんだけ異なる。
use super::*;
use glam::EulerRot;
use mds_formats::vmd::CameraKey;
use mds_scene::curve::camera_ease;

#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub lens: Vec3,
    pub rotation: Quat,
    pub distance: f32,
    pub fov: f32,
}

fn check_optics(distance: f32, fov: f32) -> Result<()> {
    ensure!(
        distance.is_finite() && fov.is_finite() && fov > 0. && fov < 180.,
        "カメラ距離・画角が不正です"
    );
    Ok(())
}

pub fn sample(v: &Vmd) -> Result<Vec<Sample>> {
    let v1 = v.header.starts_with(b"Vocaloid Motion Data file\0");
    let keys: Vec<_> = v.cameras.iter().flatten().collect();
    let Some(last) = keys.iter().map(|k| k.frame as usize).max() else {
        return Ok(vec![]);
    };
    sample_keys(keys, v1, last)
}

/// PMM のリンク順に有効なキーだけを収集する。指定した最終フレームが
/// 補間区間の途中なら、その直後のキーも計算に必要になる。
pub fn bake_pmm(scene: &mds_formats::pmm::Pmm, end: u32) -> Result<(Vec<Sample>, Option<String>)> {
    let [first] = scene.camera.heads() else {
        bail!("PMM のカメラの先頭キーが不正です");
    };
    let mut key = first;
    let mut keys = vec![];
    let mut index = 0;
    loop {
        ensure!(
            key.parent_model < 0 && key.perspective == 0,
            "親ボーン付きまたは平行投影の PMM カメラは未対応です"
        );
        keys.push(CameraKey {
            frame: key.frame,
            distance: key.distance,
            eye: key.eye,
            target: key.target,
            interpolation: std::array::from_fn(|i| key.interpolation[[0, 2, 1, 3][i % 4]][i / 4]),
            fov: key.fov.try_into().context("負の画角")?,
            perspective: 0,
        });
        if key.frame >= end || key.next == 0 {
            break;
        }
        let next = scene
            .camera
            .get(key.next)
            .context("PMM のカメラキーがありません")?;
        ensure!(
            next.previous == index && next.frame > key.frame,
            "PMM のカメラキーの順序が不正です"
        );
        index = key.next;
        key = next;
    }
    let samples = sample_keys(keys.iter().collect(), false, end as usize)?;
    keys.retain(|k| k.frame <= end);
    Ok((samples, encode_controls(&keys)?))
}

fn sample_keys(mut keys: Vec<&CameraKey>, v1: bool, last: usize) -> Result<Vec<Sample>> {
    ensure!(last < LIMIT / 4, excess("カメラのベイク範囲過大"));
    keys.sort_by_key(|k| k.frame);
    ensure!(
        keys.windows(2).all(|a| a[0].frame < a[1].frame),
        "カメラの同一フレームに複数のキーがあります"
    );
    for k in &keys {
        ensure!(
            v1 || k.perspective == 0,
            "平行投影のカメラは glTF 交換の対象外です"
        );
        check_optics(k.distance, if v1 { 45. } else { k.fov as f32 })?;
        ensure!(
            k.eye.iter().chain(&k.target).all(|x| x.is_finite()),
            "カメラに非有限の位置・回転があります"
        );
    }
    let mut result = Vec::with_capacity(last + 1);
    let mut left = 0;
    for f in 0..=last as u32 {
        if f % 1024 == 0 {
            step(f as usize, last)?;
        }
        while left + 1 < keys.len() && keys[left + 1].frame <= f {
            left += 1;
        }
        let a = keys[left];
        let b = keys[(left + 1).min(keys.len() - 1)];
        let t = if f <= a.frame || a.frame == b.frame {
            0.
        } else {
            (f - a.frame) as f32 / (b.frame - a.frame) as f32
        };
        // VMD の x1,x2,y1,y2 を PMM の x1,y1,x2,y2 に直す。
        let curve = std::array::from_fn(|row| {
            std::array::from_fn(|axis| {
                b.interpolation[if v1 { 0 } else { 4 * axis } + [0, 2, 1, 3][row]]
            })
        });
        let value = |axis, lo: f32, hi: f32| {
            if t == 0. {
                lo
            } else {
                let k = f64::from(camera_ease(&curve, axis, t));
                (f64::from(lo) + (f64::from(hi) - f64::from(lo)) * k) as f32
            }
        };
        let pivot = Vec3::from_array(std::array::from_fn(|i| value(i, a.eye[i], b.eye[i])));
        let [x, y, z] = std::array::from_fn(|i| value(3, a.target[i], b.target[i]));
        let rotation = norm(Quat::from_euler(EulerRot::YXZ, -y, -x, -z))?;
        let distance = value(4, a.distance, b.distance);
        let fov = if v1 {
            45.
        } else {
            value(5, a.fov as f32, b.fov as f32)
        };
        check_optics(distance, fov)?;
        let lens = pivot + rotation * Vec3::Z * distance;
        ensure!(lens.is_finite(), "カメラ位置の範囲外");
        result.push(Sample {
            lens,
            rotation,
            distance,
            fov,
        });
    }
    Ok(result)
}

pub fn rebuild(optics: &str, tr: &[(u32, Vec3)], rot: &[(u32, Quat)]) -> Result<Vec<Sample>> {
    let values: Vec<[f32; 2]> =
        serde_json::from_str(optics).context("カメラの距離・画角を読めません")?;
    ensure!(
        !values.is_empty() && values.len() <= LIMIT / 4 && !tr.is_empty() && !rot.is_empty(),
        "カメラのサンプル数異常"
    );
    ensure!(
        tr.last().unwrap().0.max(rot.last().unwrap().0) < values.len() as u32,
        "カメラの範囲と画角のサンプルが一致しません"
    );
    values
        .into_iter()
        .enumerate()
        .map(|(f, [distance, fov])| {
            check_optics(distance, fov)?;
            let (a, b, t) = span(tr, f as u32);
            let lens = a.lerp(*b, t);
            let (a, b, t) = span(rot, f as u32);
            let rotation = norm(a.slerp(*b, t))?;
            ensure!(lens.is_finite(), "不正なカメラ座標");
            Ok(Sample {
                lens,
                rotation,
                distance,
                fov,
            })
        })
        .collect()
}

// VMD の画角は整数度だが、その間の補間値は小数になる。
// 再サンプリングによる丸めを防ぐため、未編集のキーと補間曲線を別途持つ。
// 元ファイルのメタデータやカメラ以外のトラックは含めない。
type Controls = (u32, f32, [f32; 3], [f32; 3], [u8; 24], u32);
pub fn controls(v: &Vmd) -> Result<Option<String>> {
    if v.header.starts_with(b"Vocaloid Motion Data file\0") {
        return Ok(None);
    }
    let Some(keys) = v.cameras.as_ref().filter(|keys| !keys.is_empty()) else {
        return Ok(None);
    };
    encode_controls(keys)
}

fn encode_controls(keys: &[CameraKey]) -> Result<Option<String>> {
    if keys.is_empty() {
        return Ok(None);
    }
    let values = keys
        .iter()
        .map(|k| (k.frame, k.distance, k.eye, k.target, k.interpolation, k.fov))
        .collect::<Vec<Controls>>();
    Ok(Some(serde_json::to_string(&values)?))
}

/// 区間内のカメラキーを先頭 0 に移す。端の補間が変化する場合は
/// write で実サンプルと照合し、必要なところだけを補う。
pub fn trim(motion: &mut Motion, start: u32, end: u32) -> Result<()> {
    let samples = &mut motion.camera;
    if samples.is_empty() {
        return Ok(());
    }
    if let Some(data) = motion.camera_controls.take() {
        let mut keys = load_controls(&data, samples.len())?;
        keys.retain(|k| (start..=end).contains(&k.frame));
        for k in &mut keys {
            k.frame -= start;
        }
        motion.camera_controls = encode_controls(&keys)?;
    }
    let last = samples.len() - 1;
    *samples = samples[(start as usize).min(last)..=(end as usize).min(last)].to_vec();
    Ok(())
}

fn load_controls(data: &str, frames: usize) -> Result<Vec<CameraKey>> {
    ensure!(
        data.len() <= frames.saturating_mul(512),
        "カメラ補間情報が過大です"
    );
    let values: Vec<Controls> = serde_json::from_str(data).context("不正なカメラ補間情報")?;
    ensure!(
        values.len() <= frames && values.iter().all(|k| (k.0 as usize) < frames),
        "カメラのキー数または時刻が範囲外です"
    );
    Ok(values
        .into_iter()
        .map(
            |(frame, distance, eye, target, interpolation, fov)| CameraKey {
                frame,
                distance,
                eye,
                target,
                interpolation,
                fov,
                perspective: 0,
            },
        )
        .collect())
}

pub fn write(v: &mut Vmd, track: &[Sample], controls: Option<&str>, new_file: bool) -> Result<()> {
    if track.is_empty() {
        return Ok(());
    }
    if new_file && v.bones.is_empty() && v.morphs.is_empty() {
        let mut name = encoding_rs::SHIFT_JIS.encode("カメラ・照明").0.into_owned();
        name.resize(20, 0);
        v.model_name = Sjis::from_raw(name);
    }
    if let Some(data) = controls.filter(|_| new_file) {
        v.cameras = Some(load_controls(data, track.len())?);
    }
    let mut original = sample(v)?;
    // PMM では最後のカメラキーの後も同じレンズ、向き、画角を保持する。
    // 末尾に編集がなければ、余分なキーを作らず元の補間を保つ。
    if let Some(&last) = original.last() {
        if original.len() < track.len() {
            original.resize(track.len(), last);
        }
    }
    let unchanged: Vec<_> = original
        .iter()
        .zip(track)
        .map(|(a, b)| {
            a.lens.distance(b.lens) < 1e-4
                && (a.rotation - b.rotation)
                    .length()
                    .min((a.rotation + b.rotation).length())
                    < 1e-5
                && (a.distance - b.distance).abs() < 1e-5
                && (a.fov - b.fov).abs() < 1e-4
        })
        .collect();
    if original.len() == track.len() && unchanged.iter().all(|&ok| ok) {
        return Ok(());
    }
    ensure!(
        !v.header.starts_with(b"Vocaloid Motion Data file\0"),
        "カメラ変更時は VMD 2 が必要です"
    );
    tell(Note::CameraResampled);
    let linear = |i: usize| -> Result<CameraKey> {
        let k = &track[i];
        let pivot = k.lens - k.rotation * Vec3::Z * k.distance;
        ensure!(pivot.is_finite(), "カメラの注視点が範囲外");
        let (y, x, z) = k.rotation.to_euler(EulerRot::YXZ);
        Ok(CameraKey {
            frame: i as u32,
            eye: pivot.to_array(),
            target: [-x, -y, -z],
            distance: k.distance,
            interpolation: std::array::from_fn(|i| if i % 2 == 0 { 20 } else { 107 }),
            fov: k.fov.round().clamp(1., 179.) as u32,
            perspective: 0,
        })
    };
    let mut keys = Vec::new();
    if original.len() == track.len() {
        // 補間曲線は右端のキーが持つ。編集していない区間には小数の
        // 中間画角を丸める誤差が広がらないよう、両端を含めて照合する。
        let mut controls = v.cameras.take().unwrap_or_default();
        controls.sort_by_key(|k| k.frame);
        let mut next = 0_usize;
        for key in controls {
            let end = key.frame as usize;
            if !unchanged[next.saturating_sub(1)..=end].iter().all(|&ok| ok) {
                for f in next..end {
                    keys.push(linear(f)?);
                }
            }
            // 一回転以上のオイラー角も、次の区間の始点として維持する。
            keys.push(if unchanged[end] { key } else { linear(end)? });
            next = end + 1;
        }
        if !unchanged[next.saturating_sub(1)..].iter().all(|&ok| ok) {
            for f in next..track.len() {
                keys.push(linear(f)?);
            }
        }
    } else {
        for f in 0..track.len() {
            keys.push(linear(f)?);
        }
    }
    v.cameras = Some(keys);
    Ok(())
}
