//! 実機や DLL がない環境で、通常のキャプチャ経路に骨格を供給する。

use crate::joints::JOINT_COUNT;
use crate::{Sensor, Version};

/// OpenNI の ID 順（内部の TrackedJoint 順とは異なる）。単位は mm。
pub type Sample = [[f32; 3]; JOINT_COUNT];

/// 追跡の問い合わせごとに1サンプル進め、同じパス内の全関節を固定する。
pub struct VirtualSensor {
    frames: Box<dyn Iterator<Item = Option<Sample>> + Send>,
    current: Option<Sample>,
    ended: bool,
}

impl VirtualSensor {
    /// None は追跡喪失。個々の関節の欠測には joints::LOST を y に指定する。
    pub fn replay(frames: impl Iterator<Item = Option<Sample>> + Send + 'static) -> Self {
        Self {
            frames: Box::new(frames.fuse()),
            current: None,
            ended: false,
        }
    }

    /// 120サンプル周期で左右に移動し、右腕を振る。入力を毎回同じ位置から始める。
    pub fn demo() -> Self {
        Self::replay((0..120).cycle().map(|i| Some(standing(i))))
    }
}

impl Sensor for VirtualSensor {
    fn version(&self) -> Version {
        Version::V150
    }

    fn is_tracking(&mut self) -> bool {
        let next = self.frames.next();
        self.ended = next.is_none();
        self.current = next.flatten();
        self.current.is_some()
    }

    /// 終端は、続きのある追跡喪失と区別する。最後のサンプルの次の問い合わせで分かる。
    fn ended(&self) -> bool {
        self.ended
    }

    fn joint(&mut self, id: i32, slot: &mut [f32; 3]) {
        if let Some(p) = self.current.as_ref().and_then(|s| s.get(id as usize)) {
            *slot = *p;
        }
    }

    // 深度画像は生成しない。プレビューには取得した関節を使う。
    fn draw_depth_map(&mut self, _: bool) {}
    fn stop(self: Box<Self>) {}
}

fn standing(i: u32) -> Sample {
    let t = std::f32::consts::TAU * i as f32 / 120.0;
    let x = 180.0 * t.sin();
    let lean = 50.0 * (2.0 * t).sin();
    let swing = (3.0 * t).sin() * 0.6;
    let wrist = |length: f32| {
        [
            -420.0 + length * swing.sin(),
            1450.0 + length * swing.cos(),
            -60.0,
        ]
    };
    let mut pose = [
        [0., 900., 0.],
        [lean, 1350., 0.],
        [lean, 1520., 0.], // 中心・首・頭
        [-200., 1320., 0.],
        [-420., 1450., -60.],
        wrist(240.),
        [200., 1320., 0.],
        [320., 1080., -20.],
        [380., 830., -100.],
        [-100., 880., 0.],
        [-110., 460., -10.],
        [-110., 10., 0.],
        [100., 880., 0.],
        [110., 460., -10.],
        [110., 10., 0.],
        [lean * 0.5, 1050., 0.],
        wrist(320.),
        [390., 750., -120.],
        [-110., -40., 120.],
        [110., -40., 120.],
        [-100., 1340., 0.],
        [100., 1340., 0.],
        [lean, 1520., -100.],
    ];
    for p in &mut pose {
        p[0] += x;
    }
    pose
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::joints::{capture, Joints, TrackedJoint, LOST};

    #[test]
    fn all_standard_rotations_stay_finite_through_smoothing_and_wraparound() {
        use crate::pose::init_standard_pose;

        for fps in [0, 30, 60, 300] {
            let mut sensor = VirtualSensor::demo();
            let mut capture = crate::Capture::new(15);
            for frame in 0..240 {
                assert!(sensor.is_tracking());
                capture.sample(fps, |id, slot| sensor.joint(id, slot));
                let p = &mut capture.pose;
                init_standard_pose(p, &mut capture.calibration, &capture.joints, false);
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
                    let norm_sq = q.iter().map(|v| v * v).sum::<f32>();
                    assert!(
                        (norm_sq - 1.).abs() < 0.001,
                        "fps={fps} frame={frame} q={q:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn demo_has_full_cycles_with_stable_joint_reads() {
        let mut sensor = VirtualSensor::demo();
        let mut pose = Joints::default();
        for i in 0..=120 {
            assert!(sensor.is_tracking());
            capture(&mut pose, 15, |id, slot| sensor.joint(id, slot));
            assert!(pose
                .0
                .iter()
                .all(|p| p[1] != LOST && p.iter().all(|v| v.is_finite())));
            let mut center = [0.; 3];
            sensor.joint(0, &mut center);
            assert_eq!(pose[TrackedJoint::Center], center);
            match i {
                0 | 120 => assert_eq!(center, [0., 900., 0.]),
                30 => assert_eq!(center[0], 180.),
                90 => assert_eq!(center[0], -180.),
                _ => {}
            }
        }
    }

    #[test]
    fn missing_joint_tracking_loss_recovery_and_end_are_distinct() {
        let mut frame = standing(0);
        frame[5][1] = LOST;
        let mut sensor = VirtualSensor::replay([Some(frame), None, Some(standing(30))].into_iter());
        assert!(sensor.is_tracking());
        let mut slot = [0.; 3];
        sensor.joint(5, &mut slot);
        assert_eq!(slot[1], LOST);
        assert!(!sensor.is_tracking());
        assert!(!sensor.ended());
        sensor.joint(0, &mut slot);
        assert_eq!(slot[1], LOST);
        assert!(sensor.is_tracking());
        sensor.joint(0, &mut slot);
        assert_eq!(slot[0], 180.);
        assert!(!sensor.ended());
        assert!(!sensor.is_tracking());
        assert!(!sensor.is_tracking());
        assert!(sensor.ended());
    }
}
