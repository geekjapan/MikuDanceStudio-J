//! BVH は Y 上、右手系。各ジョイントが指定する回転軸の順序を保持する。
use super::*;
use glam::EulerRot;
use std::fmt::Write as _;

pub fn encode(m: &Pmx, motion: &Motion, scale: f32) -> Result<Vec<u8>> {
    let mut children = vec![vec![]; m.bones.len()];
    let mut roots = vec![];
    for (i, b) in m.bones.iter().enumerate() {
        ensure!(
            !b.name.text.is_empty()
                && !b.name.text.contains(['{', '}'])
                && !b.name.text.contains(char::is_whitespace),
            "BVHのボーン名に空白や括弧は使えません"
        );
        if b.parent < 0 {
            roots.push(i)
        } else {
            children[b.parent as usize].push(i)
        }
    }
    ensure!(roots.len() == 1, "BVHには単一のルートが必要です");
    let mut out = String::from("HIERARCHY\n");
    let mut order = vec![];
    let mut stack = vec![(roots[0], 0, false)];
    while let Some((i, depth, end)) = stack.pop() {
        let pad = "  ".repeat(depth);
        if end {
            writeln!(out, "{pad}}}")?;
            continue;
        }
        let b = &m.bones[i];
        let offset = reflect(Vec3::from(b.position) - parent_pos(m, b)) * scale;
        let root = depth == 0;
        let t = motion.bones.get(&b.name.text);
        let trans = root || t.is_some_and(|a| a.iter().any(|x| x.1.pos.length_squared() > 1e-12));
        order.push((t, trans));
        writeln!(out,"{pad}{} {}\n{pad}{{\n{pad}  OFFSET {} {} {}\n{pad}  CHANNELS {} Zrotation Xrotation Yrotation",if root{"ROOT"}else{"JOINT"},b.name.text,offset.x,offset.y,offset.z,if trans{"6 Xposition Yposition Zposition"}else{"3"})?;
        stack.push((i, depth, true));
        if children[i].is_empty() {
            writeln!(
                out,
                "{pad}  End Site\n{pad}  {{\n{pad}    OFFSET 0 {} 0\n{pad}  }}",
                scale * 0.5
            )?
        }
        for &k in children[i].iter().rev() {
            stack.push((k, depth + 1, false))
        }
    }
    let end = motion
        .bones
        .values()
        .filter_map(|a| a.last())
        .map(|x| x.0)
        .max()
        .unwrap_or(0);
    ensure!(
        (end as u64 + 1) * order.len() as u64 <= LIMIT as u64,
        excess("BVHフレーム数過大")
    );
    writeln!(
        out,
        "MOTION\nFrames: {}\nFrame Time: 0.03333333333333333",
        end + 1
    )?;
    for f in 0..=end {
        step(f as usize, end as usize)?;
        for (a, tr) in &order {
            let p = a.map_or(
                Pose {
                    pos: Vec3::ZERO,
                    rot: Quat::IDENTITY,
                },
                |a| pose(a, f),
            );
            if *tr {
                let v = reflect(p.pos) * scale;
                write!(out, "{} {} {} ", v.x, v.y, v.z)?;
            }
            let (z, x, y) = mirror(p.rot).to_euler(EulerRot::ZXY);
            write!(
                out,
                "{} {} {} ",
                z.to_degrees(),
                x.to_degrees(),
                y.to_degrees()
            )?;
        }
        out.push('\n')
    }
    tell(Note::BvhWritten);
    Ok(out.into_bytes())
}
struct Parser<'a> {
    words: std::str::SplitWhitespace<'a>,
    joints: Vec<(&'a str, Vec<&'a str>)>,
}
impl<'a> Parser<'a> {
    fn word(&mut self) -> Result<&'a str> {
        self.words.next().context("BVHが途中で終了しました")
    }
    fn expect(&mut self, k: &str) -> Result<()> {
        ensure!(self.word()? == k, "BVH: {k} が必要です");
        Ok(())
    }
    fn num(&mut self) -> Result<f32> {
        let v = self.word()?.parse::<f32>()?;
        ensure!(v.is_finite(), "不正なBVH数値");
        Ok(v)
    }
    fn offset(&mut self) -> Result<()> {
        self.expect("{")?;
        self.expect("OFFSET")?;
        for _ in 0..3 {
            self.num()?;
        }
        Ok(())
    }
    fn joint(&mut self, depth: usize) -> Result<()> {
        ensure!(depth < 256 && self.joints.len() < 65535, "BVH階層過大");
        let name = self.word()?;
        self.offset()?;
        self.expect("CHANNELS")?;
        let n = self.word()?.parse::<usize>()?;
        ensure!((1..=6).contains(&n), "BVHチャンネル数");
        let mut channels = vec![];
        for _ in 0..n {
            let ch = self.word()?;
            ensure!(!channels.contains(&ch), "重複チャンネル");
            channels.push(ch);
        }
        self.joints.push((name, channels));
        loop {
            match self.word()? {
                "JOINT" => self.joint(depth + 1)?,
                "End" => {
                    self.expect("Site")?;
                    self.offset()?;
                    self.expect("}")?
                }
                "}" => break,
                _ => bail!("BVH階層異常"),
            }
        }
        Ok(())
    }
}
pub fn decode(source: &str, s: f32) -> Result<Motion> {
    let mut p = Parser {
        words: source.trim_start_matches('\u{feff}').split_whitespace(),
        joints: vec![],
    };
    p.expect("HIERARCHY")?;
    p.expect("ROOT")?;
    p.joint(0)?;
    p.expect("MOTION")?;
    p.expect("Frames:")?;
    let count = p.word()?.parse::<usize>()?;
    p.expect("Frame")?;
    p.expect("Time:")?;
    // 単精度で読んでから拡張すると、1/30 秒の丸め誤差が曲の終盤で
    // 隣接フレームの混入を招き、未編集のトラックまで再生成される。
    let dt = p.word()?.parse::<f64>()?;
    ensure!(
        dt.is_finite() && dt > 0. && count > 0 && count <= LIMIT / p.joints.len(),
        "BVHサンプル数異常"
    );
    let end = ((count - 1) as f64 * dt * 30.).round();
    ensure!(
        end < LIMIT as f64 / p.joints.len() as f64,
        excess("再サンプリング上限超過")
    );
    let joints = std::mem::take(&mut p.joints);
    let mut data = vec![Vec::with_capacity(count); joints.len()];
    for i in 0..count {
        step(i, count)?;
        for ((_, channels), a) in joints.iter().zip(&mut data) {
            let mut pose = Pose {
                pos: Vec3::ZERO,
                rot: Quat::IDENTITY,
            };
            for ch in channels {
                let v = p.num()?;
                let axis = match ch.as_bytes().first() {
                    Some(b'X') => Vec3::X,
                    Some(b'Y') => Vec3::Y,
                    Some(b'Z') => Vec3::Z,
                    _ => bail!("BVH軸異常"),
                };
                match &ch[1..] {
                    "position" => pose.pos += axis * v / s,
                    "rotation" => pose.rot *= Quat::from_axis_angle(axis, v.to_radians()),
                    _ => bail!("BVHチャンネル異常"),
                }
            }
            a.push(Pose {
                pos: reflect(pose.pos),
                rot: mirror(norm(pose.rot)?),
            });
        }
    }
    ensure!(p.words.next().is_none(), "BVH末尾に余分なデータ");
    let mut out = Motion::default();
    for ((name, _), a) in joints.into_iter().zip(data) {
        check()?;
        let mut track = vec![];
        for f in 0..=end as u32 {
            let t = (f as f64 / (30. * dt)).min((count - 1) as f64);
            let x = a[t as usize];
            let y = a[(t.ceil() as usize).min(count - 1)];
            let u = t.fract() as f32;
            track.push((
                f,
                Pose {
                    pos: x.pos.lerp(y.pos, u),
                    rot: x.rot.slerp(y.rot, u),
                },
            ));
        }
        ensure!(
            out.bones.insert(name.into(), track).is_none(),
            "重複BVHボーン"
        );
    }
    tell(Note::BvhRead);
    Ok(out)
}
