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
