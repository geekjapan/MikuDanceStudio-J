//! The agent interface of the application: what `mds-app --agent` runs and what `mds-agent` leaves
//! open, the operations on the editor.
//!
//! * [`Session`]: the open scene behind one [`Verb`](mds_agent::rpc::Verb) call. The command line,
//!   MCP and the API all end in [`Session::call`].
//! * [`read`]: the operations that only read, one file for each family, and the [`View`] they
//!   read through.
//! * [`ops`](mod@ops): the operations that edit the scene or write files, one file for each family.
//! * [`edit`] and [`export`]: how a request runs them, whole or not at all.
//! * [`render`]: the pictures of the scene, which are drawn from copies of it.
//! * [`open`]: how a PMM opens whose models are not all there.
//! * [`job`]: what goes on after the call that began it.
//! * [`grants`]: the folders and files that the operations may read and write.
//! * [`live`]: how agents from outside get into an open window.
//! * [`visit`]: how one of them goes there.
//! * [`handles`]: `m1`, `a1` and the names of bones and morphs, as a caller writes them.
//! * [`lines`]: the tracks of the document as `bone:…`, `camera` and so on.
//! * [`sight`]: the names of a document and what its models can do.
//! * [`values`]: the numbers of the document as the panels show them.
//!
//! [`View`]: read::View

pub mod cli;
mod edit;
mod export;
mod grants;
mod handles;
mod job;
mod lines;
mod live;
mod open;
mod ops;
mod read;
mod render;
mod session;
mod sight;
mod values;
mod visit;

pub use grants::{Allowed, Grants};
pub use live::Live;
pub use read::Gpu;
pub use session::Session;

use mds_agent::args::Types;
use mds_agent::error::{At, Errors, OpError};
use mds_agent::rpc::Verb;
use serde_json::Value;

/// Boxed because an [`OpError`] is large next to what the operations return.
type Fail = Box<OpError>;
type Answer = Result<Value, Fail>;

/// One operation, as the table of all operations keeps it.
pub struct Op {
    pub name: &'static str,
    pub verb: Verb,
    /// What it returns, for [`Verb::Help`].
    pub returns: &'static str,
    /// Adds the named types in `returns`.
    pub outputs: fn(&mut Types),
    /// The JSON Schema of the arguments; its description says what the operation does.
    pub schema: fn() -> Value,
    pub usage: fn(&mut Types) -> String,
    when: When,
    /// Checks the arguments. What it returns is still to be run.
    prepare: fn(&Value, &At, &mut Errors) -> Option<Prepared>,
}

/// In which state of the scene an operation runs.
#[derive(Clone, Copy, PartialEq)]
enum When {
    Always,
    /// Not while it plays or records.
    Stopped,
}

/// An operation with its arguments.
enum Prepared {
    Read(Box<dyn FnOnce(&read::View) -> Answer>),
    /// A step of an edit, which others may stand beside.
    Step(edit::Step),
    Alone(ops::Single),
    Write(Box<dyn FnOnce(&export::Plan) -> export::Planned>),
}

impl Op {
    pub fn about(&self) -> String {
        let schema = (self.schema)();
        schema["description"].as_str().unwrap_or_default().into()
    }
}

/// Every operation, by family.
pub fn ops() -> impl Iterator<Item = &'static Op> {
    [read::FAMILIES, ops::FAMILIES]
        .into_iter()
        .flatten()
        .copied()
        .flatten()
}

/// What the descriptions of the MCP tools show.
pub const EXAMPLES: &[(Verb, &str, &str)] = &[
    (
        Verb::Read,
        "全体の要約と、モデル m1 の、名前が右で始まるボーン",
        r#"{"reads":[{"op":"project.get"},{"op":"bone.list","model":"m1","names":["右*"]}]}"#,
    ),
    (
        Verb::Read,
        "カメラのキー",
        r#"{"reads":[{"op":"keys.get","select":{"tracks":["camera"],"from":0,"to":300}}]}"#,
    ),
    (
        Verb::Edit,
        "新しい場面にする",
        r#"{"ops":[{"op":"project.new"}]}"#,
    ),
    (
        Verb::Edit,
        "変えて、2 つのフレームの試写を見る",
        r#"{"ops":[{"op":"render.size","width":1920,"height":1080}],"preview":{"frames":[0,30]}}"#,
    ),
    (
        Verb::Render,
        "正面から見て、頭の位置も調べる",
        r##"{"frames":[0],"camera":"front","locate":[{"model":"m1","bone":"#0"}]}"##,
    ),
    (
        Verb::Help,
        "引数を調べる",
        r#"{"ops":["keys.get","pose.get"]}"#,
    ),
];
