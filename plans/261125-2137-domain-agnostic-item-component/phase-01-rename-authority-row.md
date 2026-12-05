# Phase 1: Rename the work-state row to work-item

Status: ready. Capability: code:implement. Decisions: D34, row 41, round 43 (no new component, no new decision kind).

## Inputs
- `plans/discussions/ds-3in4yb5thk-work-item-record/DISCUSSION.md` D34 and §6 "Components".
- `packages/component-authority/model/components.yaml` (row `work-state`, about line 605).
- `docs/platform/architecture-map.md`, `docs/platform/README.md`, `docs/platform/component-boundary.md` (each names the row or `packages/portfolio`).

## Footprint
- `packages/component-authority/model/components.yaml`
- `docs/platform/architecture-map.md`, `docs/platform/README.md`, `docs/platform/component-boundary.md`

## Steps
1. Rename the row id and canonical to `work-item`; add `work-state` to its aliases and keep `decision-kind:work-state`.
2. Narrow `meaning` and `summary` to the record: identity, structured facts in the Event Store, the `fgos backlog` door, the view and its queries, the status and stage design; drop "lifecycle engine", "claim/return" and "human gates" (gates are `questions`', steps are `workflow`'s).
3. Add `packages/work-item/` to `paths`; keep `src/state/` with an exception note naming backlog row p-ldv3buicjb for the unrelated stores and "frozen Work store, deleted by the last of sets A, B, C" for the rest.
4. Repoint every `work-state` row reference that names the component (not the decision kind) in the model's other rows and the three docs files.
5. Run `fgos authority model` and `node --test test/architecture.test.mjs`.

## Verify
`fgos authority locate "work item record"` returns `work-item`; `fgos authority locate "work-state"` still resolves to it through the alias; `node --test test/architecture.test.mjs` passes.

## Rollback
`git revert` the phase commit.
