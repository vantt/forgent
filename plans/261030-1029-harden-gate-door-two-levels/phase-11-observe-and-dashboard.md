# Phase 11: Observe and the dashboard read the door, not `work.gate-approve`

The two Rust readers and one dashboard screen of the self-declared approval record move to what replaced it. Runs
beside phases 10 and 12 (disjoint files).

## Inputs (read first)

- `packages/work-state/rust/src/work_source.rs` (module doc names `gate-approved`; the `"work.gate-approve" |
  "work.gate-approved"` observation arm; `test_work_source_parses_events`).
- `packages/observe/rust/src/scorecard.rs` (`gate_approved_count`, `total_interventions`, the intervention test).
- `packages/questions/rust/observe-kinds.json` and `docs/platform/questions/spec.md` section 7 (the
  `fgos.question.answered` record source: attrs `ref`, `via`, `by`).
- `apps/fgos-gateway/web/src/screens/TaskDetail.tsx` (the `gate-history` section and its comments about "no durable
  pending state") and `TaskDetail.test.tsx`; `fgos show --json` gains `gate` in phase 8.

## Footprint

Modify: `packages/work-state/rust/src/work_source.rs`, `packages/observe/rust/src/scorecard.rs`,
`apps/fgos-gateway/web/src/screens/TaskDetail.tsx`, `apps/fgos-gateway/web/src/screens/TaskDetail.test.tsx`.

## Requirements

1. `work_source.rs`: the `work.gate-approve` observation arm and its doc mention go; old events are no longer observed
   (they were self-declared and decided nothing).
2. `scorecard.rs`: human interventions count `asked + answered + gate answers`, where gate answers are
   `fgos.question.answered` records whose question ref is a gate ref (`work:<id>#<gate>` or `case:<run>#<step>`) and
   whose `via` is a human channel, read through the existing questions record source; the term from
   `work.gate-approved` goes. The scorecard output says once that the count's source changed on this release.
3. `TaskDetail`: the gate section shows `gate.pending` (each with its question id and a link to the S04 question) and
   `gate.granted` (channel, time) from the item's `fgos show` data; the comments about the missing pending state go.
   No new route; answering stays on S04.

## Steps

1. `work_source.rs` arm and test.
2. `scorecard.rs` term and test.
3. `TaskDetail` section and test; web build.

## Tests

| Retired | Now owned by |
|---|---|
| `work_source.rs` assertion on the `work.gate-approved` observation | same test, rewritten: an old `work.gate-approve` event yields no observation |
| `scorecard.rs` intervention test counting `work.gate-approved` | same test, rewritten to count a gate question's answer |
| `TaskDetail.test.tsx` gate-history case | same file, rewritten for `gate.pending` and `gate.granted` |

## Verify

```bash
cargo test -p fgos-work-state
cargo test -p fgos-observe
cargo clippy -p fgos-work-state -p fgos-observe -- -D warnings
cd apps/fgos-gateway/web && npm test -- TaskDetail && npm run build
```

Pass: green; `rg -n "gate-approve" packages apps -g '!**/contracts/**'` prints nothing.

## Risk

| Risk | L x I | Mitigation |
|---|---|---|
| Scorecard history drops old self-declared approvals | L x L | Stated in the scorecard output and the changelog fragment |
| The web package's test command differs from the one above | L x L | Use the scripts in `apps/fgos-gateway/web/package.json`; the pass condition is the screen test and the build |

## Rollback

`git revert` of the phase commit.

## Deviations (implementation, 2026-12-15)

- **Who judges a gate answer.** `fgos-observe` may not depend on a domain crate (`packages/observe/rust/tests/
  boundary_test.rs`), so the scorecard does not parse refs or routes. The host's question record source
  (`apps/fgos/src/wiring/metrics_sources.rs`, outside the listed footprint) does it with the door's own rules: a
  `work:<id>[#<gate>]` ref (`fgos_human_gate::subject::ref_form`) is projected as a `work` ref of the record, as a
  `plan:` ref already was, and every answered record carries a new bool attr `fgos.question.human_channel`
  (`fgos_human_gate::channel::is_human_route` over `via` and the attested answerer), declared in
  `packages/questions/rust/observe-kinds.json` (outside the footprint). The scorecard counts an answered record with a
  `work` ref and `human_channel: true` for that item; the harness reads the answered records from every record source
  that serves `fgos.question.answered`. Owning proofs: `scorecard.rs` `test_compute_work` (counts one human gate
  answer; a relayed answer, another item's and one with no Work ref do not) and the host's
  `a_question_joins_to_its_plan_or_work_item_by_ref_..._and_its_channel` (work ref and channel attr), extended in place.
- **`case:<run>#<step>` gate answers count for no item.** The work section is per Work item, and a Workflow step's
  gate names none; they stay visible through `fgos metrics query` on the question records.
- **The source change is said once** as `work.interventions_source` in the scorecard JSON (one string, not a warning
  per run).
- **Grant route on `fgos show`.** `gate.granted[]` now carries `via` (the answer's route) beside `source`, so the
  screen shows the channel: `src/verbs/state/read.mjs` `gateStateOfWork` (outside the footprint, one field); proof:
  `test/cli/fgos-read-3.test.mjs` gate case extended (owner grant with `--source gateway:owner` shows `source:
  answer, via: gateway:owner`).
- **Link to the S04 question.** The dashboard has no per-question route, and the phase adds none: `TaskDetail` takes
  an `onOpenNeedsAnswer` callback (`App.tsx`, outside the footprint, passes it) and each pending gate shows its q- id
  as a button that opens S04, where that question's row is answered. `GatesInfo` lost the
  `contextApprove/planApprove/validateApprove` records (`api/types.ts`, outside the footprint); `WorkDetail` gained
  `gate: {pending, granted}`.
- **Pass condition `rg gate-approve`.** Three lines remain on purpose: the rewritten `work_source.rs` test feeds an
  old `work.gate-approve` event to prove it yields no observation, the scorecard's `interventions_source` names what
  stopped being counted (requirement 2), and `apps/fgos-gateway/web/stitch-exports/review.html` is a design export
  snapshot, not product code.
- **Pre-existing red, not this phase:** `TaskDetail.test.tsx` "D17: CONTEXT renders the real WorkItem fields" expects a
  `tier-2` meta part that the screen stopped rendering when `tier` was retired (`733b0ecde4`); unchanged here.
- **For phase 12:** `docs/how-to/measure-a-real-case.md` (work section row) still says `gate-approved`; it should
  read "asked + answered + gate answers on a human channel".
