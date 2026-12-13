//! 56cc6c79 の LinearMath と GImpact のプールを x64 で実行した値。
use mds_bullet_core::{
    math::{Basis, Quat, Transform, Vec3},
    util::*,
};
#[test]
fn hashes_and_order() {
    assert_eq!(
        [0, 1, -1, 7, 31, 100002].map(key_hash),
        [0, 0x23744b91, 0x2374039a, 0x07f14a47, 0x4b1177bb, 0x71ca4cb3]
    );
    assert_eq!(
        ["", "Bullet", "あ"].map(|s| string_hash(s.as_bytes())),
        [0x811c9dc5, 0xd5efe099, 0xe2065cb1]
    );
    let mut m = DenseMap::default();
    for i in 0..4 {
        m.insert(i, i);
    }
    assert_eq!(m.insert(3, 7), Some(3));
    assert_eq!(m.remove(&1), Some(1));
    assert_eq!(m.entries(), &[(0, 0), (3, 7), (2, 2)]);
    assert_eq!(m.get(&3), Some(&7));
}
#[test]
fn allocations() {
    let mut p = Pool::new(vec![0u128; 8]);
    let [a, b, _] = [47, 32, 32].map(|n| p.allocate_bytes(n).unwrap());
    assert!(p.free(a));
    assert!(p.free(b));
    assert!(!p.free(b));
    let ids = [16, 32, 16, 16, 16].map(|n| p.allocate_bytes(n).unwrap());
    assert_eq!(ids.map(Block::index), [3, 0, 4, 2, 7]);
    assert_eq!(p.available(), 0);
    assert!(p.allocate(1).is_none());
    assert!(p.get_mut(a).is_none());
    p.get_mut(ids[0]).unwrap()[0] = 99;
    assert_eq!(p.get_mut(ids[0]).unwrap(), [99]);
    let mut s = Stack::new(256);
    let h = s.begin().unwrap();
    s.allocate(16).unwrap();
    let i = s.begin().unwrap();
    let header = 2 * std::mem::size_of::<usize>();
    assert_eq!(s.available(), 240 - 2 * header);
    assert!(!s.end(h));
    assert!(s.end(i));
    assert_eq!(s.available(), 240 - header);
    assert!(s.end(h));
    assert_eq!(s.available(), 256);
    assert!(s.allocate(256).is_none());
}
#[test]
fn relative_pose() {
    let p = Vec3([1., 2., 3.]);
    let q = Vec3([0., -2., 1.]);
    let u = Quat([0., 0., 0., 1.]);
    let r = Quat([0., 0., -0.6, -0.8]);
    let (v, w) = quaternion_velocity([p, q], [u, r], 0.25);
    assert_eq!(v, Vec3([-4., -16., -8.]));
    assert!(w.sub(Vec3([0., 0., 5.148009])).length() < 1e-6);
    let mut state = MotionState::new(
        Transform {
            origin: p,
            ..Transform::IDENTITY
        },
        Transform {
            origin: q,
            basis: Basis::from_rotation(r),
        },
    );
    let t = state.center_of_mass();
    assert!(t.origin.sub(Vec3([4.12, 0.16, 2.])).length() < 1e-6);
    state.update(t);
    assert!(state.graphics.origin.sub(Vec3([2.2, -0.4, 3.])).length() < 1e-6);
}
