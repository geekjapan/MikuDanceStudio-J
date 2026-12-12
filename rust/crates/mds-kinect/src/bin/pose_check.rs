use mds_kinect::joints::JOINT_COUNT;
use mds_kinect::{names, Bone, Capture, IkChain, SetupOptions};
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;

fn bone_name(key: &str) -> Option<&'static [u8]> {
    Some(match key {
        "center" => names::CENTER,
        "upper" => names::UPPER_BODY,
        "neck" => names::NECK,
        "larm" => names::LEFT_ARM,
        "lelbow" => names::LEFT_ELBOW,
        "rarm" => names::RIGHT_ARM,
        "relbow" => names::RIGHT_ELBOW,
        "lower" => names::LOWER_BODY,
        "lleg" => names::LEFT_LEG,
        "rleg" => names::RIGHT_LEG,
        "lknee" => names::LEFT_KNEE,
        "rknee" => names::RIGHT_KNEE,
        "lik" => names::LEFT_LEG_IK,
        "rik" => names::RIGHT_LEG_IK,
        "lshoulder" => names::LEFT_SHOULDER,
        "rshoulder" => names::RIGHT_SHOULDER,
        "lankle" => names::LEFT_ANKLE,
        "other" => b"other\0",
        _ => return None,
    })
}

fn float(word: &str) -> Option<f32> {
    u32::from_str_radix(word, 16).ok().map(f32::from_bits)
}

fn flag(word: &str) -> Option<bool> {
    match word {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}

#[derive(Default)]
struct Frame {
    record: bool,
    joints: [[f32; 3]; JOINT_COUNT],
}

struct Case<'a> {
    name: &'a str,
    version: u8,
    fps: i32,
    mirror: bool,
    lost: bool,
    bones: Vec<Bone>,
    ik: Vec<(&'static [u8], bool)>,
    frames: Vec<Frame>,
}

impl Case<'_> {
    fn read_row(&mut self, row: &[&str]) -> Option<()> {
        match row {
            ["config", version, fps, mirror, lost] => {
                self.version = version.parse().ok()?;
                self.fps = fps.parse().ok()?;
                self.mirror = flag(mirror)?;
                self.lost = flag(lost)?;
            }
            ["bone", key, bind_y, x, y, z, qx, qy, qz, qw] => {
                let standard = bone_name(key)?;
                let mut name = [0; 20];
                name[..standard.len()].copy_from_slice(standard);
                self.bones.push(Bone {
                    name,
                    bind_y: float(bind_y)?,
                    translation: [float(x)?, float(y)?, float(z)?],
                    rotation: [float(qx)?, float(qy)?, float(qz)?, float(qw)?],
                });
            }
            ["ik", key, enabled] => self.ik.push((bone_name(key)?, flag(enabled)?)),
            ["frame", record] => self.frames.push(Frame {
                record: flag(record)?,
                ..Frame::default()
            }),
            ["j", id, x, y, z] => {
                let id = id.parse::<usize>().ok()?;
                *self.frames.last_mut()?.joints.get_mut(id)? = [float(x)?, float(y)?, float(z)?];
            }
            _ => return None,
        }
        Some(())
    }
}

fn parse(text: &str) -> Result<Vec<Case<'_>>, usize> {
    let mut cases = Vec::new();
    let mut current = None;
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let row: Vec<_> = line.split_ascii_whitespace().collect();
        match row.as_slice() {
            ["case", name] if current.is_none() => {
                current = Some(Case {
                    name,
                    version: 15,
                    fps: 30,
                    mirror: true,
                    lost: false,
                    bones: Vec::new(),
                    ik: Vec::new(),
                    frames: Vec::new(),
                });
            }
            ["end"] => cases.push(current.take().ok_or(i + 1)?),
            _ => current
                .as_mut()
                .and_then(|c| c.read_row(&row))
                .ok_or(i + 1)?,
        }
    }
    if current.is_some() {
        return Err(text.lines().count() + 1);
    }
    Ok(cases)
}

fn words(out: &mut impl Write, values: &[f32]) -> io::Result<()> {
    for f in values {
        write!(out, " {:08x}", f.to_bits())?;
    }
    Ok(())
}

fn run(mut case: Case<'_>, out: &mut impl Write) -> io::Result<()> {
    let ik: Vec<_> = case
        .ik
        .into_iter()
        .map(|(key, enabled)| IkChain {
            bone: case
                .bones
                .iter()
                .rposition(|b| names::matches(&b.name, key))
                .unwrap_or(0),
            enabled,
        })
        .collect();
    let mut capture = Capture::new(case.version);
    writeln!(out, "case {}", case.name)?;
    for (index, frame) in case.frames.into_iter().enumerate() {
        capture.sample(case.fps, |id, slot| *slot = frame.joints[id as usize]);
        let options = SetupOptions {
            record: frame.record,
            mirror: case.mirror,
            lost_bone: case.lost,
        };
        let ended = capture.standard_pose_setup(options, &mut case.bones, &ik);
        writeln!(out, "frame {index} ended {}", u8::from(ended))?;
        write!(out, "joints")?;
        words(out, capture.joints.0.as_flattened())?;
        write!(out, "\npose")?;
        let p = &capture.pose;
        for q in [
            p.upper_body,
            p.neck,
            p.left_arm,
            p.left_wrist,
            p.left_elbow,
            p.right_arm,
            p.right_wrist,
            p.right_elbow,
            p.lower_body,
            p.left_leg,
            p.left_knee,
            p.left_foot,
            p.right_leg,
            p.right_knee,
            p.right_foot,
            p.left_shoulder,
            p.right_shoulder,
        ] {
            words(out, &q)?;
        }
        let c = &capture.calibration;
        write!(out, "\ncal")?;
        words(
            out,
            &[c.leg_length, c.scale, c.ankle_offset, c.leg_ik_x_offset],
        )?;
        writeln!(out)?;
        for (i, b) in case.bones.iter().enumerate() {
            write!(out, "b {i}")?;
            words(out, &b.translation)?;
            words(out, &b.rotation)?;
            writeln!(out)?;
        }
        let trace = capture.trace();
        writeln!(out, "trace {}", trace.len())?;
        if let Some(last) = trace.last().filter(|_| capture.is_recording()) {
            write!(out, "t")?;
            words(out, last)?;
            writeln!(out)?;
        }
    }
    writeln!(out, "end")
}

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let (Some(file), None) = (args.next(), args.next()) else {
        eprintln!("usage: pose_check <case file>");
        return ExitCode::from(2);
    };
    let path = Path::new(&file);
    let Ok(text) = std::fs::read_to_string(path) else {
        eprintln!("cannot open {}", path.display());
        return ExitCode::from(2);
    };
    let cases = match parse(&text) {
        Ok(cases) => cases,
        Err(line) => {
            eprintln!("{}:{line}: invalid case file", path.display());
            return ExitCode::from(2);
        }
    };
    let mut out = BufWriter::new(io::stdout().lock());
    if let Err(e) = cases
        .into_iter()
        .try_for_each(|case| run(case, &mut out))
        .and_then(|()| out.flush())
    {
        eprintln!("pose_check: {e}");
        return ExitCode::from(7);
    }
    ExitCode::SUCCESS
}
