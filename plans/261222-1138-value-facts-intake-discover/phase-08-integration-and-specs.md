# Phase 8: Integration, specs and closing

Runs on the plan branch where the phase branches were merged: record the decisions where they live, and re-run the closing gate on the combined tree.

## Inputs

- All earlier phase reports and commits; `plan.md` decisions D1 to D8.
- `docs/platform/work-state/spec.md` (the value-facts section and the classification paragraph of the one-value-order decisions; decision history section), `docs/platform/choice/spec.md`.
- `changelog.d/README.md` for the fragment scheme.
- Rule `documentation-door`: find the unit that carries each claim with `fgos doc locate`, grow it, request admission.

## Files this phase may write

`docs/platform/work-state/spec.md`, `docs/platform/choice/spec.md`, `changelog.d/261222-1138-value-facts-intake-discover.md`, `plans/261222-1138-value-facts-intake-discover/reports/closing.md`

## Steps

1. In the work-state spec: replace the paragraph that describes the sweep verb by the new flow (intake, discover, exploring, shared fragment); add the decisions D1 to D8 to its decision history with their reason, and mark the earlier classification decisions (the sweep verb and its three kinds) as superseded by name.
2. In the choice spec: the four row kinds with their built-in options, the `options-missing` reason, and the settle measure of the model against the skills.
3. Add one changelog fragment (a user of fgOS sees the new intake behaviour and the removed verb).
4. Write `reports/closing.md`: what each criterion's evidence is, the named debts (tier below 80 percent if so; the first-run proof criterion 10 with its owner), and the backlog rows that stay open.
5. Run the closing gate: `fgos release check --worktree <plan branch worktree>`; its answer must show no new red against the branch point; red that also fails at the branch point is trunk red, owned by the rows already opened for it.

## Verify

`fgos release check --worktree <path>` shows `noNewRed`; `fgos coding plan check plans/261222-1138-value-facts-intake-discover` passes; `rg -n "backlog classify|value_classify" docs/platform` finds only the superseded-decision note, which does not spell the deleted file name.

## Rollback

`git revert` of the phase commit; the specs return to the earlier text.
