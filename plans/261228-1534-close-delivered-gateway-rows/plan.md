---
contract: plan-v1
title: "Close the rows delivered by the gateway port and the message-bus trial"
lane: fast
status: done
blockedBy: []
source:
  - p-tdai6i4rzo
  - p-ond3qatb7k
footprint:
  - plans/261228-1534-close-delivered-gateway-rows/**
created: 2026-12-28
---

# Close the rows delivered by the gateway port and the message-bus trial

## Outcome

Two gateway rows are delivered on main; this plan records the evidence and closes them (owner request of 2026-12-28,
through the secretary). It changes no code. The tests named under criteria 1 to 4 are in
`apps/fgos/src/wiring/gateway_control.rs` and were run on main `ed8333fd43` on 2026-12-28 with
`cargo test -p fgos --bin fgos gateway_control`: 28 passed, 0 failed.

## Acceptance criteria

The first four are the gaps `p-tdai6i4rzo` lists. The Node code it describes was replaced by the Rust port `77eb16879a`.

1. [core] Two starts at once cannot both spawn, and no two starts share a log. A `gateway` lock that never expires while
   its holder lives covers the whole start and stop, and each start names its log by time and pid. Evidence: tests
   `two_concurrent_starts_build_and_spawn_exactly_once` and
   `a_held_lock_blocks_a_contender_until_its_timeout_and_names_the_holder`; the log name is read from source.
2. [core] `fgos gateway status` returns when the gateway hangs: the probe is limited to 3 seconds. Evidence: test
   `a_hung_gateway_makes_status_return_within_the_probe_timeout`.
3. [core] A verbose cold build cannot overflow an output buffer. Evidence, from source only: `run_build` collects the
   output with Rust's `Command::output`, which has no size cap; the Node `maxBuffer` limit went with the Node file.
4. [core] Stop clears the registry only after the process is gone: TERM, a wait, then KILL. Evidence: tests
   `a_live_process_is_sent_term_and_the_registry_is_cleared` and
   `a_process_that_ignores_term_is_killed_after_its_window_and_the_registry_is_cleared`.
5. [core] The library trial of `p-ond3qatb7k` was measured between fg-server and fg-server2 and gave a recommendation
   the design settled on. Evidence: `plans/reports/session-261224-1929-machine-bridge-library-trial-iroh-vs-quinn.md`;
   decision D8 of `ds-tavwapf4xk` chose `quinn`; plan `261224-2212-message-bus-level-one` (done) delivered it, and
   `packages/message-bus/rust/link/Cargo.toml` depends on it.

## Change to a row's Done when

`p-ond3qatb7k` asks for a comparison of Zenoh and iroh-gossip. The trial compared iroh and `quinn` instead: the owner
agreed to drop Zenoh on 2026-12-24 (`ds-tavwapf4xk`, round 5). So Zenoh and iroh-gossip were never measured. The row
also asks for the trial to run in a linked worktree; the report does not say where it ran.

## Non-goals

No new measurement and no code change.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Record the evidence and close the rows](plan.md) | - | `plans/261228-1534-close-delivered-gateway-rows/**` | 1 | done |

## Owner questions

None.

## Risks and rollback

No code changes. Rollback: revert the commit that records the plan.
