# Phase 1: Propose takes its domain from the guide

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-5w4uk2axh5` (code part); scan defect D1.

## Inputs

- `plan.md` Outcome 1, criterion 1; the row (Done when).
- `src/workflow/propose-classify.mjs:25`: `TABLE_PATH = …'../../domains/coding/slice-kinds.yaml'`.
- `src/workflow/propose.mjs:163,192,219,220,222,232,380`: the coding activities `implement-item`, `validate-plan`,
  `judge-ambiguity` written as literals.
- The domain door: `src/util/domain-dirs.mjs` (`domainCatalog` :40, `readCompiledDomain` :63); the coding domain's
  `domains/coding/registry.yaml`, `compiled.json`, `slice-kinds.yaml` and `workflows/*.yaml` (read only).
- Measure: `plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md:13,101,142`.
- Tests: `test/workflow/propose-classify.test.mjs`, `test/workflow/propose.test.mjs`.

## Files it may write

`src/workflow/propose-classify.mjs`, `src/workflow/propose.mjs`, `test/workflow/propose-classify.test.mjs`,
`test/workflow/propose.test.mjs`, and its report. No new Node file.

## Steps

1. Read the slice-kind table through the domain door for the case's domain. If the compiled domain does not expose
   it, ask the lead to widen for `src/util/domain-dirs.mjs` (and the domain compiler) rather than reading by path.
2. Take the three activity names from the case's guide (the workflow definition already names its activities); a
   domain that declares none is refused by name.
3. Tests: coding gives today's proposal; a non-coding fixture domain uses its own table; a domain with none is
   refused by name.

## Verify

`node --test test/workflow/`; `node --test test/architecture.test.mjs`; the two `rg` checks of criterion 1. Pass
condition: criterion 1.

## Rollback

Revert the phase's merge commit.
