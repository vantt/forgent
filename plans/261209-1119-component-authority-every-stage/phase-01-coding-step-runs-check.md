# Phase 1: Coding step runs locate and check --diff

## Inputs

- `plan.md` of this plan: Prior art, decision P1, criteria 1 and 8.
- `domains/coding/skills/fgos-coding-implement/SKILL.md` (the locate line at about line 71; Step 3 Verify),
  `domains/coding/skills/fgos-coding-implement/references/verify-commit-and-iron-law.md`.
- `domains/coding/skills/fgos-coding-validating/SKILL.md` (Authority map review, about lines 105-120).
- `domains/coding/instructions/coding-verification-discipline.md` (rule unit read by every coding worker through the
  context engine).
- `core/skills/_shared/coding-worker-contract.md` Layer 2 rule 2 (Verify).
- `core/instructions/design-principles.md` principle 2 ("Checked by `test/architecture.test.mjs` against …").
- `docs/platform/component-authority/spec.md` §4 (what `check --diff` refuses and reports).

## Files it may write

`domains/coding/skills/fgos-coding-implement/**`, `domains/coding/skills/fgos-coding-validating/SKILL.md`,
`domains/coding/instructions/coding-verification-discipline.md`, `core/skills/_shared/coding-worker-contract.md`,
`core/instructions/design-principles.md`, `changelog.d/component-authority-coding-check.md`. Generated copies
(`.agents/skills/**`, `.claude/skills/**`, `plugins/fgOS/skills/**`, `AGENTS.md`, `.fgos/instructions/effective/rules.json`)
are rebuilt by the land's regenerate step; never edit them.

## Steps

1. `rg -n "authority check" domains core/skills core/instructions` to confirm no other coding text already names the
   check (one door: extend, do not add a second sentence elsewhere).
2. In `coding-verification-discipline.md` add one paragraph: when the unit's diff touches a coverage root of a project
   with a component authority model, run `fgos authority check --diff <base>` in the worktree before claiming done
   (`<base>` is the commit the unit's branch started from); a refused edge is fixed, or gets an `exceptions` line with a
   `reason` and the backlog row that removes it; where `authority: inactive`, skip and say so.
3. In `fgos-coding-implement/SKILL.md` Step 3 (and its reference file if it repeats the verify list) add the same step
   by pointing at the rule unit, not by copying it. Keep the existing locate line.
4. In `coding-worker-contract.md` Layer 2 rule 2 add one sentence pointing at the same rule unit.
5. In `fgos-coding-validating/SKILL.md`, where it checks the Authority map, add that a plan row with `at:` is judged by
   `check --plan` and the implementing unit runs `check --diff` (one line, pointing at the rule unit).
6. In `design-principles.md` principle 2 replace "Checked by `test/architecture.test.mjs` against
   `packages/component-authority/model/`" with "Checked by `fgos authority check` against the project's component
   authority model".
7. Add `changelog.d/component-authority-coding-check.md` per `changelog.d/README.md`.
8. Run `npm run build:skills` locally to confirm the sources render (do not commit the generated output unless the
   land regenerate does).

## Verify

```bash
rg -n "authority check --diff" domains/coding/skills/fgos-coding-implement/SKILL.md domains/coding/instructions/coding-verification-discipline.md core/skills/_shared/coding-worker-contract.md
! rg -n "test/architecture.test.mjs" core/instructions/design-principles.md
cargo test -p fgos --test authority_check
node scripts/run-tests.mjs test/architecture.test.mjs
```

Pass: each `rg` finds its line, the negated `rg` finds nothing, both test commands exit 0.

## Rollback

Drop the branch before land; after land, `git revert` the land commit (text only).
