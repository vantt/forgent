# Phase 21: Status, lost writers, bounded export

Capability: `code:implement`. Decisions: §6.11, criteria 8 and 17; rows `p-dii7rycmes`, `p-wm4hdcucmu`, `p-v7kgptar2o`.

## Inputs
- Discussion §6.11; `apps/fgos/src/wiring/events.rs`; `apps/fgos/src/wiring/doctor/store.rs`; `packages/host-runtime/contracts/command-manifest.json`;
  `packages/distribution/contracts/doctor-registry.v1.json`; the three rows.

## Files
The phase's footprint in `plan.md`.

## Steps
1. Add `fgos events declare-lost <clone-id> --from <number> --reason <text>`: one event with its writer, never automatic. From
   then on what was missing counts as satisfied; an original that turns up later is still accepted. Release the deferred events in order and storage, and let the git
   adapter treat the position as held once the declaration is pushed.
2. Show in `fgos events status`: events deferred and missing, and from whom; when each clone was last seen; `linkDelay`
   (p50, p95 and count, measured on the sender); whether the conditions for each switch hold
   (releases of the active machines, hours of steady link).
3. Let the doctor row `store-incidents` only warn with the counts and name that verb.
4. Require a bound for `fgos events export` (`--stream` or `--since`), or refuse with the bounded form; list both in the help.
5. Prove the way back with a position declared lost (phase 24 step 3): events that depend on it reach origin, and the command lists the
   ledgers that the previous release will refuse to read.
6. Decide who may declare a writer lost: only the owner's own terminal and the supervisor, through the existing permission
   table, where every other head's request is refused.

## Verify
`cargo test -p fgos-store-open --test all lost_writer` and `fgos coding test run --base store-fast-front/plan`. Pass: criterion 17; step 5; the
doctor test with one missing predecessor warns; an unbounded export is refused.

## Rollback
Revert. A recorded declaration is an event an older release ignores; its deferred events are deferred again.
