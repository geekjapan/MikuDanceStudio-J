//! How long the pictures take. `cargo test --release -p mds-app --test agent_render -- --ignored
//! --nocapture`, on 4 cores with `taskset -c 0-3`.

use super::models::{project, Shape, DANCER, HEAVY};
use super::{picture, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::Session;
use serde_json::{json, Value};
use std::time::Instant;

fn session(shape: &Shape) -> (Scratch, Session) {
    let scratch = Scratch::new(&["chain8.pmx"]);
    project(&scratch.0, shape);
    let session = scratch.session("dancer.pmm");
    (scratch, session)
}

/// The median of `n` calls in milliseconds after one that is not counted, that one, and the
/// answer.
fn time(session: &mut Session, n: usize, args: Value) -> (f64, f64, Value) {
    let mut times = Vec::new();
    let mut answer = Value::Null;
    for _ in 0..=n {
        let began = Instant::now();
        answer = session.call(Verb::Render, &args);
        times.push(began.elapsed().as_secs_f64() * 1e3);
        assert_eq!(answer["ok"], true, "{answer}");
    }
    let first = times.remove(0);
    times.sort_by(f64::total_cmp);
    (times[n / 2], first, answer)
}

#[test]
#[ignore = "measures the time; run it alone in a release build"]
fn pictures_are_soon_there() {
    let (_dancer, session) = &mut session(&DANCER);
    let (one, first, _) = time(session, 21, json!({ "frames": [0] }));
    println!("4,114 vertices, 1 frame: {one:.1} ms, the first {first:.1} ms");

    let (_heavy, session) = &mut self::session(&HEAVY);
    let frames = [15, 60, 121, 187, 240, 305, 400, 480, 600];
    let (nine, first, answer) = time(session, 5, json!({ "frames": frames }));
    let bytes = picture(&answer).len();
    println!("98,496 vertices, 9 frames: {nine:.0} ms, the first {first:.0} ms, {bytes} bytes");
    let (settled, _, _) = time(session, 5, json!({ "frames": [300], "physics": "settled" }));
    println!("98,496 vertices, 1 settled frame: {settled:.0} ms");

    assert!(one <= 60.0 && nine <= 6000.0 && bytes <= 250_000);
}
