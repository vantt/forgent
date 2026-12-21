//! Scheduler: the one component that knows what is due when.
//!
//! One pulse (the OS unit, or a test) hands it `now`; it starts each due recurring job in its own process
//! under the job's own lock, skips a job that still runs, records each run, and raises one event per one-off
//! entry that fell due. It runs no job's work itself and orders no job (design: discussion ds-5o4n4rmclt D1, D2, D7;
//! `docs/platform/scheduler/spec.md`).

mod ports;
pub mod pulse;
pub mod table;

pub use ports::{
    DueEntry, DueSink, DueSources, Job, Jobs, Locks, Pulse, Raised, Run, RunLog, Runner, Secs,
};
pub use pulse::{jobs, pulse, JobStatus, Ports, PulseReport};
