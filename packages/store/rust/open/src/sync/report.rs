//! What `events status` says of the link: the delays measured here, and whether the conditions for switching a
//! ledger's durable place or its names hold.

use super::{now_ms, read_state};
use crate::door::OpenStore;
use fgos_store_core::error::Error;
use serde_json::{json, Value};

/// A clone counts as active this long after it was last seen.
const ACTIVE_MS: u64 = 30 * 24 * 60 * 60 * 1000;
/// How long every link has to have been up before a ledger leaves git.
const STEADY_HOURS: u64 = 48;

/// The value `percent` of the sorted `delays` are at or below.
fn percentile(delays: &[u64], percent: usize) -> Option<u64> {
    let rank = (delays.len() * percent).div_ceil(100);
    delays.get(rank.saturating_sub(1)).copied()
}

fn delays(mut delays: Vec<u64>) -> Value {
    delays.sort_unstable();
    json!({
        "count": delays.len(),
        "p50Ms": percentile(&delays, 50),
        "p95Ms": percentile(&delays, 95),
    })
}

impl OpenStore {
    /// `linkDelay` over every confirmation kept, and `switchConditions`: what each active clone runs, how long its
    /// link has been up, and what follows from that.
    pub(crate) fn link_report(&self) -> Result<(Value, Value), Error> {
        let now = now_ms();
        let peers = read_state(&self.local.layout.root)?.peers(now);
        let all = peers
            .iter()
            .flat_map(|peer| peer.delays_ms.iter().copied())
            .collect();
        let mut active = Vec::new();
        let (mut upgraded, mut steady) = (true, true);
        for seen in self.clones()? {
            let wrote = seen
                .last_wrote
                .as_deref()
                .and_then(fgos_identity::text::iso_utc_secs)
                .map(|secs| secs * 1000);
            let last = seen.last_linked_ms.max(wrote);
            if last.is_none_or(|last| now >= last.saturating_add(ACTIVE_MS)) {
                continue;
            }
            // Only a release that knows this link is ever heard over it.
            let runs_this_release = seen.last_linked_ms.is_some();
            let hours = peers
                .iter()
                .filter(|peer| peer.reachable && peer.clone == seen.clone)
                .map(|peer| now.saturating_sub(peer.since_ms) / 3_600_000)
                .max()
                .unwrap_or(0);
            upgraded &= runs_this_release;
            steady &= hours >= STEADY_HOURS;
            active.push(json!({
                "clone": seen.clone,
                "machine": seen.machine,
                "runsThisRelease": runs_this_release,
                "steadyLinkHours": hours,
            }));
        }
        let conditions = json!({
            "activeClones": active,
            "splitLedgers": {"holds": upgraded},
            "ledgerOffGit": {"holds": upgraded && steady, "steadyLinkHoursNeeded": STEADY_HOURS},
        });
        Ok((delays(all), conditions))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_percentile_is_the_delay_that_share_of_them_is_at_or_below() {
        let delays: Vec<u64> = (1..=100).collect();
        assert_eq!(
            (percentile(&delays, 50), percentile(&delays, 95)),
            (Some(50), Some(95))
        );
        assert_eq!(percentile(&[], 50), None);
    }
}
