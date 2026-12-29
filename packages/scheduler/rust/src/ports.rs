//! The ports of the scheduler. Time is whole seconds since the epoch, handed in, never read.

/// Whole seconds since the Unix epoch.
pub type Secs = u64;

/// One recurring job, resolved: its switch and interval already read from configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    pub name: String,
    pub argv: Vec<String>,
    pub enabled: bool,
    pub interval_sec: u64,
    /// The job may start processes that must outlive the pulse (a head the keeper starts).
    pub leaves_processes_running: bool,
}

/// One run of a job. `skipped`: the previous run still held the job's lock. `ended` is empty while it runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub job: String,
    pub started: Secs,
    pub ended: Option<Secs>,
    pub exit: Option<i32>,
    pub skipped: bool,
}

/// One one-off entry: something that falls due at an instant (a lead's `wakeAt`, a question deadline, a
/// record's `until`, a row's `notBefore`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DueEntry {
    pub kind: String,
    pub reference: String,
    pub instant: Secs,
}

impl DueEntry {
    /// The stable id of the event the entry raises: a repeat of the same entry is the same event.
    pub fn id(&self) -> String {
        format!("due:{}:{}:{}", self.kind, self.reference, self.instant)
    }
}

/// What the sink answered for one entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Raised {
    New,
    Duplicate,
}

/// The caller that hands the scheduler `now`: the `scheduler pulse` verb `fgosd` starts in production, a fake in a test.
pub trait Pulse {
    fn beat(&self) -> Secs;
}

/// The job table, resolved.
pub trait Jobs {
    fn list(&self) -> Result<Vec<Job>, String>;
}

/// Starts one job detached, in its own process group, so it survives the pulse that started it.
pub trait Runner {
    fn start(&self, job: &Job) -> Result<(), String>;
}

/// The job's own lock: held means the previous run is still running.
pub trait Locks {
    fn held(&self, job: &str) -> Result<bool, String>;
}

/// Records runs. `last` answers the job's last run that was started (a skipped run is recorded but never
/// counts), which is what its next due instant counts from.
pub trait RunLog {
    fn record(&self, run: &Run) -> Result<(), String>;
    fn last(&self, job: &str) -> Result<Option<Run>, String>;
}

/// Lists the one-off entries the project knows, due or not.
pub trait DueSources {
    fn list(&self) -> Result<Vec<DueEntry>, String>;
}

/// Raises one event for an entry, by its stable id.
pub trait DueSink {
    fn raise(&self, entry: &DueEntry) -> Result<Raised, String>;
}
