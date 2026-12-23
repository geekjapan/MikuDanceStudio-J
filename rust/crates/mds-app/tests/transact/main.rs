//! [`Editor::transact`]: the edits of an agent beside a person who works in the same scene.
//!
//! * [`parity`]: every key operation leaves the content that the same operation of the window
//!   leaves, and leaves the person alone.
//! * [`rollback`]: a failure anywhere leaves everything as it was.
//! * [`window`]: an edit between two passes of the window, and the one step to undo it.
//! * [`physics`]: the hair of the models an edit does not touch, and of those it does.
//! * [`objects`]: models, accessories and media that come, go and take the place of another.
//! * [`shown`]: what an edit leaves on screen without a key, and who is in its way there.
//! * [`orders`]: what the person and the agents do between such an edit and the way back.
//! * [`random`]: many orders of all of that.
//! * [`rings`]: what the person can still undo and redo after the way back.
//! * [`turning`]: an agent that steps through the undo ring of the person, and the way back.
//! * [`revision`]: who changed what since an agent last looked, and the way back.
//! * [`counting`]: no command of the window changes the content uncounted.

use mds_app::editor::Editor;
use mds_app::transact::{Refused, Tx};
use mds_doc::retarget::Edit;
use mds_doc::Command;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

mod counting;
mod objects;
mod orders;
mod parity;
mod physics;
mod random;
mod revision;
mod rings;
mod rollback;
mod scene;
mod shown;
mod turning;
mod window;

const TURN: [f32; 4] = [0.0, 0.38268343, 0.0, 0.9238795];

/// Copies of the fixtures in a folder of their own, with one model that they lack: `lip4.pmx`,
/// `morph4.pmx` with every morph on the lip panel.
fn files() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
        let dir = std::env::temp_dir().join(format!("mds-transact-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for file in [
            "swing600.pmm",
            "swing600.vmd",
            "pose.vpd",
            "chain8.pmx",
            "chain8.pmd",
            "chain8_ik.pmx",
            "morph4.pmx",
            "accessory/cube.x",
        ] {
            let to = dir.join(Path::new(file).file_name().unwrap());
            std::fs::copy(from.join(file), to).unwrap();
        }
        let read = std::fs::read(dir.join("morph4.pmx")).unwrap();
        let mut lips = mds_formats::pmx::Pmx::read(&read).unwrap();
        for m in &mut lips.morphs {
            m.kind = 3;
            m.offsets = mds_formats::pmx::Offsets::Uv(Vec::new());
        }
        std::fs::write(dir.join("lip4.pmx"), lips.write().unwrap()).unwrap();
        dir
    })
}

fn read(file: &str) -> Vec<u8> {
    std::fs::read(files().join(file)).unwrap()
}

trait Agent {
    /// An edit of an agent that has just come.
    fn edit<R>(&mut self, steps: impl FnOnce(&mut Tx) -> Result<R, String>) -> Result<R, Refused>;
}

impl Agent for Editor {
    fn edit<R>(&mut self, steps: impl FnOnce(&mut Tx) -> Result<R, String>) -> Result<R, Refused> {
        let mut agent = self.connect();
        self.transact(&mut agent, steps)
    }
}

/// Runs commands of the person at the window.
fn apply(e: &mut Editor, commands: impl IntoIterator<Item = Command>) {
    for c in commands {
        let name = format!("{c:.0?}");
        e.apply(c).unwrap_or_else(|err| panic!("{name:.60}: {err}"));
    }
}

/// Runs commands of an agent.
fn run(tx: &mut Tx, commands: impl IntoIterator<Item = Command>) -> Result<(), String> {
    for c in commands {
        tx.apply(Edit::new(c).map_err(|e| e.to_string())?)?;
    }
    Ok(())
}

/// The commands that register `bone` at `translation`.
fn key(bone: u32, translation: [f32; 3]) -> [Command; 3] {
    [
        Command::SelectBones(vec![bone]),
        Command::SetBonePose {
            bone,
            translation,
            rotation: TURN,
        },
        Command::RegisterBoneKeys,
    ]
}

/// Where the bones of all models are on screen, the physics included.
fn bones(e: &Editor) -> Vec<f32> {
    let bones = e.physics.scene.models.iter().flat_map(|m| &m.bones);
    bones.flat_map(|b| b.mat_init.0).collect()
}

/// The largest distance of two such lists.
fn spread(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len());
    let pairs = a.iter().zip(b);
    pairs.map(|(a, b)| (a - b).abs()).fold(0.0, f32::max)
}
