# Phase 15: Integration of the players plan

Depends on phases 2, 8, 11, 12, 13 and 14. Decisions: L5 (definition of done), design principle 7 (generated text is
regenerated from its source), D-ADR0086 (done means a closing gate against the branch point).

## Inputs

- `plan.md` (acceptance criteria, "Decided here", "Authority map") and every phase file of this plan.
- `docs/platform/supervision/spec.md`, `docs/platform/questions/spec.md`, `docs/platform/workflow/spec.md`,
  `docs/platform/runner/spec.md`, `docs/platform/run-supervisor/spec.md`.
- `changelog.d/README.md` (fragment scheme).

## Footprint

`docs/platform/supervision/spec.md`, `docs/platform/questions/spec.md`, `docs/platform/workflow/spec.md`,
`docs/platform/runner/spec.md`, `docs/platform/run-supervisor/spec.md`, `changelog.d/` (one new fragment),
`plans/261125-1125-orchestration-skeleton-players/`.

## Steps

1. The plan branch carries every phase commit in wave order (the lead merges parallel phases as they pass).
2. Update the specs, growing the unit that already carries each claim (`fgos doc locate`):
   - supervision: wake trigger and ref, the `signal` kind and route, the records read port (and drop the "until the
     records read port lands" note in its decision history), the optional wave;
   - questions: external answers through the signal route (§5.1);
   - workflow: the takeover check and the proposal intent (§7.8);
   - runner: the `job` invocation;
   - run-supervisor: the relay's `lead-run-outside-case` and the lead's workflow verbs.
   Record the plan's "Decided here" rows in each owning spec's decision history.
3. Confirm each Authority map row with `fgos coding authority locate`; every row maps to an existing component, so
   no `declare` is expected. One that does not locate goes to the owner as a question first.
4. One changelog fragment under `changelog.d/` (`- Added:` bullets): wake reasons, the signal route, the records read
   port, tool jobs, optional `wave`, the takeover check, the lead's refusal outside a case.
5. Close: phase rows and plan status through `fgos backlog set`, the closing report in `reports/`.

## Verify

The closing gate `fgos release check --worktree <plan worktree>` shows no new red against the branch point;
`fgos coding plan check plans/261125-1125-orchestration-skeleton-players` exits 0; every acceptance criterion of
plan.md has its named test passing.

## Rollback

Revert the integration commit. The phase commits stay individually revertible.
