# Phase 6: Hard gate in lead and validating

Capability: `code:implement`. Wave 5, after phases 4 and 5. Acceptance criterion 7.

## Inputs

- VE-D3 (report plus a narrow hard gate; judge never blocks; no change to L5, land door or `release check`).
- `src/workflow/eval/` (phase 4), the `grader` field of `fgos.eval.trial` (phase 3), the judge kind (phase 5).
- Skill sources `core/skills/fgos-lead/SKILL.md`, `domains/coding/skills/fgos-coding-validating/SKILL.md`; driver discipline on findings and dispositions; `npm run build:skills` regenerates `.agents/skills/**`, `plugins/fgOS/skills/**`, `.claude/skills/**`.

## Files it may write

`src/workflow/eval/gate.mjs`, `test/workflow/eval/gate.test.mjs`, `core/skills/fgos-lead/SKILL.md`,
`domains/coding/skills/fgos-coding-validating/SKILL.md`, `.agents/skills/**`, `plugins/fgOS/skills/**`,
`.claude/skills/**`, `changelog.d/261201-2353-eval-hard-gate.md`.

## Steps

1. `gate.mjs`: from an eval run's trial records, emit findings: a case with `hardGate: true`, deterministic grading only, whose pass rate over k trials is below the suite's `passK` → `{blocking: true, dismiss: owner-only}`; every other drop (judge-graded, or not hard gate) → `{blocking: false}` with before/after scores against the last run on the base revision. `fgos eval run --json` carries these findings.
2. Lead skill: when the plan's diff touches a suite's `subjects`, run `fgos eval run --affected-by <base> --json`, record each finding with a disposition; a blocking finding is dismissed only by an owner answer (`fgos questions ask`), never by the lead.
3. Validating skill: the same rule at the planning gate for plans that change skills or rules.
4. `npm run build:skills`; never edit the generated copies by hand.
5. Test: one hard-gate deterministic case that drops (blocking) and one judge case that drops (non-blocking).

## Verify

`node --test test/workflow/eval/gate.test.mjs` passes; `npm run build:skills && git diff --exit-code .agents/skills plugins/fgOS/skills .claude/skills` is clean after the commit.

## Rollback

Revert the phase merge; skills return to their earlier text and `run --json` loses the findings field.
