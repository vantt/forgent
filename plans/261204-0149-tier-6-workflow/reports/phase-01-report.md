# Phase 1 report: propose takes its domain from the guide

Status: DONE_WITH_CONCERNS (one caller outside the write scope needs a one-line change; see Concerns)

## Steps taken

1. `src/workflow/propose-classify.mjs`: the `domains/coding/slice-kinds.yaml` path is gone. New `sliceTableFor(domain, { payloadRoot? })`
   finds the domain through `domainCatalog` (`src/util/domain-dirs.mjs`) and reads `<domain dir>/slice-kinds.yaml`; a domain
   the payload lacks, or one with no table, is refused by name (`slice-table-missing`). `loadSliceTable` now requires `tablePath`;
   `classifySlice` requires `table` (no coding default; `defaultSliceTable` removed).
   The compiled domain does not expose the table, but the catalog entry names the domain directory, so no widening of
   `domain-dirs.mjs` was needed.
2. `src/workflow/propose.mjs`: the domain is the first segment of the guide id; the table comes from `sliceTableFor`.
   The three activity names come from the guide through `activityRolesOf(guide)`: implement is the writing activity that runs
   a pattern and produces a milestone; validate is the read-only reviewed activity that produces a milestone; judge is the first
   read-only solo activity that produces a milestone from the guide's first milestone. A role the guide lacks is refused by name
   (`guide-activity-missing`). The request-only path (`proposeFromRequest`, no guide) uses the domain of `DEFAULT_GUIDE`.
3. Tests: `propose-classify.test.mjs` gets the coding table via `sliceTableFor('coding')`, plus a case where a fixture domain uses its
   own table and a domain with none (or absent) is refused by name. `propose.test.mjs`: guide fixture now declares milestones, entry and
   produces; new cases: renamed activities are followed, unknown domain refused (`slice-table-missing`), three missing activities named,
   non-coding fixture domain classifies with its own table while coding gives today's result (all existing coding-proposal cases unchanged).

## Test output

- `node scripts/run-tests.mjs test/workflow/propose-classify.test.mjs test/workflow/propose.test.mjs`: 42 tests, 42 pass.
- `node scripts/run-tests.mjs test/architecture.test.mjs`: 102 pass, 0 fail (`domain-scope` report measures the real tree, 0 violations in workflow paths).
- `node scripts/run-tests.mjs test/workflow/*.test.mjs`: 443 tests, 385 pass, 58 fail. Failures sit in 14 other files
  (units-runner, playbook-proposer, workflow-runner-*, conductor-case, ...). They spawn `bin/fgos.mjs` as a child, which refuses with
  `git-addon-unavailable: addon not shipped on this channel` in this sandbox (reproduced directly with `node bin/fgos.mjs workflow start ...`).
  I did not run the base commit to compare, so "pre-existing" is inferred from that cause, not measured.
  One failure is mine: `propose-validate.test.mjs` "over the real repository" (see Concerns).

## Criterion 1 checks

- `rg -n 'domains/coding' src/workflow`: no output.
- `rg -n "'implement-item'|'validate-plan'|'judge-ambiguity'" src/workflow/propose.mjs`: no output.
- Non-coding fixture domain test and coding-as-today tests: pass (above).
- `test/architecture.test.mjs`: passes, `domain-scope` clean.
- `node --test test/workflow/` as a whole is not green here because of the addon-staging child-process failures above plus the one caller below.

## Concerns

`test/workflow/propose-validate.test.mjs:314,316,321` calls `classifySlice({ writes, listFiles })` with no table; it relied on the
coding default this phase removes, and fails with `Cannot read properties of undefined (reading 'rules')`. The file is outside this
phase's write scope. Needed change: import `sliceTableFor` and pass `table: sliceTableFor('coding')` at those three calls (listed in needsWrites).
Not fixed here, so the suite stays red on that one case until the lead widens the scope.

## Fix round

1. `test/workflow/propose-validate.test.mjs`: imports `sliceTableFor`; the three `classifySlice` calls pass `table: sliceTableFor('coding')`.
2. `src/workflow/propose.mjs` `activityRolesOf` now returns every matching activity per role. More than one match refuses by name
   (`guide-activity-ambiguous`, naming the role and activity ids). For judge, both coding guides carry two solo read-only activities
   entering at the first milestone (`judge-ambiguity`, `lock-decisions`); the unique rule is the guide's own `decisions` entry at that
   milestone: when exactly one candidate is named in its `should`, that one is the judge (`judge-ambiguity` in both coding guides today).
   If the guide names none or both, the judge stays ambiguous and is refused. validate and implement are unique in both coding guides
   without narrowing. Guides unchanged. Test added in `propose.test.mjs` (ambiguous implement, ambiguous judge, judge narrowed by decision).
3. `domainCatalog` entries carry `sliceKindsPath`; doc comment and `domain-dirs.test.mjs` updated; `propose-classify.mjs` uses
   `entry.sliceKindsPath` and drops `TABLE_FILE`.

Test: `node scripts/run-tests.mjs test/workflow/propose-classify.test.mjs test/workflow/propose.test.mjs test/workflow/propose-validate.test.mjs test/util/domain-dirs.test.mjs test/architecture.test.mjs` → tests 175, pass 175, fail 0.
