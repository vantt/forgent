//! How far the index of a space is, in fgOS's own words.

use std::time::{Duration, Instant};

use pkm_core::search::{SearchState, StateKind};
use serde::Serialize;

/// How long a `broken` answer must hold before a wait takes it as final. An index that is being created answers
/// `broken` for a moment (its database is locked by the worker that is writing it, or not there yet); measured on a
/// cold index, the same question two seconds later was answered.
const BROKEN_GRACE: Duration = Duration::from_secs(5);

/// How often a wait looks at the index again.
const POLL: Duration = Duration::from_millis(100);

/// How far the search index of a space is. Only [`IndexState::Ready`] answers by meaning in full.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum IndexState {
    /// Nothing on disk: the space was never opened in this project, or its index was removed. Only the lifecycle
    /// calls report this; an open session never does.
    Absent,
    /// No text index yet: a worker reads the corpus for the first time, or none has run.
    Starting,
    /// Text answers; meaning vectors are still being computed.
    Indexing,
    /// No usable embedding model: text answers only. Waiting does not heal it; fetching the model does.
    ModelMissing,
    /// Cannot run and will not heal by itself; [`IndexStatus::reason`] says why.
    Broken,
    /// The index answers by text and by meaning.
    Ready,
}

impl IndexState {
    /// The wire name (`absent`, `starting`, `indexing`, `model-missing`, `broken`, `ready`).
    pub fn as_str(self) -> &'static str {
        match self {
            IndexState::Absent => "absent",
            IndexState::Starting => "starting",
            IndexState::Indexing => "indexing",
            IndexState::ModelMissing => "model-missing",
            IndexState::Broken => "broken",
            IndexState::Ready => "ready",
        }
    }

    /// Whether more waiting can change the state without a person acting: false for `absent`, `model-missing`,
    /// `broken` and `ready`.
    pub fn may_progress(self) -> bool {
        matches!(self, IndexState::Starting | IndexState::Indexing)
    }
}

/// Whether a wait stops at `state`: at once on `ready` and on a state waiting cannot heal, after the bound on a
/// state that may progress, and on `broken` only once it has held for [`BROKEN_GRACE`] (or the bound is spent).
fn wait_is_over(
    state: IndexState,
    broken_for: Duration,
    waited: Duration,
    bound: Duration,
) -> bool {
    match state {
        IndexState::Ready | IndexState::Absent | IndexState::ModelMissing => true,
        IndexState::Broken => broken_for >= BROKEN_GRACE || waited >= bound,
        IndexState::Starting | IndexState::Indexing => waited >= bound,
    }
}

/// Reads the index with `read` until the wait is over (see [`wait_is_over`]) or `give_up` says so, and returns the
/// last status with the time spent. `give_up` hears each status that does not end the wait and the time waited so
/// far.
pub(crate) fn wait_for(
    bound: Duration,
    mut read: impl FnMut() -> IndexStatus,
    mut give_up: impl FnMut(&IndexStatus, Duration) -> bool,
) -> (IndexStatus, Duration) {
    let started = Instant::now();
    let mut broken_since: Option<Instant> = None;
    loop {
        let status = read();
        let now = Instant::now();
        let waited = now - started;
        let broken_for = if status.state == IndexState::Broken {
            now - *broken_since.get_or_insert(now)
        } else {
            broken_since = None;
            Duration::ZERO
        };
        if wait_is_over(status.state, broken_for, waited, bound) || give_up(&status, waited) {
            return (status, waited);
        }
        std::thread::sleep(
            POLL.min(bound.saturating_sub(waited))
                .max(Duration::from_millis(1)),
        );
    }
}

impl std::fmt::Display for IndexState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The search index of one space at one moment.
///
/// It carries no advice sentence: what a person should run is the owning door's to say, in its own verbs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexStatus {
    /// The state.
    pub state: IndexState,
    /// Whether an index worker holds the index now.
    pub worker_running: bool,
    /// Chunks with a meaning vector.
    pub indexed: u64,
    /// Chunks still waiting for one.
    pub pending: u64,
    /// All chunks.
    pub total: u64,
    /// Chunks whose embedding failed.
    pub failed: u64,
    /// Seconds left by the worker's estimate; only while indexing.
    pub eta_s: Option<u64>,
    /// Why a broken index cannot run, as the index says it, without the commands of the tool underneath (an fgOS
    /// user does not have them). `None` for every other state.
    pub reason: Option<String>,
}

impl IndexStatus {
    /// The status of a space with nothing on disk.
    pub(crate) fn absent() -> IndexStatus {
        IndexStatus {
            state: IndexState::Absent,
            worker_running: false,
            indexed: 0,
            pending: 0,
            total: 0,
            failed: 0,
            eta_s: None,
            reason: None,
        }
    }

    pub(crate) fn of(state: &SearchState) -> IndexStatus {
        let kind = kind(state.state);
        IndexStatus {
            state: kind,
            worker_running: state.worker_running,
            indexed: state.indexed,
            pending: state.pending,
            total: state.total,
            failed: state.failed,
            eta_s: state.eta_s,
            reason: (kind == IndexState::Broken).then(|| broken_reason(&state.action)),
        }
    }

    /// The same status with the state and the reason a not-ready answer itself reported, when it reported them.
    pub(crate) fn with_reported(
        mut self,
        state: Option<&str>,
        action: Option<&str>,
    ) -> IndexStatus {
        if let Some(name) = state {
            self.state = match name {
                "starting" => IndexState::Starting,
                "indexing" => IndexState::Indexing,
                "model_missing" => IndexState::ModelMissing,
                "ready" => IndexState::Ready,
                _ => IndexState::Broken,
            };
        }
        self.reason = (self.state == IndexState::Broken)
            .then(|| action.map(broken_reason).or(self.reason.take()))
            .flatten();
        self
    }
}

fn kind(state: StateKind) -> IndexState {
    match state {
        StateKind::Starting => IndexState::Starting,
        StateKind::Indexing => IndexState::Indexing,
        StateKind::ModelMissing => IndexState::ModelMissing,
        StateKind::Broken => IndexState::Broken,
        StateKind::Ready => IndexState::Ready,
    }
}

/// The sentences of the index's own advice that name none of its commands, joined; `no reason given` when none is
/// left.
fn broken_reason(action: &str) -> String {
    let kept: Vec<&str> = action
        .split(". ")
        .map(|s| s.trim().trim_end_matches('.'))
        .filter(|s| !s.is_empty() && !s.contains("`pkm"))
        .collect();
    if kept.is_empty() {
        "no reason given".to_owned()
    } else {
        kept.join("; ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_index_keeps_its_reason_and_drops_the_commands_of_the_tool_underneath() {
        let words = "Cannot read the search index (disk full). Run `pkm VAULT doctor` to see why.";
        let status = IndexStatus::of(&SearchState::broken(words));
        assert_eq!(status.state, IndexState::Broken);
        assert_eq!(
            status.reason.as_deref(),
            Some("Cannot read the search index (disk full)")
        );
        let only_commands = IndexStatus::of(&SearchState::broken("Run `pkm VAULT index reset`."));
        assert_eq!(only_commands.reason.as_deref(), Some("no reason given"));
    }

    #[test]
    fn a_wait_takes_broken_as_final_only_after_it_held_and_gives_up_at_once_on_a_missing_model() {
        let s = Duration::from_secs;
        // A cold index that answers "database is locked" once is not a final failure inside the bound.
        assert!(!wait_is_over(IndexState::Broken, s(0), s(0), s(60)));
        assert!(!wait_is_over(IndexState::Broken, s(2), s(2), s(60)));
        assert!(wait_is_over(IndexState::Broken, BROKEN_GRACE, s(5), s(60)));
        assert!(
            wait_is_over(IndexState::Broken, s(1), s(1), s(1)),
            "the bound still ends it"
        );
        assert!(wait_is_over(IndexState::ModelMissing, s(0), s(0), s(60)));
        assert!(wait_is_over(IndexState::Absent, s(0), s(0), s(60)));
        assert!(wait_is_over(IndexState::Ready, s(0), s(0), s(60)));
        assert!(!wait_is_over(IndexState::Indexing, s(0), s(59), s(60)));
        assert!(wait_is_over(IndexState::Starting, s(0), s(60), s(60)));

        // Broken, then healed: the wait goes on to ready instead of stopping at the first answer.
        let mut answers = vec![IndexState::Ready, IndexState::Indexing, IndexState::Broken];
        let (last, _) = wait_for(
            s(60),
            || IndexStatus {
                state: answers.pop().unwrap(),
                ..IndexStatus::absent()
            },
            |_, _| false,
        );
        assert_eq!(last.state, IndexState::Ready);
        assert!(answers.is_empty());
    }

    #[test]
    fn a_state_the_answer_reports_wins_over_the_probed_one_and_only_broken_carries_a_reason() {
        let probed = IndexStatus::of(&SearchState::broken("Disk full."));
        let reported = probed.clone().with_reported(Some("indexing"), Some("wait"));
        assert_eq!(
            (reported.state, reported.reason),
            (IndexState::Indexing, None)
        );
        let broken = IndexStatus::absent()
            .with_reported(Some("unheard-of"), Some("Lock lost. Run `pkm x`."));
        assert_eq!(broken.state, IndexState::Broken);
        assert_eq!(broken.reason.as_deref(), Some("Lock lost"));
        let kept = probed.with_reported(None, None);
        assert_eq!(kept.reason.as_deref(), Some("Disk full"));
    }
}
