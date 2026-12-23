# Phase 6: The lead follows the workflow it finds

Capability: code:implement

## Inputs

- Discussion §6 "Lead và phần đang nằm trong `fgos-lead`": the split table. It is the specification of this phase.
- `core/skills/fgos-lead/SKILL.md` **as it is on the refreshed plan branch**: plan `261223-0703` edits it too.
- `core/agents/lead.yaml`, `core/instructions/head-first-step-lead.md`, `domains/coding/AGENTS.md`, `deliver.yaml`.
- `packages/agent-start-context/rust/src/head.rs` and its contracts; `head_start_request` in
  `apps/fgos/src/wiring/head_session/start.rs`.
- Every hit of `git grep -n 'fgos-lead' -- core domains packages apps test docs/platform docs/reading-map.md`.
- `git show --stat 6943966d04 56b345b905`: what retiring a shipped skill touched.

## Files it may write

The footprint of phase 6 in `plan.md`.

## Steps

1. Write the removal table first: every paragraph, refusal code and fast-lane rule of `fgos-lead`, with its new home. General
   coordination (claim, resume tickets, propose, dispatch, evidence, lock and widen refusals, park, close) goes to
   `fgos-workflow`, in a reference when only a lead needs it. Worktrees, merging phases, refresh, land, diff review and land
   conflicts go to `domains/coding/skills/fgos-coding-delivering/`. What `domains/coding/AGENTS.md` already says becomes a pointer.
2. `fgos-coding-delivering/SKILL.md` stays near 10 KB: the per-wave work in the file, "Land refusals" and "Fast lane" in
   `references/`, each with a line that says when to open it. The prohibitions stay in `SKILL.md`.
3. `deliver.yaml`: the step skill is `fgos-coding-delivering`; the implement operations keep `fgos-coding-implement`. Run
   `npm run fgos:dev -- workflow compile`.
4. `lead.yaml`: skill `fgos-workflow`; `on_wake` keeps only the obligation not to end the turn idle, with no step order and
   no `done` written into a plan file. The first-step unit says: find the workflow of the bound plan in the domain's route
   table, read it with `fgos workflow show`, follow it. A plan that names no domain is resolved as `propose` does (phase 2), never assumed coding.
5. The head opening names its workflow: when the bound artifact has a route, the start request carries the workflow id and the
   opening gives the command `fgos workflow show <id>`. Without a route the opening is as today. Extend the start-request contract, not a
   second channel. One composer test, one wiring test.
6. Delete `fgos-lead`. Update `fast_lane.rs`, its fixtures, the observe README and query, the specs and the reading map.
7. `domains/coding/task-specs/fix-verify-red.md`: remove `land --test`; the land door refuses that flag.

## Verify

`cargo test -p fgos-agent-start-context -p fgos-supervision -p fgos-coding -p fgos-workflow`,
`node --test test/setup/packaged-definitions.test.mjs`, then `fgos coding test run --base <commit before this phase>`. Green except
rendered copies. `git grep -n 'fgos-lead' -- core domains packages apps` finds no live reference (a run label or an old fixture
is named in the commit). A reviewer checks the table row by row against the old file: no refusal code is missing.

## Rollback

Revert the phase commit.
