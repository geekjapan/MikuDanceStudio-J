//! 検証用に記録したワールド姿勢を再利用する。MMD 本体の標準保存形式とは異なる。
use super::*;

pub(super) fn read(m: &Pmx, path: &Path, end: u32) -> Result<Motion> {
    ensure!(
        suffix(path) == "timed",
        "記録姿勢は .timed を指定してください"
    );
    let names = path.with_extension("names");
    ensure!(
        fs::metadata(&names)
            .with_context(|| names.display().to_string())?
            .len()
            <= 16 << 20,
        "姿勢記録の名前表が大きすぎます"
    );
    verify_names(m, &load(&names)?)?;
    let motion = decode(m, &load(path)?, end)?;
    eprintln!("ボーンと表情は記録姿勢を使用。PMM のモデルキーと物理は再評価しません");
    Ok(motion)
}

fn verify_names(m: &Pmx, names: &[u8]) -> Result<()> {
    let text = encoding_rs::SHIFT_JIS
        .decode_without_bom_handling_and_without_replacement(names)
        .context("姿勢記録の名前表が CP932 ではありません")?;
    let expected = m
        .bones
        .iter()
        .enumerate()
        .map(|(i, b)| format!("B\t{i}\t{}", b.name.text))
        .chain(
            m.morphs
                .iter()
                .enumerate()
                .map(|(i, v)| format!("M\t{i}\t{}", v.name.text)),
        );
    ensure!(
        text.lines().eq(expected),
        "姿勢記録の名前または順序と PMX が一致しません"
    );
    Ok(())
}

fn float(b: &[u8]) -> f32 {
    f32::from_le_bytes(b[..4].try_into().unwrap())
}

// 描画時刻が進んだ直後に、前の物理演算の結果を読み取ることがある。
// 親ごと動いているため、ワールド回転の単純な比較では判別できない。
fn repeated_physics(
    pairs: &[(usize, usize)],
    previous: &[Mat4],
    current: &[Mat4],
    observations: f32,
) -> bool {
    if observations >= 4. || previous.is_empty() {
        return false;
    }
    let mut moved = false;
    for &(index, parent) in pairs {
        let local = |pose: &[Mat4]| {
            let p = glam::Mat3::from_mat4(pose[parent]);
            (p, p.transpose() * glam::Mat3::from_mat4(pose[index]))
        };
        let (a, x) = local(previous);
        let (b, y) = local(current);
        if !x.abs_diff_eq(y, 1e-5) {
            return false;
        }
        moved |= !a.abs_diff_eq(b, 1e-4);
    }
    moved
}

fn decode(m: &Pmx, data: &[u8], end: u32) -> Result<Motion> {
    let width = 4 * (4 + 16 * m.bones.len() + m.morphs.len());
    ensure!(
        data.len().is_multiple_of(width),
        "姿勢記録の末尾が不完全です"
    );
    let count = end as usize + 1;
    ensure!(
        count <= data.len() / width,
        "指定区間の姿勢記録が足りません"
    );
    let mut selected = vec![None; count];
    for record in data.chunks_exact(width) {
        let start = float(record);
        let stop = float(&record[4..]);
        let frame = float(&record[8..]);
        let repeats = float(&record[12..]);
        ensure!(
            start == stop
                && frame >= 0.
                && frame.fract() == 0.
                && (start * 30. - frame).abs() < 0.01 + frame * f32::EPSILON
                && repeats >= 1.
                && repeats.fract() == 0.,
            "姿勢記録の時刻または観測回数が不正です"
        );
        if let Some(slot) = selected.get_mut(frame as usize) {
            // 読み取りの境界で複数候補がある場合、連続一致数が多い順、同数なら後の記録。
            if slot.is_none_or(|(n, _)| repeats >= n) {
                *slot = Some((repeats, &record[16..]));
            }
        }
    }
    let mut pairs = Vec::new();
    for body in &m.rigids {
        let index = body.bone as usize;
        if matches!(body.mode, 1 | 2) {
            if let Some(bone) = m.bones.get(index) {
                let parent = bone.parent as usize;
                if parent < m.bones.len() && parent != index {
                    pairs.push((index, parent));
                }
            }
        }
    }
    pairs.sort_unstable();
    pairs.dedup();
    let mut warnings = 0;
    let mut examples = Vec::new();
    let mut previous = Vec::with_capacity(m.bones.len());
    let mut motion = Motion::default();
    let mut world = Vec::with_capacity(m.bones.len());
    for (f, row) in selected.into_iter().enumerate() {
        let (repeats, row) = row.with_context(|| format!("フレーム {f} の姿勢記録がありません"))?;
        let (matrices, weights) = row.split_at(64 * m.bones.len());
        world.clear();
        for (i, raw) in matrices.chunks_exact(64).enumerate() {
            let matrix = Mat4::from_cols_array(&std::array::from_fn(|k| float(&raw[4 * k..])));
            let axes = glam::Mat3::from_mat4(matrix);
            ensure!(
                matrix.is_finite()
                    && matrix.row(3).abs_diff_eq(glam::Vec4::W, 0.0001)
                    && axes.determinant() > 0.
                    && (axes.transpose() * axes).abs_diff_eq(glam::Mat3::IDENTITY, 0.001),
                "フレーム {f} ボーン {i} の記録が剛体変換ではありません"
            );
            world.push(matrix);
        }
        if repeated_physics(&pairs, &previous, &world, repeats) {
            warnings += 1;
            if examples.len() < 16 {
                examples.push(f);
            }
        }
        motion.push_world(m, f as u32, &world, weights.chunks_exact(4).map(float))?;
        std::mem::swap(&mut previous, &mut world);
    }
    if warnings > 0 {
        eprintln!(
            "記録の要確認箇所が {warnings} コマあります（先頭最大16件 {examples:?}）。親が回転しても物理ボーン {} 本の局所回転が前コマと同じです。記録通りに出力します",
            pairs.len()
        );
    }
    Ok(motion)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Pmx {
        Pmx::read(include_bytes!("../../../../tests/fixtures/rust/morph4.pmx")).unwrap()
    }

    #[test]
    fn detects_repeated_local_rotations_despite_world_motion() {
        let child = Mat4::from_rotation_x(0.7);
        let parent = Mat4::from_rotation_y(0.4);
        let a = [Mat4::IDENTITY, child, child];
        let mut b = [parent, parent * child, parent * child];
        let pairs = [(1, 0), (2, 0)];
        assert!(repeated_physics(&pairs, &a, &b, 1.));
        assert!(!repeated_physics(&pairs, &a, &b, 4.));
        b[2] *= Mat4::from_rotation_z(0.05);
        assert!(!repeated_physics(&pairs, &a, &b, 1.));
    }

    #[test]
    fn skips_initial_static_and_translation_only_samples() {
        let a = [Mat4::IDENTITY; 2];
        let b = [Mat4::from_translation(Vec3::X); 2];
        let pairs = [(1, 0)];
        assert!(!repeated_physics(&pairs, &[], &a, 1.));
        assert!(!repeated_physics(&pairs, &a, &a, 1.));
        assert!(!repeated_physics(&pairs, &a, &b, 1.));
        assert!(!repeated_physics(&[], &a, &b, 1.));
    }

    fn sample(m: &Pmx, f: u32, n: u32, shift: f32) -> Vec<u8> {
        let t = f as f32 / 30.;
        let mut values = vec![t, t, f as f32, n as f32];
        for b in &m.bones {
            let pos = Vec3::from(b.position) + Vec3::Y * shift;
            values.extend(Mat4::from_translation(pos).to_cols_array());
        }
        values.extend(vec![shift / 10.; m.morphs.len()]);
        values.into_iter().flat_map(f32::to_le_bytes).collect()
    }

    #[test]
    fn uses_stable_world_pose_and_latest_tie() -> Result<()> {
        let m = fixture();
        let raw = [
            sample(&m, 1, 2, 8.),
            sample(&m, 0, 3, 4.),
            sample(&m, 0, 1, 9.),
            sample(&m, 1, 2, 5.),
        ]
        .concat();
        let t = decode(&m, &raw, 1)?;
        let root = &t.bones[&m.bones[0].name.text];
        assert_eq!(root[0].1.pos, Vec3::Y * 4.);
        assert_eq!(root[1].1.pos, Vec3::Y * 5.);
        assert_eq!(t.bones[&m.bones[1].name.text][1].1.pos, Vec3::ZERO);
        assert!(!t.morphs.is_empty());
        assert!(t.morphs.values().all(|v| v == &[(0, 0.4), (1, 0.5)]));
        assert_eq!(decode(&m, &raw, 0)?.bones[&m.bones[0].name.text].len(), 1);
        Ok(())
    }

    #[test]
    fn rejects_damaged_or_incompatible_recordings() -> Result<()> {
        let m = fixture();
        let mut names = String::new();
        for (i, b) in m.bones.iter().enumerate() {
            names += &format!("B\t{i}\t{}\r\n", b.name.text);
        }
        for (i, morph) in m.morphs.iter().enumerate() {
            names += &format!("M\t{i}\t{}\r\n", morph.name.text);
        }
        let mut n = encoding_rs::SHIFT_JIS.encode(&names).0.into_owned();
        verify_names(&m, &n)?;
        n[0] = b'M';
        assert!(verify_names(&m, &n).is_err());
        let row = sample(&m, 0, 3, 1.);
        assert!(decode(&m, &row[1..], 0).is_err());
        assert!(decode(&m, &row.repeat(2), 1).is_err());
        for (offset, val) in [
            (4, 0.5f32),
            (8, 0.1),
            (12, -1.),
            (16, 0.),
            (16, -1.),
            (16, 2.),
            (16 + 12, 1.),
            (16 + 48, f32::INFINITY),
            (row.len() - 4, f32::NAN),
        ] {
            let mut bad = row.clone();
            bad[offset..offset + 4].copy_from_slice(&val.to_le_bytes());
            assert!(decode(&m, &bad, 0).is_err());
        }
        Ok(())
    }
}
