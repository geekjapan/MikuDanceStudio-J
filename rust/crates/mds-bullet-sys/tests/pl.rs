//! 旧版 56cc6c79 Linux x64 の単精度 SDK の C 呼び出し結果を照合する。
use mds_bullet_sys::pl::*;
use std::ptr::null_mut;

#[test]
fn sdk_poses() {
    unsafe {
        let sdk = plNewBulletSdk();
        let w = plCreateDynamicsWorld(sdk);
        let shapes = [
            plNewSphereShape(1.),
            plNewBoxShape(1., 2., 3.),
            plNewCylinderShape(1., 2.),
            plNewCapsuleShape(1., 2.),
            plNewConeShape(1., 2.),
            plNewConvexHullShape(),
            plNewCompoundShape(),
        ];
        assert!(plNewMeshInterface().is_null());
        for [x, y, z] in [[0., 1., 2.], [1., 0., 0.], [0., 0., 1.], [0., 0., 0.]] {
            plAddVertex(shapes[5], x, y, z)
        }
        let mut q = [0.; 4];
        plSetEuler(0.5, -0.25, 0.125, q.as_mut_ptr());
        assert_eq!(
            q.map(f32::to_bits),
            [0xbdd7834f, 0x3e814cd8, 0x3dba0533, 0x3f7521f1]
        );
        plAddChildShape(shapes[6], shapes[0], [1., 2., 3.].as_ptr(), q.as_ptr());
        let bodies = shapes.map(|s| plCreateRigidBody(null_mut(), 1., s));
        for (i, &b) in bodies.iter().enumerate() {
            plSetPosition(b, [10. * i as f32, 2., 3.].as_ptr());
            plSetOrientation(b, q.as_ptr());
            plAddRigidBody(w, b);
        }
        for row in include_str!("fixtures/pl-matrices.txt").lines() {
            let mut expected: Vec<_> = row
                .split_whitespace()
                .map(|w| u32::from_str_radix(w, 16).unwrap())
                .collect();
            plStepSimulation(w, 1. / 60.);
            for (i, &b) in bodies.iter().enumerate() {
                let mut m = [0.; 16];
                plGetOpenGLMatrix(b, m.as_mut_ptr());
                expected[12] = (10. * i as f32).to_bits();
                assert_eq!(m.map(f32::to_bits).as_slice(), expected);
            }
        }
        for (b, s) in bodies.into_iter().zip(shapes) {
            plRemoveRigidBody(w, b);
            plDeleteRigidBody(b);
            plDeleteShape(s);
        }
        plDeleteDynamicsWorld(w);
        plDeletePhysicsSdk(sdk);
    }
}

#[test]
fn nearest_triangles() {
    let pts = [
        [0., 0., 0.],
        [1., 0., 0.],
        [0., 1., 0.],
        [0., 0., 2.],
        [1., 0., 2.],
        [0., 1., 2.],
    ];
    let [a, b, c, d, e, f] = pts.each_ref().map(|p| p.as_ptr());
    let mut out = [0.; 10];
    let p = out.as_mut_ptr();
    unsafe {
        out[9] = plNearestPoints(a, b, c, d, e, f, p, p.add(3), p.add(6)) as f32;
    }
    assert_eq!(
        out.map(f32::to_bits),
        [0, 0x3f000000, 0x3ffffff8, 0, 0x3f000000, 0x35900000, 0, 0, 0xbf800000, 0x3fffffef]
    );
}

#[test]
fn box_floor() {
    unsafe {
        let sdk = plNewBulletSdk();
        let w = plCreateDynamicsWorld(sdk);
        let floor = plNewBoxShape(20., 1., 20.);
        let s = plNewBoxShape(0.5, 1., 1.);
        plSetScaling(s, [2., 1., 1.].as_ptr());
        let ground = plCreateRigidBody(null_mut(), 0., floor);
        let b = plCreateRigidBody(null_mut(), 1., s);
        let mut mat = [0.; 16];
        plGetOpenGLMatrix(b, mat.as_mut_ptr());
        mat[13] = 2.02;
        plSetOpenGLMatrix(b, mat.as_ptr());
        let mut q = [0.; 4];
        plGetOrientation(b, q.as_mut_ptr());
        assert_eq!(q, [0., 0., 0., 1.]);
        plAddRigidBody(w, ground);
        plAddRigidBody(w, b);
        for _ in 0..60 {
            plStepSimulation(w, 1. / 60.);
        }
        let mut p = [0.; 3];
        plGetPosition(b, p.as_mut_ptr());
        assert!((p[1] - 2.).abs() < 0.00001);
        plDeleteDynamicsWorld(w);
        plDeletePhysicsSdk(sdk);
        plDeleteRigidBody(b);
        plDeleteRigidBody(ground);
        plDeleteShape(s);
        plDeleteShape(floor);
    }
}

#[test]
fn floor_contacts() {
    unsafe {
        let sdk = plNewBulletSdk();
        let shapes = [
            plNewSphereShape(1.),
            plNewBoxShape(1., 1., 1.),
            plNewCapsuleShape(0.5, 0.5),
            plNewCylinderShape(1., 1.),
            plNewConeShape(1., 2.),
        ];
        let mut expected = include_str!("fixtures/pl-contacts.txt").lines();
        for s in shapes {
            let w = plCreateDynamicsWorld(sdk);
            let floor = plNewBoxShape(20., 1., 20.);
            let b = plCreateRigidBody(null_mut(), 1., s);
            let ground = plCreateRigidBody(null_mut(), 0., floor);
            let mut p = [0., 2.02, 0.];
            plSetPosition(b, p.as_ptr());
            plAddRigidBody(w, ground);
            plAddRigidBody(w, b);
            let mut hash = 2166136261u32;
            for _ in 0..60 {
                plStepSimulation(w, 1. / 60.);
                plGetPosition(b, p.as_mut_ptr());
                for v in p {
                    hash = (hash ^ v.to_bits()).wrapping_mul(16777619);
                }
            }
            assert!((1.99..2.05).contains(&p[1]));
            let row = expected.next().unwrap();
            // Linux x64 旧版のスカラー演算で採取した参照値。
            if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
                assert_eq!(format!("{hash:08x}"), row);
            }
            plRemoveRigidBody(w, b);
            plRemoveRigidBody(w, ground);
            plDeleteRigidBody(b);
            plDeleteRigidBody(ground);
            plDeleteShape(s);
            plDeleteShape(floor);
            plDeleteDynamicsWorld(w);
        }
        plDeletePhysicsSdk(sdk);
    }
}
