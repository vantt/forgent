# Phase 9: Integrate

Merge the phase branches, prove the combined tree, and leave the follow-ups with their owners.

Capability: `code:test`.

## Inputs

- Every phase branch; `reports/measure-layerings.md`, `reports/measure-layerings-after.md`, `reports/area-mapping.md`.
- `changelog.d/README.md` (fragment scheme).

## Files this phase may write

`changelog.d/261127-1247-component-authority-layerings.md` and `reports/closing.md` of this plan.

## Steps

1. Changelog fragment: other projects' models with `layer`, `tier` or `source` are refused by
   name and must rename to `hexagon`, `stack`, `paths`; layerings are declared in `layers.yaml`;
   `declare` now needs every declared layering and a `summary`; `locate` answers four layerings;
   an open backlog row's `area` must be a component id, alias or `unplaced`, and a new plan needs a
   footprint at every status.
2. Host step (lead): `fgos release check --worktree <integration worktree>`; plus `npm test` and
   `cargo test --workspace` on the same tree.
3. `reports/closing.md`: acceptance criteria 1-5, 7-14 and 17 each with its evidence (6, 15 and 16 moved to plan
   `261201-1206-component-authority-decision-kinds-and-rendered-prose`); the `area` mapping counts per tier from
   `reports/area-mapping.md`; the measure before and
   after; the list of named-debt exceptions (component, reason).
4. The backlog rows the discussion asked for already exist (p-glsrogszi7 `MODEL_DIR`,
   p-3kjg52xfaa `src/util/`, p-c6au2dlxpt runner split, p-kconyfduxm step B, p-xtgvunuvxy
   CAS-D26 cleanup); `closing.md` links them. Ask the secretary (`fgos supervisor raise --kind
   coordination-help`) to open one row per other mixed-role component left as named debt
   (CAS-D10), if any. No head writes `plans/backlog.md`.

## Verify

`fgos release check --worktree <integration worktree>` passes; `npm test` and
`cargo test --workspace` green. Pass: all three, and `closing.md` maps every criterion.

## Rollback

Revert the integration merge; phases revert in reverse wave order.
