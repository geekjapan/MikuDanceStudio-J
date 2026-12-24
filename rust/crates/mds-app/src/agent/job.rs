//! Work that outlasts the call that began it: a recording, or a picture that takes long. It runs
//! on a thread of its own and on copies, so the scene can be read meanwhile.

use super::session::guarded;
use super::Fail;
use mds_formats::path::Access;
use serde_json::{json, Value};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{Builder, JoinHandle};
use std::time::{Duration, Instant};

/// How a job is to stop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stop {
    /// Nothing of it stays.
    Discard,
    /// What is done of it stays.
    Keep,
}

/// How it ended.
pub enum End {
    Done(Value),
    /// With the result of what was kept.
    Cancelled(Option<Value>),
    Failed(Fail),
}

/// What it says of itself, and what it is told.
#[derive(Default)]
struct State {
    done: u32,
    stop: Option<Stop>,
    end: Option<End>,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    ended: Condvar,
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The side of the job that works.
pub struct Progress(Arc<Shared>);

impl Progress {
    /// Says how much is done, and learns whether to stop.
    pub fn tell(&self, done: u32) -> Option<Stop> {
        let mut state = self.0.state();
        state.done = done;
        state.stop
    }

    pub fn stop(&self) -> Option<Stop> {
        self.0.state().stop
    }
}

pub struct Job {
    pub id: String,
    total: u32,
    /// Whether what is done of it can stay when it is stopped.
    pub keeps: bool,
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Job {
    /// Runs `work`, which counts to `total`, with the access that is in force here.
    pub fn start(
        id: String,
        total: u32,
        keeps: bool,
        work: impl FnOnce(&Progress) -> End + Send + 'static,
    ) -> std::io::Result<Job> {
        let shared = Arc::new(Shared::default());
        let progress = Progress(shared.clone());
        let access = Access::current().apart();
        let run = move || {
            let end = guarded(|| access.enter(|| work(&progress))).unwrap_or_else(End::Failed);
            progress.0.state().end = Some(end);
            progress.0.ended.notify_all();
        };
        let thread = Builder::new()
            .name("agent-job".into())
            // As much as the main thread has: the effects are read by recursion.
            .stack_size(8 << 20)
            .spawn(run)?;
        Ok(Job {
            id,
            total,
            keeps,
            shared,
            thread: Some(thread),
        })
    }

    pub fn is_running(&self) -> bool {
        self.shared.state().end.is_none()
    }

    /// Tells it to stop. It does after the frame that it is at. What was to stay can still be
    /// given up, but not the other way round.
    pub fn stop(&self, how: Stop) {
        let mut state = self.shared.state();
        match how {
            Stop::Discard => state.stop = Some(how),
            Stop::Keep => _ = state.stop.get_or_insert(how),
        }
    }

    /// Waits for its end, for `longest` or until `enough`. `None`: as long as it takes.
    pub fn wait(&self, longest: Option<Duration>, enough: impl Fn() -> bool) {
        const LOOK: Duration = Duration::from_millis(20);
        let until = longest.map(|longest| Instant::now() + longest);
        let mut state = self.shared.state();
        while state.end.is_none() && !enough() {
            let left = until.map_or(LOOK, |t| t.saturating_duration_since(Instant::now()));
            if left.is_zero() {
                break;
            }
            let waited = self.shared.ended.wait_timeout(state, left.min(LOOK));
            state = waited.unwrap_or_else(PoisonError::into_inner).0;
        }
    }

    /// `{job, state, done, total}`.
    pub fn status(&self) -> Value {
        self.show(&self.shared.state())
    }

    fn show(&self, state: &State) -> Value {
        let text = match state.end {
            None => "running",
            Some(End::Done(_)) => "done",
            Some(End::Cancelled(_)) => "cancelled",
            Some(End::Failed(_)) => "failed",
        };
        json!({ "job": self.id, "state": text, "done": state.done, "total": self.total })
    }

    /// The same with what came of it. Its pictures stand beside the result, where every answer
    /// has them.
    pub fn report(&self) -> Value {
        let state = self.shared.state();
        let mut out = self.show(&state);
        match &state.end {
            Some(End::Done(result) | End::Cancelled(Some(result))) => {
                let mut result = result.clone();
                if let Some(images) = result.as_object_mut().and_then(|r| r.remove("images")) {
                    out["images"] = images;
                }
                out["result"] = result;
            }
            Some(End::Failed(e)) => out["error"] = e.to_json(),
            _ => {}
        }
        out
    }

    /// The result, or why there is none, once it has ended.
    pub fn outcome(&self) -> Option<Result<Value, Fail>> {
        match self.shared.state().end.as_ref()? {
            End::Done(result) => Some(Ok(result.clone())),
            End::Failed(e) => Some(Err(e.clone())),
            End::Cancelled(_) => None,
        }
    }
}

impl Drop for Job {
    /// The session ends: what is not finished is not wanted, and its temporary files go.
    fn drop(&mut self) {
        self.stop(Stop::Discard);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The jobs of a session, of which it keeps the last.
#[derive(Default)]
pub struct Jobs {
    count: u32,
    last: Option<Job>,
}

impl Jobs {
    pub fn last(&self) -> Option<&Job> {
        self.last.as_ref()
    }

    pub fn running(&self) -> Option<&Job> {
        self.last.as_ref().filter(|job| job.is_running())
    }

    /// The name of the next one.
    pub fn next(&self) -> String {
        format!("j{}", self.count + 1)
    }

    pub fn begin(&mut self, job: Job) {
        self.count += 1;
        self.last = Some(job);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    /// A caller who asked for what is done of it can still ask for nothing.
    #[test]
    fn what_was_to_stay_can_be_given_up() {
        for (told, stays) in [
            (&[Stop::Keep][..], true),
            (&[Stop::Keep, Stop::Discard], false),
            (&[Stop::Discard, Stop::Keep], false),
        ] {
            let (go, told_all) = channel::<()>();
            let work = move |progress: &Progress| {
                told_all.recv().unwrap();
                let keep = progress.tell(1) == Some(Stop::Keep);
                End::Cancelled(keep.then(|| json!({})))
            };
            let job = Job::start("j1".into(), 2, true, work).unwrap();
            told.iter().for_each(|how| job.stop(*how));
            go.send(()).unwrap();
            job.wait(None, || false);
            let report = job.report();
            assert_eq!(report["state"], "cancelled");
            assert_eq!(report.get("result").is_some(), stays, "{told:?}");
        }
    }
}
