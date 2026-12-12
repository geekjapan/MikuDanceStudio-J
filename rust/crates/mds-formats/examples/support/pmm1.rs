use mds_formats::key_pool::{Key, KeyPool};
use mds_formats::pmm::{Pmm, Tail};
use std::io::Write as _;

fn f(v: f32) -> String {
    format!(" {:08x}", v.to_bits())
}

fn fs(v: &[f32]) -> String {
    v.iter().map(|&x| f(x)).collect()
}

fn ns<T: std::fmt::Display>(v: &[T]) -> String {
    v.iter().map(|x| format!(" {x}")).collect()
}

fn string_field(out: &mut Vec<u8>, raw: &[u8]) {
    let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
    // The old report prints the bytes up to NUL, including invalid Shift-JIS.
    out.extend_from_slice(b" s:");
    out.extend_from_slice(&raw[..end]);
}

fn track<K: Key>(
    out: &mut Vec<u8>,
    heads: &str,
    rows: &str,
    pool: &KeyPool<K>,
    row: impl Fn(&K) -> String,
) {
    let n = pool.heads().len();
    writeln!(out, "{heads} {n} {}", pool.records().len()).unwrap();
    let all = pool
        .heads()
        .iter()
        .enumerate()
        .map(|(i, k)| (i as u32, k))
        .chain(pool.records().iter().map(|(i, k)| (*i, k)));
    for (i, k) in all {
        writeln!(
            out,
            "{rows} {i} {} {} {}{}",
            k.frame(),
            k.previous(),
            k.next(),
            row(k)
        )
        .unwrap();
    }
}

/// The text that `tools/pmm1_check/dump.cpp` prints for the same scene.
pub fn render(p: &Pmm) -> Vec<u8> {
    let mut o = Vec::new();
    let st = &p.settings;
    writeln!(
        o,
        "settings {} {} {}{}{}",
        st.render_width,
        st.render_height,
        st.panel_width,
        f(st.camera_fov),
        ns(&st.options)
    )
    .unwrap();
    writeln!(
        o,
        "selected {} models {}",
        p.selected_model_slot,
        p.models.len()
    )
    .unwrap();
    for m in &p.models {
        let l = &m.selection;
        writeln!(
            o,
            "model {} bones {} morphs {} ik {}",
            m.slot,
            m.bone_names.len(),
            m.morph_names.len(),
            m.ik_bones.len()
        )
        .unwrap();
        writeln!(
            o,
            "sel {} {} {}{} {} {}",
            l.combo_index,
            l.load_complete,
            l.selected_bone,
            ns(&l.selected_morphs),
            l.bone_list_pos,
            l.max_frame
        )
        .unwrap();
        writeln!(o, "groups{}", ns(&l.group_flags)).unwrap();
        writeln!(
            o,
            "flags {}{} {} {}",
            m.post_load,
            f(m.edge_scale),
            m.toon,
            m.display_order
        )
        .unwrap();
        track(&mut o, "bonekeys", "bk", &m.bone_keys, |k| {
            format!(
                "{}{}{} {}",
                ns(&k.interpolation),
                fs(&k.position),
                fs(&k.rotation),
                k.allocated
            )
        });
        track(&mut o, "morphkeys", "mk", &m.morph_keys, |k| {
            format!("{} {}", f(k.value), k.allocated)
        });
        track(&mut o, "displaykeys", "dk", &m.display_keys, |k| {
            format!(" {}{} {}", k.visible, ns(&k.ik_enabled), k.allocated)
        });
        for (i, b) in m.bone_pose.iter().enumerate() {
            writeln!(
                o,
                "bp {i}{}{} {} {}",
                fs(&b.translation),
                fs(&b.rotation),
                b.flags[1],
                b.flags[2]
            )
            .unwrap();
        }
        for (i, v) in m.morph_pose.iter().enumerate() {
            writeln!(o, "mp {i}{}", f(*v)).unwrap();
        }
        for (i, v) in m.ik_pose.iter().enumerate() {
            writeln!(o, "ip {i} {v}").unwrap();
        }
    }
    track(&mut o, "camerakeys", "ck", &p.camera, |k| {
        let curve: Vec<u8> = k.interpolation.iter().flatten().copied().collect();
        format!(
            "{}{}{} {} {}{} {} {} {}",
            f(k.distance),
            fs(&k.eye),
            fs(&k.target),
            k.parent_model,
            k.parent_bone,
            ns(&curve),
            k.perspective,
            k.fov,
            k.selected
        )
    });
    writeln!(
        o,
        "camerastate{} {}",
        fs(&p.camera_state),
        p.camera_perspective
    )
    .unwrap();
    track(&mut o, "lightkeys", "lk", &p.light, |k| {
        format!("{}{} {}", fs(&k.color), fs(&k.direction), k.selected)
    });
    writeln!(o, "lightstate{}", fs(&p.light_state)).unwrap();
    writeln!(
        o,
        "accessories selected {} scroll {} count {}",
        p.selected_accessory_slot,
        p.display_list_scroll,
        p.accessories.len()
    )
    .unwrap();
    for a in &p.accessories {
        write!(o, "acc {}", a.slot).unwrap();
        string_field(&mut o, &a.list_name.raw);
        string_field(&mut o, &a.name.raw);
        string_field(&mut o, &a.path.raw);
        writeln!(o, " {}", a.order).unwrap();
        track(&mut o, "accessorykeys", "ak", &a.keys, |k| {
            format!(
                " {} {} {}{}{}{} {} {}",
                k.opacity_visible,
                k.parent_model,
                k.parent_bone,
                fs(&k.position),
                fs(&k.rotation),
                f(k.scale),
                k.shadow,
                k.selected
            )
        });
        let t = &a.state;
        writeln!(
            o,
            "accstate {} {} {}{}{}{} {} {}",
            t.opacity_visible,
            t.parent_model,
            t.parent_bone,
            fs(&t.rotation),
            f(t.scale),
            fs(&t.position),
            t.shadow,
            t.additive
        )
        .unwrap();
    }
    let t = &p.timeline;
    writeln!(
        o,
        "timeline {} {} {} {} {} {} {} {} {} {}",
        t.current_frame,
        t.start_frame,
        t.last_registered_frame,
        t.edit_mode,
        t.camera_reference_mode,
        t.playback_loop,
        t.return_to_start,
        t.start_at_current,
        t.play_start_frame,
        t.play_stop_frame
    )
    .unwrap();
    write!(o, "wave {}", p.wave.enabled).unwrap();
    string_field(&mut o, &p.wave.path.raw);
    o.push(b'\n');
    for (tag, b) in [("avi", &p.avi), ("picture", &p.picture)] {
        write!(o, "{tag} {} {}{}", b.offset[0], b.offset[1], f(b.scale)).unwrap();
        string_field(&mut o, &b.path.raw);
        writeln!(o, " {}", b.enabled).unwrap();
    }
    let v = &p.view;
    writeln!(
        o,
        "view {} {} {}{} {}",
        v.fps_overlay,
        v.ground_grid,
        v.ground_shadow,
        f(v.fps_limit),
        v.capture_mode
    )
    .unwrap();
    let h = &p.physics;
    writeln!(
        o,
        "physics {}{} {} {}{} {}{} {}",
        h.accessory_render_order,
        f(h.projected_shadow_ambient),
        h.projected_shadow_blend,
        h.playback_mode,
        f(h.gravity_magnitude),
        h.gravity_noise,
        fs(&h.gravity_direction),
        h.gravity_noise_enabled
    )
    .unwrap();
    writeln!(
        o,
        "selfshadow {}{}",
        p.self_shadow_mode,
        f(p.physics_interval)
    )
    .unwrap();
    track(&mut o, "selfshadowkeys", "sk", &p.self_shadow, |k| {
        format!(" {}{} {}", k.mode, f(k.distance), k.selected)
    });
    let a = &p.appearance;
    writeln!(
        o,
        "appearance{} {} {} {}{} {} {} {} {}",
        ns(&a.outline_color),
        a.black_background,
        a.camera_parent_model,
        a.camera_parent_bone,
        fs(&a.camera_attachment_basis),
        a.follow_camera,
        a.suppress_camera_transform,
        a.floor_visible,
        a.max_frame
    )
    .unwrap();
    o.extend_from_slice(b"registrations");
    if let Tail::Registrations(rs) = &p.tail {
        for r in rs {
            write!(o, " {}:{}", r.slot, r.selection).unwrap();
        }
    }
    o.push(b'\n');
    o
}
