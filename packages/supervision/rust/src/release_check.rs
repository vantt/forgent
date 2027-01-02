//! Green `release check` records, in a ledger of the release's own (`project:release-check`), read as one with
//! `project`, where older releases wrote them.

use crate::kept::{check_key, CHECKS_FOLD, CHECK_GREEN};
use crate::queue::find;
use crate::queue::{unavailable, QueueError};
use fgos_identity::text::iso_utc_now;
use fgos_store_core::{
    ports::ledger::{EventInput, Ledger},
    state::Query,
};
use serde_json::{json, Value};
use std::cell::RefCell;

/// A green `release check` some machine recorded: what it checked (`tip`: the committed tip, or the digest of its
/// inputs), the exact `release.checks`
/// argv lists (as one JSON text), the environment fingerprint they ran under, the machine that ran them and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckGreen {
    pub tip: String,
    pub checks: String,
    pub env: String,
    pub machine: String,
    pub at: String,
}

impl CheckGreen {
    fn payload(&self) -> Value {
        json!({"tip": self.tip, "checks": self.checks, "env": self.env, "machine": self.machine})
    }

    /// `None` when a field is missing, not text or empty: such a record is ignored, never half-trusted.
    fn from_payload(payload: &Value, at: &str) -> Option<Self> {
        let text = |key: &str| {
            payload
                .get(key)
                .and_then(Value::as_str)
                .filter(|v| !v.is_empty())
                .map(str::to_owned)
        };
        Some(CheckGreen {
            tip: text("tip")?,
            checks: text("checks")?,
            env: text("env")?,
            machine: text("machine")?,
            at: at.to_owned(),
        })
    }
}

pub struct ReleaseChecks(RefCell<Box<dyn Ledger>>);

impl ReleaseChecks {
    pub fn new(ledger: Box<dyn Ledger>) -> Self {
        Self(RefCell::new(ledger))
    }

    /// Records that `green.checks` passed on `green.tip` under `green.env`, for every machine that syncs this store.
    pub fn record(&self, green: &CheckGreen) -> Result<(), QueueError> {
        self.0
            .borrow_mut()
            .append(&[EventInput {
                event_type: CHECK_GREEN.to_owned(),
                schema_version: 1,
                payload: green.payload(),
                ts: iso_utc_now(),
            }])
            .map(drop)
            .map_err(unavailable)
    }

    /// The newest recorded green run of exactly this tip, check list and environment, from any machine whose
    /// store reached this one.
    pub fn find(
        &self,
        tip: &str,
        checks: &str,
        env: &str,
    ) -> Result<Option<CheckGreen>, QueueError> {
        let key = check_key(tip, checks, env);
        let mut ledger = self.0.borrow_mut();
        let found = find(
            &mut **ledger,
            CHECKS_FOLD,
            crate::kept::checks,
            &Query::default(),
        )
        .map_err(unavailable)?;
        Ok(found
            .rows
            .iter()
            .filter(|row| row.key == key)
            .max_by_key(|row| row.value["ts"].as_str().unwrap_or_default().to_owned())
            .and_then(|row| {
                let at = row.value["ts"].as_str().unwrap_or_default();
                CheckGreen::from_payload(&row.value["payload"], at)
            }))
    }
}
