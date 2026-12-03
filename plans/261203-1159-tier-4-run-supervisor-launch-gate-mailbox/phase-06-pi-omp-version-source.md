# Phase 6: pi and omp heads report a version

Hold (written as a hold, not a park: a parked phase blocks admission of the whole plan, backlog p-qo6dsjzbfu): do not start until tier-3 phase 6 (`261203-0930`) has landed; it shares `packages/mailbox/contracts/adapters.v1.json` and `packages/mailbox/rust/store/tests/nudge_typed.rs`.

Capability: `code:implement`. Wave 2, after phase 4 (`version.rs`, `verbs.rs`). The lead lifts it, with a land that
sets the row to `ready`, once tier-3 phase 6 has landed. Row: `p-gu5u2zrj35`.

## Inputs

- `plan.md` Outcome 6, criteria 6 and 7; the row (Done when).
- `packages/mailbox/rust/store/src/adapters/version.rs:38-45` matches only claude, codex and agy. The claude path
  (`claude_process_version`, 79-86) reads `view_of(pid).exe` and accepts `versions/<X.Y.Z>`; pi's exe is `node`
  (`head.rs:91-92`), so pi needs another source (for example the package behind its script path); omp's binary
  path has not been measured.
- `packages/mailbox/contracts/adapters.v1.json:38-54` `typedNudges` has claude, codex and agy only. Composer
  fixtures exist: `packages/agent-protocol/contracts/fixtures/terminal/{pi,omp}`.
- Callers, unchanged: `apps/fgos/src/wiring/mailbox_verbs/typed_wake.rs:49`, `apps/fgos/src/wiring/supervision.rs:4019`.
- Tests: `store/tests/verbs.rs:292-380` (version cases), `store/tests/nudge_typed.rs`.

## Files it may write

`packages/mailbox/rust/store/src/adapters/version.rs`, `packages/mailbox/contracts/adapters.v1.json`,
`packages/mailbox/rust/store/tests/verbs.rs`, `packages/mailbox/rust/store/tests/nudge_typed.rs`, and its report.

## Steps

1. Measure on this machine where an installed pi and omp keep their version (the process's script or binary path,
   its package manifest); write the finding in the report. Read the version from the process facts the mailbox
   already has, the way the claude path does; no new process probe.
2. Add pi and omp to `typedNudges` with the versions the agent-protocol fixtures cover.
3. Tests: a recorded pi and omp process fact yields a version; an unknown layout yields `None` as today.
4. Live proof (criterion 7): when the machine offers a live pi or omp head, `fgos mailbox --wake` types into it with
   its version named; otherwise name the debt and what blocked it.

## Verify

`cargo test -p fgos-mailbox -p fgos`. Pass condition: criteria 6 and 7.

## Rollback

Revert the phase's merge commit.
