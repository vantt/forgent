# Phase 1 report: coding step runs `authority check --diff`

Edited (text only): `coding-verification-discipline.md` (new paragraph: run `fgos authority check --diff <base>`; refused edge fixed or given an `exceptions` line with reason and backlog row; `authority: inactive` skips), `fgos-coding-implement/SKILL.md` Step 3 (points at the rule unit; locate line kept), `coding-worker-contract.md` Layer 2 rule 2 (one sentence pointing at the rule unit), `fgos-coding-validating/SKILL.md` (`at:` row judged by `check --plan`, unit runs `check --diff`), `design-principles.md` principle 2 (names `fgos authority check` and the project model; no `test/architecture.test.mjs`), `changelog.d/component-authority-coding-check.md`.
The implement reference file `verify-commit-and-iron-law.md` does not repeat the verify list, so it is unchanged. Step 1 `rg` found no other coding text naming the check.

Verify:
- `rg "authority check --diff"` finds the SKILL.md, rule unit and worker contract: pass.
- negated `rg test/architecture.test.mjs` on design-principles: pass.
- `npm run build:skills`: sources render (24 plugin skills mirrored, AGENTS.md and rules.json regenerated); generated output reverted afterwards.
- `cargo test -p fgos --test authority_check`: 5 passed, 0 failed (includes the linked-worktree refusal test).
- `node scripts/run-tests.mjs test/architecture.test.mjs`: 86 tests, 86 pass, 0 fail.
