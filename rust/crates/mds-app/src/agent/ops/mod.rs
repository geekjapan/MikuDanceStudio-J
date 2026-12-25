//! The operations that change the scene or write files. Each family has a file with its operations
//! and their table `OPS`; [`FAMILIES`] is all there is to add besides the file.
//!
//! An operation is one of three:
//!
//! * [`Step`]: it may stand beside others in one edit, which is done whole or not at all. It works
//!   on a [`Draft`] and names its target and frame itself.
//! * [`Alone`]: it replaces the scene, goes back in the history or runs something. It works on the
//!   editor itself.
//! * [`Export`]: it writes files. It says beforehand which ones.

mod accessory;
mod camera;
mod display;
mod effect;
mod history;
mod image;
mod interop;
mod keys;
mod light;
mod load;
pub(super) mod mocap;
mod model;
mod morph;
mod motion;
mod physics;
mod playback;
mod pose;
mod project;
mod selection;
#[cfg(test)]
pub(super) mod trial;
mod video;
pub(super) mod window;

pub(super) const FAMILIES: &[&[Op]] = &[
    accessory::OPS,
    camera::OPS,
    display::OPS,
    effect::OPS,
    history::OPS,
    image::OPS,
    interop::OPS,
    keys::OPS,
    light::OPS,
    load::OPS,
    mocap::OPS,
    model::OPS,
    morph::OPS,
    motion::OPS,
    physics::OPS,
    playback::OPS,
    pose::OPS,
    project::OPS,
    selection::OPS,
    video::OPS,
    window::OPS,
    #[cfg(test)]
    trial::OPS,
];

use super::edit::{busy, Draft, Stage};
use super::export::{Output, Plan};
use super::handles::{fail, Handles};
use super::{Answer, Fail, Op, Prepared, When};
use crate::editor::Editor;
use mds_agent::args::{self, Arg, Types};
use mds_agent::error::Code;
use mds_agent::rpc::Verb;
use serde_json::Value;

pub(super) use project::{Mismatch, MissingModel};

/// The last [`Frame`](mds_agent::spec::Frame).
const LAST_FRAME: i64 = 9_999_999;

/// The fault of a step that the document does not take although its arguments are right.
fn refused(detail: String) -> Fail {
    let mut e = fail(Code::Internal, "", "場面を変えられません");
    e.detail = Some(detail);
    e
}

/// For an [`Alone`] that playing is no bar to, as recording is.
fn is_free(editor: &Editor) -> Result<(), Fail> {
    let why = busy(editor).filter(|e| e.code != Code::Playing);
    why.map_or(Ok(()), Err)
}

/// An operation that others may stand beside. `changed` and `warnings` come into its result from
/// what it did to the [`Draft`].
trait Step: Arg<Out = Self> + Sized + 'static {
    const NAME: &'static str;
    /// As in `docs/AGENT_CONTROL_OPERATIONS.md`.
    const RETURNS: &'static str;
    const WHEN: When = When::Stopped;
    /// Adds the named types in `RETURNS`; [`shared!`](super::read::shared) adds those of
    /// [`mds_agent::spec`].
    fn outputs(_: &mut Types) {}
    fn step(self, draft: &mut Draft) -> Result<Value, Fail>;
}

const fn step<T: Step>() -> Op {
    Op {
        name: T::NAME,
        verb: Verb::Edit,
        returns: T::RETURNS,
        outputs: T::outputs,
        schema: T::schema,
        usage: |types| args::usage::<T>(T::NAME, types),
        when: T::WHEN,
        prepare: |v, at, errors| {
            let args = args::read::<T>(T::NAME, v, at, errors)?;
            Some(Prepared::Step(Box::new(move |draft| args.step(draft))))
        },
    }
}

/// An operation that is the only one of its edit.
trait Alone: Arg<Out = Self> + Sized + 'static {
    const NAME: &'static str;
    const RETURNS: &'static str;
    const WHEN: When = When::Stopped;
    /// It brings another scene, so it works without one, too.
    const OPENS: bool = false;
    /// It runs while a job does, too.
    const BESIDE_JOB: bool = false;
    fn outputs(_: &mut Types) {}
    /// Its result has `changed`. With [`Stage::is_dry`] it only finds out what it would do.
    fn run(self, stage: &mut Stage) -> Result<Value, Fail>;
}

/// An [`Alone`] with its arguments.
pub(super) struct Single {
    pub opens: bool,
    pub beside_job: bool,
    pub run: Box<dyn FnOnce(&mut Stage) -> Answer>,
}

const fn alone<T: Alone>() -> Op {
    Op {
        name: T::NAME,
        verb: Verb::Edit,
        returns: T::RETURNS,
        outputs: T::outputs,
        schema: T::schema,
        usage: |types| args::usage::<T>(T::NAME, types),
        when: T::WHEN,
        prepare: |v, at, errors| {
            let args = args::read::<T>(T::NAME, v, at, errors)?;
            Some(Prepared::Alone(Single {
                opens: T::OPENS,
                beside_job: T::BESIDE_JOB,
                run: Box::new(move |stage| args.run(stage)),
            }))
        },
    }
}

trait Export: Arg<Out = Self> + Sized + 'static {
    const NAME: &'static str;
    const RETURNS: &'static str;
    const WHEN: When = When::Stopped;
    fn outputs(_: &mut Types) {}
    /// The files that it will write and how. Nothing is written yet.
    fn plan(self, plan: &Plan) -> Result<Output, Fail>;
}

const fn export<T: Export>() -> Op {
    Op {
        name: T::NAME,
        verb: Verb::Export,
        returns: T::RETURNS,
        outputs: T::outputs,
        schema: T::schema,
        usage: |types| args::usage::<T>(T::NAME, types),
        when: T::WHEN,
        prepare: |v, at, errors| {
            let args = args::read::<T>(T::NAME, v, at, errors)?;
            Some(Prepared::Write(Box::new(move |plan| args.plan(plan))))
        },
    }
}
