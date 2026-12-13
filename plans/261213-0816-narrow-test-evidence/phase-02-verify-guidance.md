# Phase 2: Verify text names the affected tests

Make every place that tells a phase or a unit what to run say: its own tests plus the project's affected-test
command; whole suites only at release. Plan: [plan.md](plan.md), criterion 6.

## Inputs

- `core/instructions/ready-plan-runs-unattended.md` ("Done means others can rely on it", D-ADR0086: the closing gate
  proves no new red against the branch point; whole-suite certification of trunk stays at release).
- `domains/coding/instructions/coding-verification-discipline.md` (already: full suite only at declared gates).
- The places to change (read each fully first):
  - `core/skills/_shared/plan-contract.md` section 4, "Phase file", item 4 ("the verify command and the pass condition");
  - `core/instructions/definition-of-done.md` question 5;
  - `domains/coding/task-specs/implement-item.md` "Verify-template" (line 22: "`npm test`, or a narrower scoped command");
  - `domains/coding/instructions/coding-verification-discipline.md` (the "Work verify/reverify" gate wording);
  - `domains/coding/skills/fgos-coding-planning/references/verify-sync-and-gap.md` (split root synced to `npm test`);
  - `domains/coding/skills/fgos-coding-implement/references/return-mechanics.md` line 6 (describes verify as
    "often `npm test && ...`").
- `docs/how-to/use-fast-test-feedback-commands.md` (what the selector does; phase 1 edits it, read only here).
- `changelog.d/README.md` (fragment format).

## Footprint

The six files above, plus `changelog.d/261213-0816-narrow-test-evidence.md`. The generated copies
(`plugins/fgOS/skills/**`, `.claude/skills/**`, `.agents/skills/**`, `AGENTS.md`,
`.fgos/instructions/effective/rules.json`) are rebuilt by `land.regenerate`; never hand-edit them.
Not in footprint: `core/skills/fgos-lead/SKILL.md` (sibling plan; the handoff sentence is in plan.md).

## Steps

1. Rebase on `origin/main`. Write one sentence for the plan contract's phase-file item 4: the verify names the
   phase's own tests and the project's affected-test command (in the fgOS repository
   `node scripts/test-affected.mjs run --base <branch point>`); a project without such a command names its narrow
   test files; never the whole suite (`npm test`, `cargo test --workspace` or a project's equivalent) inside a phase,
   which runs at release and in the closing gate's own selection.
2. Definition of done, question 5: keep the six questions and one-proof text; say the proof per change is the
   affected tests plus the change's own tests, the closing gate is `fgos release check --worktree` against the branch
   point (D-ADR0086), and `npm test` plus `cargo test --workspace` green certify trunk at release. Change no other
   question.
3. Coding task spec and verification discipline: the default unit `verify` is the unit's own tests plus the
   project's affected-test command; the whole suite is a declared gate at release, not "Work verify/reverify".
4. `verify-sync-and-gap.md`: a split root's synced verify becomes the project's affected-test command over the
   merged children (in this repo `node scripts/test-affected.mjs run`), with the whole-suite command only where the
   project has no affected-test command. Update the "Cases" list to match.
5. `return-mechanics.md`: say verify runs the item's verify command (the affected tests by default), keeping the
   backgrounding advice; drop the "often `npm test && ...`" claim.
6. Write the changelog fragment: `- Changed: a phase and a unit verify with their own tests and the project's
   affected-test command; whole suites run at release ...` (one bullet).
7. `npm run build:skills` locally to confirm the generated copies change only by these edits; do not commit them
   (the land regenerates them).

## Verify

```sh
grep -rn "npm test\|cargo test --workspace" core/skills/_shared/plan-contract.md domains/coding/task-specs/implement-item.md domains/coding/instructions/coding-verification-discipline.md domains/coding/skills/fgos-coding-planning/references/verify-sync-and-gap.md
grep -ln "test-affected\|affected-test" core/skills/_shared/plan-contract.md core/instructions/definition-of-done.md domains/coding/task-specs/implement-item.md domains/coding/instructions/coding-verification-discipline.md domains/coding/skills/fgos-coding-planning/references/verify-sync-and-gap.md
node scripts/run-tests.mjs test/skills/ test/scripts/check-decision-codes.test.mjs
node scripts/plan-contract-check.mjs --plan plans/261213-0816-narrow-test-evidence
```

Pass: the first grep shows the suite commands only in sentences that place them at release or as the no-selector
fallback; the second lists all five files; the skill tests and the plan check pass.

## Rollback

Revert the phase's merge; the land regenerates the generated copies back.
