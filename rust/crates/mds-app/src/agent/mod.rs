//! The agent interface of the application: what `mds-app --agent` runs and what `mds-agent` leaves
//! open, the operations on the editor.
//!
//! * [`Session`]: the open scene behind one [`Verb`](mds_agent::rpc::Verb) call. The command line,
//!   MCP and the API all end in [`Session::call`].
//! * [`read`]: the operations that only read, one file for each family, and the [`View`] they
//!   read through.
//! * [`handles`]: `m1`, `a1` and the names of bones and morphs, as a caller writes them.
//! * [`lines`]: the tracks of the document as `bone:…`, `camera` and so on.
//! * [`values`]: the numbers of the document as the panels show them.
//!
//! [`View`]: read::View

pub mod cli;
mod handles;
mod lines;
mod read;
mod session;
mod values;

pub use session::Session;

use mds_agent::args::Types;
use mds_agent::error::{At, Errors, OpError};
use mds_agent::rpc::Verb;
use serde_json::Value;

/// Boxed because an [`OpError`] is large next to what the operations return.
type Fail = Box<OpError>;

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
    /// Checks the arguments. What it returns reads the scene.
    prepare: fn(&Value, &At, &mut Errors) -> Option<Prepared>,
}
type Prepared = Box<dyn FnOnce(&read::View) -> Result<Value, Fail>>;

impl Op {
    pub fn about(&self) -> String {
        let schema = (self.schema)();
        schema["description"].as_str().unwrap_or_default().into()
    }
}

/// Every operation, by family.
pub fn ops() -> impl Iterator<Item = &'static Op> {
    read::FAMILIES.iter().copied().flatten()
}

/// What the descriptions of the MCP tools show.
pub const EXAMPLES: &[(Verb, &str, &str)] = &[
    (
        Verb::Read,
        "全体の要約と、名前が右で始まるボーン",
        r#"{"reads":[{"op":"project.get"},{"op":"bone.list","names":["右*"]}]}"#,
    ),
    (
        Verb::Read,
        "カメラのキー",
        r#"{"reads":[{"op":"keys.get","select":{"tracks":["camera"],"from":0,"to":300}}]}"#,
    ),
    (
        Verb::Help,
        "引数を調べる",
        r#"{"ops":["keys.get","pose.get"]}"#,
    ),
];
