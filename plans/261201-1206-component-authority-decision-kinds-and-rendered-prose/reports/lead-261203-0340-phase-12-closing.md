# Plan 261201-1206 closed: all four criteria met, the full gate is green

## Status

Phases 10, 8 and 12 are done, so the plan is done. The full gate passed on the merged tree, main tip
`85a14521ca`. Since that tip, main has changed only plan and backlog files.

## What ran

1. Phases 10 and 8 landed on main earlier, in wave order. Main is the merged tree, and the integration worktree
   `forgent-worktrees/261201-1206-...-p12b` sits at its tip `85a14521ca`.
2. Gate `c-4439` was red on one test: `test/scripts/mailbox-live-confined.test.mjs:295`, the orphan sweep timing
   test. That test is outside this plan's footprint. The supervisor unparked the phase and asked for a rerun.
3. Gate `c-1689-1796242125011` ran from 20:08:45Z to 20:40:08Z on tip `85a14521cafab49d623e130452e265e682f5627c`:
   - `npm test -- --test-concurrency=6`: exit 0;
   - `cargo test --workspace`: exit 0;
   - `green: true`.

   The flaky test passed this time, so no coordination-help was raised.

## Criteria

| # | Criterion | Evidence | Result |
|---|---|---|---|
| 1 | Prose uses the new vocabulary, the Work/Domain gap is closed, no render drift | `fgos authority render --check` on main: `drift: []`. Prose edits: `reports/phase-08-worker-report.md` (component-boundary §4, vision §6 Known gaps, reading-map). | met |
| 2 | Decision kinds are retired. Scopes come from component rows, old ids resolve, principle 7 is reworded, and the two docs rows are merged | `packages/component-authority/model/` has no `decision-kinds.yaml`. The remaining `rg` hits for `DecisionKind`, `decision-kinds.yaml` and `decision-kind` are refusal tests (`model.rs` and `apps/fgos/src/wiring/authority.rs`). `core/instructions/design-principles.md:43` has the new principle 7 wording. `fgos authority locate enduser-docs-authoring` returns `learning-docs-registry` first, by alias. The `cargo` and `node --test` proofs run inside the green gate. | met |
| 3 | `architecture-map.md` renders one section per layering between guarded markers, and a unit test proves it | `docs/platform/architecture-map.md:60` has the `generated:component-authority:architecture-map-layerings` marker. `render --check` is clean. The unit test is in `render.rs` (phase 8 report), and it ran in `cargo test --workspace`. | met |
| 4 | `npm test` and `cargo test --workspace` are green on the merged tree | Gate `c-1689-1796242125011`: `green: true`. | met |

## Cleanup

The supervisor will remove two worktrees: the integration worktree `-p12b` and the old phase worktree `-p10`
(branch `.../p10`, tip `7446df3d5a`). The `-p10` worktree was kept when phase 10 landed.

## Open questions

None.
