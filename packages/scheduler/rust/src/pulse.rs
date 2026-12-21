//! The pulse and the job listing.

use crate::ports::*;

/// Every port the scheduler needs, borrowed from the composition root.
pub struct Ports<'a> {
    pub jobs: &'a dyn Jobs,
    pub runner: &'a dyn Runner,
    pub locks: &'a dyn Locks,
    pub log: &'a dyn RunLog,
    pub sources: &'a dyn DueSources,
    pub sink: &'a dyn DueSink,
}

/// What one pulse did. A failure of one job or entry is listed and never stops the others.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct PulseReport {
    pub started: Vec<String>,
    pub skipped: Vec<String>,
    pub raised: Vec<String>,
    pub duplicates: Vec<String>,
    /// `(job or event id, reason)`.
    pub failed: Vec<(String, String)>,
}

/// One pulse at the instant the caller hands in. Runs no job's work and orders no job.
pub fn pulse(clock: &dyn Pulse, ports: &Ports) -> PulseReport {
    let now = clock.beat();
    let mut report = PulseReport::default();
    match ports.jobs.list() {
        Err(reason) => report.failed.push(("jobs".to_string(), reason)),
        Ok(list) => {
            for job in list.iter().filter(|j| j.enabled) {
                run_if_due(ports, job, now, &mut report);
            }
        }
    }
    raise_due(ports, now, &mut report);
    report
}

fn run_if_due(ports: &Ports, job: &Job, now: Secs, report: &mut PulseReport) {
    let outcome = (|| {
        let last = ports.log.last(&job.name)?;
        if next_due(last.as_ref(), job.interval_sec, now) > now {
            return Ok(None);
        }
        if ports.locks.held(&job.name)? {
            ports.log.record(&Run {
                job: job.name.clone(),
                started: now,
                ended: Some(now),
                exit: None,
                skipped: true,
            })?;
            return Ok(Some(false));
        }
        let started = ports.runner.start(job);
        ports.log.record(&Run {
            job: job.name.clone(),
            started: now,
            ended: started.is_err().then_some(now),
            exit: None,
            skipped: false,
        })?;
        started.map(|()| Some(true))
    })();
    match outcome {
        Ok(None) => {}
        Ok(Some(true)) => report.started.push(job.name.clone()),
        Ok(Some(false)) => report.skipped.push(job.name.clone()),
        Err(reason) => report.failed.push((job.name.clone(), reason)),
    }
}

fn raise_due(ports: &Ports, now: Secs, report: &mut PulseReport) {
    let entries = match ports.sources.list() {
        Ok(entries) => entries,
        Err(reason) => return report.failed.push(("due-sources".to_string(), reason)),
    };
    for entry in entries.iter().filter(|e| e.instant <= now) {
        match ports.sink.raise(entry) {
            Ok(Raised::New) => report.raised.push(entry.id()),
            Ok(Raised::Duplicate) => report.duplicates.push(entry.id()),
            Err(reason) => report.failed.push((entry.id(), reason)),
        }
    }
}

/// The instant a job is next due: now when it never ran, else its last real start plus its interval.
/// A skipped run does not move it, so a skipped job is tried again at the next pulse.
fn next_due(last: Option<&Run>, interval_sec: u64, now: Secs) -> Secs {
    last.map_or(now, |run| run.started.saturating_add(interval_sec))
}

/// One job as `fgos scheduler jobs` lists it.
#[derive(Debug, PartialEq, Eq)]
pub struct JobStatus {
    pub name: String,
    pub enabled: bool,
    pub interval_sec: u64,
    pub last: Option<Run>,
    /// Empty for a disabled job.
    pub next_due: Option<Secs>,
}

/// Every job with its switch, interval, last run and next due instant.
pub fn jobs(ports: &Ports, now: Secs) -> Result<Vec<JobStatus>, String> {
    ports
        .jobs
        .list()?
        .into_iter()
        .map(|job| {
            let last = ports.log.last(&job.name)?;
            let next_due = job
                .enabled
                .then(|| next_due(last.as_ref(), job.interval_sec, now));
            Ok(JobStatus {
                name: job.name,
                enabled: job.enabled,
                interval_sec: job.interval_sec,
                last,
                next_due,
            })
        })
        .collect()
}
