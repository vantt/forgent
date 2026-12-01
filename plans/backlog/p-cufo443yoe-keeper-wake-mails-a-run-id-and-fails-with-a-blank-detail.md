---
id: p-cufo443yoe
title: "The keeper's wake mails a non-session reference (a run id, a discussion) and fails with a blank `keeper-failed:keeper-door-exit-1` that every supervisor wake must judge by hand (supervisor, P2; source: supervisor wake 2026-11-30)"
status: proposed
priority: P2
area: supervision
created: 2026-11-30
---

# Why

`KeeperPlayers::wake` (`apps/fgos/src/wiring/supervision.rs`) runs `fgos mailbox send --to <need.reference> --wake --json` and reports a failure as `keeper-door-exit-<code>: <stderr>`. When the reference is not a session (a run id such as `run_unit-run-…/producer/1_01`, a discussion), the send fails. Because of `--json`, the refusal goes to stdout and stderr is empty, so the queue gets a `needs-judgement` event with a blank detail. The event store holds about 70 of these (`keeper-failed:keeper-door-exit-1` with an empty detail). Each wake looks them up by hand and finds them harmless, which wastes supervisor turns. The latest one, on 2026-11-30, came from a `session-no-result` on a Gemini attempt that was refused because its account is quarantined. Fallback handled that attempt as designed, so nothing needed doing.

# Done when

For a reference with no mailbox target, the keeper resolves the session that owns it (the lead that started the run, the shaper of the discussion) or skips the wake with a named reason. A failed door call also carries the refusal code from stdout, not only stderr. The keeper's owning test in `supervision.rs` covers both cases: a run-id reference resolves or skips without raising `needs-judgement`, and a refused send keeps its code in the detail.

# Notes

Prior cases are in the supervisor wake reports under `plans/reports/supervisor-*-wake-drain.md`, which close them as "lead live, no action". Related: the keeper in `packages/supervision/rust/src/keeper.rs` decides Wake; the players adapter in `supervision.rs` runs it.

A live lead that refuses `unknown-name` is a different cause, registration as CLI `worker`, and it is owned by `p-rruuyqwz3o`. It was seen again on 2026-11-30: the mailbox refused lead `forgent-261117-0833-standa-323fc` by role, by handle and by id while identity resolved it as alive.
