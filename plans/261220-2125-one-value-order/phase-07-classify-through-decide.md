# Phase 07: Classify rows through the decide component

Parked: waits on the decide component of row p-ufct7fpugf (discussion ds-hdz2aqwonh, question q-3dnydxhnaf); lifts: lead

Capability: `code:implement`. Criteria 7, 8. Decisions: VO-D9 (facts with evidence, one pass over open rows), VO-D12
(classification is a `kind` of the shared decide component; no separate judge step; criteria 2, 3, 6 stay off until
enough rows carry facts).

The lead lifts this phase (`fgos backlog set plan:261220-2125-one-value-order#phase-07 --status ready`) when the
decide component's plan is `done` on main. If that component's port or kind contract differs from what is assumed
below, the lead adapts steps 1-2 to it; the facts and the `backlog set` door of phase 01 do not change.

## Inputs

- The decide component's spec and port, as landed by the plan of `p-ufct7fpugf` (`decide(kind, options, state) ->
  {choice, confidence, source}`, `DISCUSSION.md` §3 point 22).
- Phase 01's facts and `backlog set` flags; phase 02's threshold.
- Untrusted input rule: a row's title and text are data passed as a prompt value, never spliced into a command.

## Footprint

`apps/fgos/src/wiring/value_classify.rs`, `apps/fgos/src/wiring/mod.rs`, `apps/fgos/tests/value_classify.rs`, `apps/fgos/tests/all.rs`, `apps/fgos/Cargo.toml` (the `testing` dev feature of `fgos-choice`), `core/choice/kinds.yaml`,
`docs/platform/work-state/spec.md`, `plans/261220-2125-one-value-order/reports/classification-pass.md`.

Widened by the owner's answer of 2026-12-21 (option B), the verb that runs the pass: `apps/fgos/src/wiring/backlog_classify.rs`,
`apps/fgos/src/wiring/choose.rs`, `apps/fgos/src/wiring/portfolio.rs` (the `classify` subcommand and its three flags), `apps/fgos/src/wiring/backlog_host.rs`
(`row_texts` public), `apps/fgos/src/main.rs`, `packages/host-runtime/contracts/command-routes.json`, `packages/host-runtime/contracts/command-manifest.json`,
`packages/work-item/contracts/backlog-door.v1.json`, `packages/session-host/contracts/head-permissions.v1.json` (the secretary's `backlog classify` row, approved by the same answer;
the lead and the supervisor stay denied), `apps/fgos/tests/backlog_door.rs`, `apps/fgos/tests/backlog_door_schema.rs`, `apps/fgos/tests/choose_verb.rs`, `changelog.d/261221-1300-backlog-classify-verb.md`. A kind
declaration file that the decide component's contract requires goes through `fgos supervisor widen`.

## Steps

1. Declare the row classification kinds on the decide component as its contract says: `row-mission`, `row-tier`,
   `row-effort-risk`, each with the option sets of `plan.md`'s pinned assumptions. If the typed-edge plan of
   `ds-h3mryszto4` has not declared its edge kind, declare it too (hand-off C4).
2. `value_classify.rs`: for each open non-goal row without a fact (or all, with an explicit backfill flag on the
   caller), call decide per kind and write the answer through the phase 01 `backlog set` path with `source: decide`
   and the decide answer's evidence. Never pin an executor; the decide component binds.
3. Test with a fake decide adapter: every given row gets the three facts with source and evidence; a low-confidence
   answer the component marks as no-choice writes nothing.
4. Work-state spec: who writes the facts and when; decision-history entry for VO-D12.
5. The verb `fgos backlog classify [--backfill] [--limit N] [--dry-run] [--json]` runs the pass: rows are read from one fold of
   the record, title and text go to the model as `state` data only, each sure fact is written by one `backlog set` call
   per row with `source: decide`. Test through the verb with a fake model (`apps/fgos/tests/backlog_door.rs`) and one
   wiring proof of the binary (`apps/fgos/tests/choose_verb.rs`).
6. After release: the secretary runs the pass on the real rows (host step), and this phase's report records the share
   of open rows carrying each fact against the 80% threshold (the verb's answer carries it as `coverage`).

## Verify

`cargo test -p fgos --test all value_classify` (the file is a module of the crate's aggregate test binary, not its own target), `cargo test -p fgos --test backlog_door classify`, `cargo test -p fgos --test all choose_verb backlog_door_schema`, then `fgos coding test run --base <branch point>`; closing gate of the
second land point. Pass: green.

## Rollback

Revert the phase commit; facts already written are corrected with `fgos backlog set` and are only read when above the
threshold.
