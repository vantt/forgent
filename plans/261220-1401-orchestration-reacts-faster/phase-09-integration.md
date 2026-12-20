# Phase 09: Integration: combined gate, checks and live proofs

Rows: all source rows. Capability: `code:test`.

## Inputs

- plan.md (criteria 12 to 14, Host steps), every phase file.
- `docs/platform/supervision/spec.md`: settled facts and decision history.
- `docs/platform/packaging-distribution/spec.md` at `b68db60b60` (p-f3vvnxyd43).

## Footprint

`plans/261220-1401-orchestration-reacts-faster/reports/**`, `docs/platform/supervision/spec.md`.

## Steps

1. On the plan branch with phases 01 to 07 merged (and 08, if it is done by then): `fgos coding verify --base main`, then
   `fgos release check --worktree <plan-branch worktree>`; `noNewRed` must be true.
2. Write `reports/checks.md`: p-f3vvnxyd43 (the spec section and commit), p-u7t6ws4ezy (`time fgos identity resolve
   <role>` three times on this machine), p-r3qqgwtcai (the trunk-transaction-only land commit that superseded it),
   p-ksba6jri66 (the phase 06 test).
3. Add the settled facts to `docs/platform/supervision/spec.md`: a record with no need carries a `hold` reason; a
   failed review waits its cadence; a plan holds a row only through `source:`; start refusals keep their message.
4. Land the plan branch (Host steps).
5. After a release carries the plan: record criteria 12 and 13 in `reports/live-proof.md` with unit run ids and the
   two metrics queries. A live proof not yet met at close is one named follow-up in the closing report.
6. Closing report `reports/closing.md` with `## Named debt` naming p-5qreqhts4k (who opens a case-run hop), and,
   when phase 08 is not done, p-cl3rqf4sdb and p-pyzphtk4ru (waiting on q-47nia23qni). Every row so named goes in
   `keepOpen` and lands on main before the plan is set `done`.

## Verify

`fgos release check --worktree <plan-branch worktree>` answers `noNewRed: true`; `fgos coding plan check
plans/261220-1401-orchestration-reacts-faster` passes.

## Rollback

Revert the land commit.
