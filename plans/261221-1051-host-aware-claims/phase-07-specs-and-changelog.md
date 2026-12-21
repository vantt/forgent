# Phase 07 — Specs and changelog

Discussion V6 and §6; criterion 7 (`[debt-ok]`).

## Inputs

- The merged code of phases 01-06 on the plan branch.
- `plans/discussions/ds-czb3fvckeo-host-aware-claims/DISCUSSION.md` §3 V6 (stale spec facts) and §6.
- The documentation write door (`fgos doc locate`), `changelog.d/README.md`.

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. `docs/platform/work-state/spec.md`: claim ref fields, epoch, signature, handoff, takeover, release on
   `done`/`withdrawn`, pin and hint facts; remove "No takeover" and the "parentless" claim wording.
2. `docs/platform/supervision/spec.md`: one supervisor per machine is valid; queue/done by owner machine; takeover in
   the tick; remove the old `land --paths` frontmatter claim mechanism.
3. `docs/platform/identity/spec.md`: presence ref and observer-clock staleness, `machine retire`.
4. `docs/platform/questions/spec.md`: successor filter by asker machine now implemented.
5. `docs/platform/land/spec.md`: `claim-lost`.
6. `core/skills/_shared/plan-contract.md`: `host` is a fact written through `backlog set --host` and rendered into
   the frontmatter; the hint `preferHost` is a record fact only, never a frontmatter key; regenerate the renders with `npm run build:skills` (never hand-edit `.agents/skills/**`,
   `plugins/fgOS/skills/**`, `.claude/skills/**`).
7. Decision history: add the narrative of D1-D5, V20, V21 to the owning specs' "Lịch sử quyết định" sections per
   `docs/platform/governance.md#decision-scope-to-holder-table`.
8. One `changelog.d/` fragment per user-visible behaviour: `claim-lost` on land, pin/hint flags, handoff/takeover,
   `identity presence`/`machine retire`, per-machine supervisor queue.

## Verify

`fgos coding verify --base <branch point>` (citation drift and the plan contract included); pass when green.

## Rollback

Revert the phase commit.
