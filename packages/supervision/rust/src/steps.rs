//! How long each step of one pass took, so a slow pass names its slow step with a number.
use std::time::Instant;

/// A lap timer: each [`Steps::done`] closes the step that ran since the one before it.
#[derive(Debug)]
pub struct Steps {
    started: Instant,
    last: Instant,
    laps: Vec<(&'static str, u64)>,
}

impl Default for Steps {
    fn default() -> Self {
        Self::new()
    }
}

impl Steps {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            started: now,
            last: now,
            laps: Vec::new(),
        }
    }

    /// Records the time since the previous lap under `name`.
    pub fn done(&mut self, name: &'static str) {
        let now = Instant::now();
        self.laps
            .push((name, now.duration_since(self.last).as_millis() as u64));
        self.last = now;
    }

    /// Milliseconds since the pass began.
    pub fn total_ms(&self) -> u64 {
        self.started.elapsed().as_millis() as u64
    }

    pub fn laps(&self) -> &[(&'static str, u64)] {
        &self.laps
    }
}

/// `name=ms` for every step, in the order they ran.
pub fn line(laps: &[(&'static str, u64)]) -> String {
    laps.iter()
        .map(|(name, ms)| format!("{name}={ms}"))
        .collect::<Vec<_>>()
        .join(" ")
}
