# Phase 6: Diagnose the idle head that never sees mail

Capability: `code:review` (read-only; writes one report). Row: `p-uknpx5rgp5`. Feeds phase 14 and acceptance criterion 10.

## Inputs

- `core/watcher/definitions/session-idle.query.json` (counts `fgos.session.activity` rows per subject; param
  `watcher.sessionIdleLimit`, default 0 in `core/config-standard/watcher.yaml`) and `docs/platform/supervision/spec.md`
  section 6.1 ("Missed idle lead, 2026-11-22").
- `docs/platform/agent-mailbox/spec.md` sections on the nudge (one outstanding nudge per address until the next drain;
  `nudge` port; the wake paths and `typedNudges` per CLI) and on delivery at hooks.
- `apps/fgos/src/wiring/supervision.rs`: the `session type` gate (`target-not-stuck` unless an open event names the
  session, line about 4297) and `tend_heads` (the tick's head tending).
- `packages/supervision/rust/src/watcher.rs`, `packages/session-host/rust/src/pane_io.rs` (typed wake).
- Backlog rows `p-4uqiyjwrtd` (done: an idle lead produces an event) and `p-whvn2fgyep` (mailbox latency): do not redo.

## Footprint

`plans/261208-1153-land-gate-blockers-group1/reports/idle-head-diagnosis.md` (read-only otherwise).

## Steps

1. State what exists, with paths and proofs: which event a quiet live lead raises today (cite `p-4uqiyjwrtd`'s fix),
   when a mail nudge is sent, what the nudge does to an idle pane per CLI, and what the supervisor's `session type`
   needs.
2. Reproduce on the real machine, read only: pick an idle head with queued mail (`fgos mailbox status --json`) and an
   open event, and record: how long it stayed idle, whether a nudge was sent or is "outstanding" (a stuck outstanding
   nudge blocks every later one), and the watcher's `session-idle` state (armed? limit 0 means what?).
3. Name the cause of "not woken within the idle limit" as one of: threshold unarmed or unit-less; nudge outstanding but
   never delivered; no event names the session so `session type` refuses; typed wake refused for the CLI version.
   More than one may hold; each gets its evidence.
4. Propose the smallest correction inside existing doors for each cause, name the files it needs, and say which of the
   plan's phase 14 footprint entries it uses; a file outside it is widened with `fgos supervisor widen`.

## Verify

The report names each cause with a command output or file line as evidence, and ends with the footprint phase 14
needs. No source file changes: `git diff --stat` shows only the report.

## Rollback

Delete the report.
