//! The pictures of the agent interface: `render`, the `preview` of an edit and `image.save`.
//!
//! They need a GPU, Lavapipe for one, and the vkd3d-shader library. Without them they fail: a host
//! that cannot draw has not shown anything.

mod bench;
mod limits;
mod locate;
mod models;
mod pixels;
mod video;

use mds_agent::rpc::Verb;
use mds_app::agent::{Grants, Session};
use mds_app::editor::Editor;
use mds_formats::path::Access;
use mds_render::Image;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// A folder of its own with copies of `files` of `tests/fixtures/rust`, removed at the end.
struct Scratch(PathBuf);

impl Scratch {
    fn new(files: &[&str]) -> Scratch {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("mds-agent-render-{}-{number}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let dir = dir.canonicalize().unwrap();
        for file in files {
            let to = dir.join(Path::new(file).file_name().unwrap());
            std::fs::copy(fixtures().join(file), to).unwrap();
        }
        Scratch(dir)
    }

    fn at(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn session(&self, project: &str) -> Session {
        let within = || Access::within([&self.0]).unwrap();
        let grants = Grants {
            read: within(),
            write: within(),
            overwrite: false,
        };
        Session::open(Some(&self.at(project)), grants)
    }

    /// A session on `editor`, with what was done in it and is in no file.
    fn over(&self, editor: Editor) -> Session {
        Session::over(editor, Access::default())
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust")
}

fn ok(session: &mut Session, verb: Verb, args: Value) -> Value {
    let answer = session.call(verb, &args);
    assert_eq!(answer["ok"], true, "{verb:?} {args}: {answer}");
    answer
}

fn refused(session: &mut Session, verb: Verb, args: Value) -> (String, String) {
    let answer = session.call(verb, &args);
    let error = &answer["errors"][0];
    let text = |key: &str| error[key].as_str().unwrap_or_default().to_owned();
    assert_eq!(answer["ok"], false, "{answer}");
    (text("code"), text("at"))
}

/// The JPEG of an answer.
fn picture(answer: &Value) -> Vec<u8> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    assert_eq!(answer["images"].as_array().map(Vec::len), Some(1));
    assert_eq!(answer["images"][0]["mime_type"], "image/jpeg");
    let data = answer["images"][0]["data"].as_str().unwrap();
    STANDARD.decode(data).unwrap()
}

fn decode(bytes: &[u8]) -> Image {
    Image::decode(bytes).unwrap()
}

/// How many pixels are not the same.
fn differing(a: &[u8], b: &[u8]) -> usize {
    assert_eq!(a.len(), b.len());
    let pairs = a.chunks_exact(4).zip(b.chunks_exact(4));
    pairs.filter(|(a, b)| a != b).count()
}

/// The pixels that `image.save` writes with `args`, and its result.
fn saved(session: &mut Session, dir: &Scratch, args: Value) -> (Vec<u8>, Value) {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let path = dir.at(&format!("s{}.bmp", NEXT.fetch_add(1, Ordering::Relaxed)));
    let mut op = json!({ "op": "image.save", "path": path });
    op.as_object_mut()
        .unwrap()
        .extend(args.as_object().unwrap().clone());
    let answer = ok(session, Verb::Export, json!({ "ops": [op] }));
    // On a busy machine it can be a job.
    let answer = session.finish(answer);
    assert_eq!(answer["ok"], true, "{answer}");
    let bytes = std::fs::read(path).unwrap();
    (decode(&bytes).rgba, answer["results"][0].clone())
}
