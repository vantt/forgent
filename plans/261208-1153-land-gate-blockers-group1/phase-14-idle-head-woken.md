# Phase 14: An idle head with mail or an event is woken

Capability: `code:implement`. Row: `p-uknpx5rgp5`. Acceptance criterion 10. Depends on phase 6 (the diagnosis names the
files and causes; the footprint below is its best-known set and is widened by `fgos supervisor widen` where the report
asks) and phase 8 (same `supervision.rs`).

## Inputs

- `reports/idle-head-diagnosis.md` (phase 6): which of these causes holds, with evidence: the `session-idle` unit is
  unarmed (`watcher.sessionIdleLimit` 0 counts activity rows, not elapsed silence); a mail nudge is outstanding and never
  retried; no open event names the session, so `session type` refuses `target-not-stuck`; typed wake is refused for the
  CLI version.
- `core/watcher/definitions/session-idle.query.json`, `core/config-standard/watcher.yaml`,
  `core/config-schema/watcher.schema.yaml`, `packages/supervision/rust/src/watcher.rs`, `apps/fgos/src/wiring/supervision.rs`
  (`target-not-stuck` at about line 4297), mailbox spec nudge rules (one outstanding nudge per address until the next
  drain).
- `docs/platform/supervision/spec.md` section 6.1 and the done row `p-4uqiyjwrtd`.

## Footprint

`packages/supervision/rust/src/watcher.rs`, `packages/supervision/rust/tests/watcher.rs`,
`apps/fgos/src/wiring/supervision.rs`, `core/config-standard/watcher.yaml`, `core/config-schema/watcher.schema.yaml`,
`core/watcher/definitions/**`, `packages/config/contracts/fixtures/registry-defaults.v1.json`,
`plans/261208-1153-land-gate-blockers-group1/reports/idle-lead-live-proof.md`,
`changelog.d/261208-1153-land-gate-blockers-idle-wake.md`.

## Steps

1. Apply the smallest correction per proven cause, inside the existing doors:
   - elapsed silence, not a row count, decides idle: the definition compares the last activity time with
     `watcher.sessionIdleLimit` (in periods) and the limit's standard default becomes a value that arms it;
   - the idle row names the session, so the supervisor's `session type` is allowed for it (the event is the grant);
   - an idle head with queued mail or an open event naming it receives the existing mailbox nudge, never typed text of
     the watcher's own: at most one outstanding nudge per address; a nudge outstanding longer than the idle limit is
     retried once and then raised as an event;
   - only a head the host reports `Idle` is woken; `Busy` and `Unknown` are left (the rule of the wake close step).
2. Config: the new default goes in `core/config-standard/watcher.yaml` with its schema and the registry fixture; no key
   is added if the existing one suffices.
3. Live proof (host step, the supervisor): on a real idle lead with queued mail, record the pane before and after the wake
   and the idle time in `reports/idle-lead-live-proof.md`. If no lead is idle at the time, start one on a trivial
   plan or wait; the proof is not replaced by the unit test.
4. Changelog fragment.

## Verify

Owning proof: `packages/supervision/rust/tests/watcher.rs`: an idle head with queued mail is nudged once within the
limit, a second tick adds no second nudge, a busy head is left, an unknown head is left, and an outstanding nudge past the
limit is retried once and then raised. The wiring has one proof in `apps/fgos/tests/supervision_verbs.rs` only if the
diagnosis shows a wiring gap. `cargo test -p fgos-supervision --test watcher`.

## Rollback

Revert the commit and set `watcher.sessionIdleLimit` back to 0 by `fgos watcher tune session-idle --disarm`.
