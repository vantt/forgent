# Phase 3: Spec and changelog

Status: ready. Capability: code:implement. Decision: D1 (ds-aj3jnoasai). Criterion: 4. L5 question 6.

## Inputs
- `plan.md` "Outcome" and "Decisions taken in planning".
- `plans/discussions/ds-aj3jnoasai-merge-slot-hold-time/DISCUSSION.md` §6 (design and sequence diagram).
- `docs/platform/supervision/spec.md` "Lead to land" (:210), and its decision history section.
- `docs/platform/git/spec.md` (Land, retained Land candidates).
- `changelog.d/README.md`.

## Footprint
- `docs/platform/supervision/spec.md`, `docs/platform/git/spec.md`
- `changelog.d/261207-1400-branch-land-gates-outside-merge-slot.md`

## Steps
1. Follow the documentation write door: `fgos doc locate "a branch land holds the merge slot"` and grow the unit it
   returns; create no new document.
2. Supervision spec "Lead to land": replace "prepare (holding the target's merge slot, rank 20, across the gate)" with
   the new order: merge, regenerate and gate in an unslotted gate candidate on the tip T; take the slot, re-read
   T'; reuse rule decides re-merge and publish or release and regate; after 3 lost races, gate under the slot. Keep
   the paths-land sentence unchanged. Name `slotHeldMs` in the result JSON.
3. Supervision decision history: one entry for D1 citing the discussion (no new D-ADR number: D1 is a discussion
   decision inside the land door, no locked law changes).
4. Git spec: one paragraph on `gate_candidate` (no slot, no publishable chain, removed on drop, same builder as a Land
   candidate).
5. Changelog fragment: `- Changed:` a branch land runs its gates outside the merge slot and holds the slot only to
   re-read the tip, re-merge, push and publish; other writers wait seconds, not minutes.

## Verify
`node --test test/scripts/doc-health.test.mjs` passes, and `rg -n "across the gate" docs/platform/supervision/spec.md`
finds nothing.

## Rollback
`git revert` the phase commit.
