# Phase 9: The gate seat refusal names its holder

Capability: `code:implement`. Row: `p-oltzcvhioi`. Acceptance criteria 9 and 13. Depends on phase 1 (same file).

## Inputs

- `packages/run-supervisor/rust/src/head_request.rs`: `gate_settings`, `take_gate` (about 2570), `release_check`
  (about 4292), the release run entry, the ticket store and its fields (verb, id, start time, runner).
- `packages/run-supervisor/rust/src/lanes.rs`: `take` (sweep with 25 ms retries over seats `0..ceiling`),
  `holders` already imported from `fgos_holder_lock`, `GATE_POOL`.
- `packages/run-supervisor/rust/tests/head_request.rs`: `a_second_gate_at_ceiling_one_is_refused_gate_lane_busy_after_the_wait_and_makes_no_checkout`
  (line about 1848), `hold_gate_seat`.
- `core/config-standard/release.yaml`: `release.gate.ceiling`, `release.gate.waitSec`.
- Event evidence: `0753f9a9125d6d80`, `ed95a311ddce83b7` (run c-3840904 held the seat 16:47-17:17Z; check c-23568
  failed after 1800 s).

## Footprint

`packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/src/lanes.rs`,
`packages/run-supervisor/rust/tests/head_request.rs`, `changelog.d/261208-1153-land-gate-blockers-gate-seat.md`.

## Steps

1. Prior art: `git log -S'gate-lane-busy'`; no new store: the holder is found from the seat's own holder list
   (`holders`) matched to the release ticket whose runner is that process, and the expected free time is the holder's
   start plus the longest of the last five settled tickets of the same verb (read from the ticket records the
   supervisor already keeps), or "unknown" when there are none.
2. A refusal names the holder: `held by <verb> <ticket id> since <time>, expected free about <time>`; the waiting
   gate's log writes the same line once at the start of its wait. A seat whose holder cannot be matched says
   "held by a process outside the ticket store".
3. Priority (debt-ok): a release run does not take the seat ahead of a lead check already waiting. Only if it stays
   inside this footprint and the existing lock primitive: a waiting check holds a second, non-blocking marker lock
   in the pool directory while it waits; a release run's sweep skips taking a free seat while a check marker is held
   and the run has waited less than a bounded grace (one `RETRY_STEP` series of 2 s). If this needs a store or a
   protocol beyond that, stop: record the remainder as named debt in the closing report and ship step 2 alone.
4. Changelog fragment.

## Verify

Owning proof: `packages/run-supervisor/rust/tests/head_request.rs`: with the seat held by a fixture runner whose ticket
is known, a second gate's refusal text contains the holder's ticket id, verb and an expected-free time; with an
unknown holder it says so. If step 3 ships: a release run and a check start together against a free seat while
neither holds it, the check wins; with the check absent the run takes it at once.
`cargo test -p fgos-run-supervisor --test head_request gate`.

## Rollback

Revert the commit.
