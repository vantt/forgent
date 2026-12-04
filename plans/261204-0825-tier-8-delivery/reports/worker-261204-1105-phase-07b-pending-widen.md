# Phase 7 step 3: widens wait as pending footprint and land with the phase

Status: DONE_WITH_CONCERNS

## Design choice

**Store.** One file per widen under `<main checkout>/.fgos/runtime/pending-widens/<plan-dir>/`
(`packages/supervision/rust/src/pending.rs`, `PendingStore`). The directory is ignored and machine-local, and it is
resolved through the main checkout, so every worktree and every host process on the machine reads the same copy.
One file per widen means two concurrent widens never read-modify-write the same bytes; `clear` removes only the
entries a land settled, so a widen recorded after the land read the store survives.

**Why not the Event Store.** It was the first candidate, but it needs two new event types in
`packages/supervision/contracts/event-streams.v1.json`, which is outside this unit's write scope. A widen is also a
machine-local wait, not history another machine must replay. If the owner prefers the Event Store, `PendingStore` is the
single seam to swap (record/read/read_all/clear); no caller touches files.

**One function.** `portfolio::effective_footprint(plan_footprint, pending)` joins `plan.md` with pending widens (paths
the footprint does not already cover). It is read by:

- Admission overlap and every plan reader: `HostPortfolio::read_with_refusals` replaces each plan's `footprint` with it.
- The land door and run door: the host verb `fgos supervisor footprint <plan-dir> --json` answers it; `head-request.mjs`
  `planOfCaller` takes `footprint` from that answer and never joins it. Both `land --footprint` and `run --writes` use it.
- The land's write-back: `portfolio::text_with_pending` applies each pending widen through `widened_text`, the same edit a
  direct widen made, so the written bytes and the guard agree.

**Land.** `LandCommand.pending_widens` (read by `run_land` from the store) and `LandOutcome.widens_settled` /
`widens_dropped`. A paths land that overlaps `plans/<dir>` writes the widened `plan.md` through the door's own
`DoorWrites` into the same commit; a branch land whose merge change touches `plans/<dir>/` forces the widened `plan.md` into
the merge result as a door file. `require_footprint_unchanged` accepts a plan footprint change that equals the trunk tip's
text with the pending widens applied, and nothing else. `run_land` clears the settled entries only after `land` returns Ok
(published). Widens a `plan.md` can no longer take (phase done/withdrawn, plan not ready/running, criterion gone) are
dropped and cleared with the rest, named in `widensDropped`.

**Widen.** `run_widen` keeps its refusals (unknown phase, path already covered, another plan's overlap reported). It judges
the new widen against `plan.md` plus the widens already waiting, records only the paths it added, lands nothing, and
answers `commit: null, pending: true`.

## Files

- `packages/supervision/rust/src/pending.rs` (new), `lib.rs`, `portfolio.rs` (`effective_footprint`, `text_with_pending`),
  `land.rs` (command/outcome fields, branch and paths write-back, footprint guard)
- `apps/fgos/src/wiring/supervision.rs`: `run_widen`, `run_land`, `run_footprint` + `supervisor footprint` verb,
  `HostPortfolio`, `pending_store`
- `src/session-host/head-request.mjs`: `planOfCaller` asks the host. `head-plan.mjs` unchanged: the trunk read stays its
  job; the effective join lives in Rust.
- Tests: `packages/supervision/rust/tests/land.rs` (3 new), `apps/fgos/tests/supervision_verbs.rs` (2 widen tests
  rewritten to the pending behaviour, one now also proves `supervisor footprint`), `test/session-host/head-request.test.mjs`
  (2 new unit tests; the existing real-host e2e widen test now proves no commit + run door accepts the pending path).

## Tests run

- `cargo test -p fgos-supervision`: all green (116 in `land`, including the 3 new).
- `node --test test/session-host/head-request.test.mjs`: 100 pass, 0 fail, 0 skipped (the e2e ran against the real host).
- `cargo test -p fgos --test supervision_verbs`: 37 pass, 1 fail:
  `a_row_routed_to_notify_runs_the_mailbox_verb_and_is_counted_as_a_notify_or_an_error` (`wakes` is 0, expected 1; both
  ticks report `errors: 2`). It exercises the wake/mailbox path and is not touched by this change; its sibling
  `the_queue_lists_...` skips under the fgOS confinement gate this unit runs in. I did not run it on the base to confirm
  it fails there too.
- `cargo fmt --all --check`: clean.
- `cargo clippy -p fgos-supervision --all-targets -- -D warnings`: stops at 3 errors in `packages/git/rust` (outside this
  scope: dead `trusted_root`, collapsible `if`, redundant closure), so clippy of this change is unproven.

## Not done / concerns

- A branch land writes the widened plan only when its change touches `plans/<dir>/`; a phase branch that touches no plan
  file leaves the widen pending until the next land that does (the plan-status land at close always does). The
  footprint a lead is held to is already effective in the meantime.
- Admission through `supervisor widen` still reads `plan.md` from the main checkout (as before), not the trunk tip.
- No docs or `changelog.d` entry: `docs/platform/supervision/spec.md` and the changelog are outside the write scope.
  Needs: spec text for `supervisor footprint` and the pending store, a `changelog.d/` entry for the widen behaviour change.
- Criterion 10 (step 4): the main-notes query is not run here (it needs live traffic after activation). The query is
  `git log --since=<hour> --format=%s | grep 'widen phase'`; after this lands the count should be 0.
  Under-traced footprints: the row cites 40 widen commits across five plans, often two or three for one phase and
  criterion; the evidence supports that planners under-trace, but this unit has no live count to add.
