//! tests/model_initialization_test.cpp のモデル作成直後の姿勢、追跡履歴、未記録状態。
use mds_kinect::Capture;

#[test]
fn a_new_model_starts_with_identity_rotations_and_no_joint_samples() {
    let capture = Capture::default();
    let pose = &capture.pose;
    let rotations = [
        pose.upper_body,
        pose.neck,
        pose.left_arm,
        pose.left_wrist,
        pose.left_elbow,
        pose.right_arm,
        pose.right_wrist,
        pose.right_elbow,
        pose.lower_body,
        pose.left_leg,
        pose.left_knee,
        pose.left_foot,
        pose.right_leg,
        pose.right_knee,
        pose.right_foot,
        pose.left_shoulder,
        pose.right_shoulder,
    ];
    assert_eq!(rotations, [[0.0, 0.0, 0.0, 1.0]; 17]);
    assert_eq!(capture.joints.0, [[0.0, -999.0, 0.0]; 23]);
    assert_eq!(capture.history.0.len(), 23);
    for history in &capture.history.0 {
        assert_eq!(history.len(), 3 * 30);
        for sample in history.chunks_exact(3) {
            assert_eq!(sample, [0.0, -999.0, 0.0]);
        }
    }
    assert!(capture.trace().is_empty());
}
