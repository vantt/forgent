# Phase 1: The coding domain writes scope-fidelity and plan-defect records

Capability: `code:implement`. Wave 1. Rows: `p-asahmbn2zs` (m4), `p-radcgp44uv` (m5).

## Inputs

- `plan.md` Outcomes 1-2, criteria 1-3; the two rows (Done when).
- `domains/coding/observe/definitions/m4-scope-fidelity.query.json` and `m5-plan-defects.query.json` (each `requires`
  its kind and carries an `unmeasured` reason row that names "backlog row opened by phase 16").
- `apps/fgos/tests/driving_definitions.rs:343-365`: the loop asserting `kind-undeclared` for m2-m6 and the reason
  text; the fixture root at `:48-80` (`test/fixtures/observe/driving/`, units and `plan-status.jsonl`).
- Observe spec `docs/platform/observe/spec.md:122-128` (kinds load order; the write door `fgos metrics record --json`,
  fail-open); the shape of a kinds file: `test/fixtures/observe/record/payload/domains/coding/observe/kinds/coding.json`
  (`observe-kinds.v1`).
- `domains/coding/skills/fgos-coding-driving/SKILL.md` (where a phase's scope is checked against its footprint) and
  `fgos-coding-validating/SKILL.md` (where plan defects are found); neither names Observe today.

## Files it may write

`domains/coding/observe/kinds/**`, `domains/coding/observe/README.md`, the two definitions above,
`domains/coding/skills/fgos-coding-driving/SKILL.md`, `domains/coding/skills/fgos-coding-validating/SKILL.md`,
`apps/fgos/tests/driving_definitions.rs`, `test/fixtures/observe/driving/**`, and its report.

## Steps

1. Add one `observe-kinds.v1` file under `domains/coding/observe/kinds/` declaring `fgos.plan.scope.checked`
   (subjects `plan`, `phase`; an outcome attr such as in-scope/out-of-scope) and `fgos.plan.defect.found` (subject
   `plan`; a defect-class attr). Use the shared names of `observe-names.json` where one exists.
2. In the driving skill, at the step that checks a phase's changed files against its footprint, name the exact
   `fgos metrics record --json -` call (one record per checked phase, refs `plan` and `phase`). In the validating
   skill, at the step that lists plan defects, name the call (one record per defect, ref `plan`). Say the write is
   fail-open and never changes the step's result.
3. Drop the `unmeasured` reason row from the two definitions if the engine no longer needs it once the kind is
   declared; keep the README's measure list true.
4. Add fixture records for one plan (and two phases) the way the test's other sources are fixtured, and change the
   test: m4 and m5 leave the `kind-undeclared` loop and get count assertions per plan (and phase for m4). m2, m3 and
   m6 stay as they are.
5. Check that the release payload carries `domains/coding/observe/kinds/` (the Observe spec says it loads
   `domains/**/observe/kinds/*.json`); if a staged payload does not, stop and report it (see plan Risks).

## Verify

`cargo test -p fgos --test driving_definitions`; `git diff --stat <base> -- packages/observe` is empty. Pass condition:
criteria 1 and 2. Criterion 3 is recorded in phase 4.

## Rollback

Revert the phase's merge commit.
