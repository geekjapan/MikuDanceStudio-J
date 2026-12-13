//! 旧版 56cc6c79 の描画順と再帰呼び出しの集計を照合する。
use mds_bullet_core::{
    dbvt::Aabb,
    diagnostics::*,
    math::{Transform, Vec3},
};
#[derive(Default)]
struct Lines(Vec<f32>);
impl DebugDraw for Lines {
    fn line(&mut self, a: Vec3, b: Vec3, color: Vec3) {
        for v in [a, b, color] {
            self.0.extend(v.0);
        }
    }
}
#[test]
fn lines() {
    let [a, b, color, center, up, axis] = [
        [-1., -2., -3.],
        [2., 4., 8.],
        [1., 0., 1.],
        [1., 2., 3.],
        [0., 1., 0.],
        [1., 0., 0.],
    ]
    .map(Vec3);
    let t = Transform {
        origin: center,
        ..Transform::IDENTITY
    };
    let bounds = Aabb { min: a, max: b };
    let mut d = Lines::default();
    d.triangle([a, b, center], color);
    d.oriented_box(bounds, t, color);
    d.aabb(bounds, color);
    d.axes(t, 2.);
    let mut f = ArcFrame {
        center,
        up,
        axis,
        color,
        step_degrees: 30.,
    };
    d.arc(&f, [1., 2.], [-0.5, 2.], true);
    f.step_degrees = 45.;
    d.sphere_patch(&f, 2., [-2., 2.], [2., -2.]);
    f.step_degrees = 30.;
    d.sphere_patch(&f, 2., [-0.4, 0.6], [-0.5, 0.7]);
    let expected: Vec<f32> = include_str!("fixtures/debug-lines.txt")
        .split_whitespace()
        .map(|s| s.parse().unwrap())
        .collect();
    assert_eq!(d.0.len(), expected.len());
    for (i, (a, b)) in d.0.into_iter().zip(expected).enumerate() {
        assert!((a - b).abs() <= 1e-6, "{i} {a} {b}");
    }
}
#[test]
fn recursive_calls() {
    let mut p = Profiler::default();
    let s = "step";
    p.start(s);
    p.start(s);
    assert!(p.stop());
    assert!(p.stop());
    p.start("body");
    p.stop();
    p.frames += 1;
    assert_eq!(
        p.children(0)
            .map(|(_, n)| (n.name, n.calls))
            .collect::<Vec<_>>(),
        [("body", 1), ("step", 2)]
    );
    p.reset();
    assert_eq!(p.frames, 0);
    assert!(p.children(0).all(|(_, n)| n.calls == 0));
    assert!(!p.stop());
}
