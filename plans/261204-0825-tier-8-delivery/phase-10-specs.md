# Phase 10: The T8 specs say what the code is

Capability: `code:implement`. Wave 4, after phases 1-8. Scan items: supervision D1 and G4; work-state D-T8-1, D-T8-4,
DF3 and the DF6 spec pointer of this plan's gather.

## Inputs

- `plan.md` Outcome 10, criterion 13; phases 1-8 reports.
- `docs/platform/supervision/spec.md`: near 73 (hold codes lack `lead-role-unavailable`, which `wake.rs` near 536
  emits); near 114 and 121 (`(planned)` on files that exist); the behaviours of phases 1-4, 6 and 7.
- `docs/platform/work-state/spec.md:5-17` (no word of the frozen store; D-ADR0082 §6,
  `docs/platform/runner/decisions/h-36d872fbb0e5.md` near 2044).
- `docs/platform/documentation/subcomponents/document-identity/spec.md:8` and §14 (the retrospective writer is built;
  pkm `v0.7.0` vs `packages/documentation/rust/Cargo.toml:11` `v0.7.1`);
  `docs/platform/documentation/subcomponents/write-door/spec.md:8` and §12 (the pointer line exists:
  `core/instructions/documentation-door.md`).
- `docs/platform/distillery/spec.md` near 153-158 (points at the `.agents/` projection; the source is
  `core/skills/distill/`).
- `src/state/frontier.mjs:238` (names `entropy.mjs`, which does not exist).

## Files it may write

`docs/platform/supervision/spec.md`, `docs/platform/work-state/spec.md`,
`docs/platform/documentation/subcomponents/document-identity/spec.md`,
`docs/platform/documentation/subcomponents/write-door/spec.md`, `docs/platform/distillery/spec.md`,
`src/state/frontier.mjs` (the comment only), and its report.

## Steps

1. Supervision spec: add the hold code, drop the two stale marks, describe the behaviours phases 1-4, 6 and 7 landed.
   Include the plan frontmatter `keepOpen` list the land door honours on a plan close (a source row it names stays
   open; an entry that is not a backlog id in that plan's `source` refuses the close), the merged-branch deletion and
   its `branchDeleted`/`branchKept` answer, and the detailed `publish-failed` record phase 1 lands (the spec near 73
   still says `publish-failed:<code>`). Describe the pending-widen mechanism (owner q-neccnuzkdm B): `supervisor widen` records a pending widen in a
   machine-local store under the main checkout (`.fgos/runtime/pending-widens/`), `fgos supervisor footprint` answers
   the effective footprint (plan.md plus pending widens) that the land door, the run door and admission all read, and
   the phase's plan land writes it into `plan.md` once. Record the settled limit: the store is per machine, so a lead
   and the supervisor that admits plans are expected on the same machine; a lead that moves host widens again. Also fix the same `publish-failed:<code>` line in the generated supervisor
   skill's source only if phase 6 did not (`core/skills/fgos-supervisor/SKILL.md` is phase 6's file; name the gap in
   the report otherwise).
2. Work-state spec: the Implementation line says the store is frozen as history, citing the decision.
3. Document-identity and write-door: header lines and table rows match main; one pkm version.
4. Distillery spec: point at the skill's source. Ownership of the skill stays an owner pick.
5. Fix the comment in `frontier.mjs` to name what exists.
6. Follow the documentation write door (`fgos doc locate`) for each edit.

## Verify

`node --test test/scripts/doc-health.test.mjs`; `rg -n 'entropy.mjs' src/state/frontier.mjs` finds nothing. Pass
condition: criterion 13.

## Rollback

Revert the phase's merge commit.
