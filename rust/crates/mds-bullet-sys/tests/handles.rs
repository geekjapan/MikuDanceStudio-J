use mds_bullet_sys::*;
use std::ptr::{null, null_mut};

#[test]
fn c_handles_survive_growth_and_reject_foreign_worlds() {
    unsafe {
        let world = mds_bt_world_create();
        let other = mds_bt_world_create();
        assert!(!world.is_null() && !other.is_null());
        let mut desc = mds_bt_body_desc {
            shape_kind: MDS_BT_SHAPE_SPHERE,
            shape_params: [0.5, 0.0, 0.0, 0.0],
            mass: 1.0,
            linear_damping: 0.0,
            angular_damping: 0.0,
            restitution: 0.0,
            friction: 0.5,
            has_filter: 0,
            collision_group: 0,
            collision_mask: 0,
            kinematic: 0,
            position: [1.0, 2.0, 3.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
        };
        let mut body = null_mut();
        assert_eq!(mds_bt_body_create(world, &desc, &mut body), MDS_BT_OK);
        let mut extra = null_mut();
        for i in 0..128 {
            desc.position[1] = 5.0 + 2.0 * i as f32;
            assert_eq!(mds_bt_body_create(world, &desc, &mut extra), MDS_BT_OK);
        }
        let (mut pos, mut rot) = ([0.0; 3], [0.0; 4]);
        assert_eq!(
            mds_bt_body_get_transform(other, body, pos.as_mut_ptr(), rot.as_mut_ptr()),
            MDS_BT_ERR_NULL
        );
        assert_eq!(
            mds_bt_body_get_transform(world, body, pos.as_mut_ptr(), rot.as_mut_ptr()),
            MDS_BT_OK
        );
        assert_eq!(pos, [1.0, 2.0, 3.0]);
        assert_eq!(rot, desc.rotation);
        desc.shape_params[3] = f32::NAN;
        assert_eq!(
            mds_bt_body_create(world, &desc, &mut extra),
            MDS_BT_ERR_INVALID
        );
        assert!(extra.is_null());
        assert_eq!(
            mds_bt_world_step(world, 0.0, -1, 1.0, null_mut()),
            MDS_BT_ERR_INVALID
        );
        assert_eq!(mds_bt_world_step(world, 0.0, 0, 1.0, null_mut()), MDS_BT_OK);
        assert_eq!(mds_bt_world_state_hash(world, null_mut()), MDS_BT_ERR_NULL);
        assert_eq!(mds_bt_live_counts(null_mut()), MDS_BT_ERR_NULL);
        mds_bt_world_destroy(null_mut());
        mds_bt_world_destroy(world);
        mds_bt_world_destroy(other);
    }
}

#[test]
fn mmd_stop_preserves_basis_and_the_world_accepts_signed_clock_inputs() {
    unsafe {
        let world = mds_mmd_world_create();
        assert!(!world.is_null());
        for (dt, limit, fixed) in [
            (0.03125, -1, 0.015625),
            (0.0, -2, 0.015625),
            (-0.03125, 0, 1.0),
            (0.125, 2, -0.03125),
        ] {
            assert_eq!(mds_mmd_world_step(world, dt, limit, fixed), MDS_BT_OK);
        }
        let mut body = null_mut();
        let pos = [0.0; 3];
        let rot = [0.0, 0.0, 0.0, 1.0];
        assert_eq!(
            mds_mmd_body_create(
                world,
                0,
                0.5,
                0.0,
                0.0,
                pos.as_ptr(),
                rot.as_ptr(),
                1,
                1.0,
                0.0,
                0.0,
                0.0,
                0.5,
                1,
                -1,
                &mut body
            ),
            MDS_BT_OK
        );
        let mut matrix = [
            0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 2.0, 3.0, 1.0,
        ];
        assert_eq!(mds_mmd_body_reseat(body, matrix.as_ptr()), MDS_BT_OK);
        assert_eq!(mds_mmd_body_stop_at(body, null()), MDS_BT_ERR_NULL);
        assert_eq!(mds_mmd_body_stop_at(body, pos.as_ptr()), MDS_BT_OK);
        let mut out = [0.0; 16];
        assert_eq!(mds_mmd_body_matrix(body, out.as_mut_ptr()), MDS_BT_OK);
        matrix[12..15].copy_from_slice(&pos);
        assert_eq!(out, matrix);
        assert_eq!(
            mds_mmd_body_matrix(null(), out.as_mut_ptr()),
            MDS_BT_ERR_NULL
        );
        assert_eq!(
            mds_mmd_body_pose(body, null_mut(), null_mut()),
            MDS_BT_ERR_NULL
        );
        mds_mmd_world_destroy(null_mut());
        mds_mmd_world_destroy(world);
    }
}
