# Phase 2: Plan check warns on a legacy plan at the land gate

Capability: `code:implement`. Acceptance criterion 2 of `plan.md`.

## Inputs

- `plan.md` of this plan (Outcome item 2).
- `scripts/plan-contract-check.mjs`: `main` (the `--plan` branch prefixes every error of a legacy plan with
  `legacy plan:` and fails it; the `--all` branch fails a legacy plan only on its `legacyErrors`, a status that
  is not a plan-v1 value) and `checkPlanDir` (the `legacy`, `legacyErrors` fields).
- `test/scripts/plan-contract-check.test.mjs`: `--plan fails hard on a legacy plan and exits 2 on bad usage`,
  `--all fails on a legacy plan with a legacy or missing status ...`.
- `core/skills/_shared/plan-contract.md` section 1 (the two command lines) and section 5 (the land door runs the
  check).
- Backlog row p-eldzmhlkl5, section "Decision" (owner's direction (a)).

## Files it may write

- `scripts/plan-contract-check.mjs`
- `test/scripts/plan-contract-check.test.mjs`
- `core/skills/_shared/plan-contract.md`

## Steps

1. In `main`'s `--plan` branch, judge a legacy result exactly as the `--all` branch does: its `legacyErrors` are
   errors (exit 1); the missing marker is a `WARN <dir>: legacy plan: no contract: plan-v1 marker` line, not an
   error. A marked plan is checked as today. Reuse the `--all` branch's logic through one helper rather than a
   second copy (design principle 1).
2. Rename and extend the owning test `--plan fails hard on a legacy plan ...` to the new behaviour: a legacy
   `status: pending` plan still exits 1 with the `--all` error text, a legacy `status: draft` plan exits 0 with the
   WARN line, bad usage still exits 2. No new test file.
3. In `core/skills/_shared/plan-contract.md`, change the comment on the `--plan` command line and the "legacy"
   sentence in section 2 to say both modes warn on a legacy plan and fail only a legacy status; section 5 adds
   that a land dropping the marker is refused (phase 1). The generated render surfaces (`.agents/skills/**`,
   `plugins/fgOS/skills/**`, `.claude/skills/**`) are rebuilt by the land's `land.regenerate`; do not edit or
   commit them.

## Verification

`node scripts/run-tests.mjs test/scripts/plan-contract-check.test.mjs` passes, and
`node scripts/plan-contract-check.mjs --plan plans/261115-1501-rust-verb-migration-s4` (a legacy plan) exits 0
with one WARN line.

## Rollback

Revert the phase's squash commit; `--plan` fails legacy plans again.
