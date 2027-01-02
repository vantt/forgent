//! The check-report reader of the release that is live while this code lands, copied unchanged from
//! `git show dfc32d018e34279ccbe99b02b9c47b91b0839847:packages/host-runtime/rust/src/verify_contract.rs` (that
//! release's source revision). Never edit it: it stands for a program already installed.

use std::path::Path;

/// What a report says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Report {
    /// The command reported no count.
    Unreported,
    /// The sum of its counts.
    Ran(u64),
    /// A line that is not a count.
    Invalid(String),
}

/// Reads the report at `path`; an absent or empty one is [`Report::Unreported`].
pub fn read_report(path: &Path) -> Report {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Report::Unreported,
        Err(error) => return Report::Invalid(error.to_string()),
    };
    let mut total = None;
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let count = serde_json::from_str::<serde_json::Value>(line)
            .ok()
            .and_then(|v| v.get("testsRun").and_then(serde_json::Value::as_u64));
        let Some(count) = count else {
            return Report::Invalid(line.chars().take(200).collect());
        };
        total = Some(total.unwrap_or(0u64).saturating_add(count));
    }
    total.map_or(Report::Unreported, Report::Ran)
}
