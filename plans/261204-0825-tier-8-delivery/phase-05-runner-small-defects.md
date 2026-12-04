# Phase 5: Runner drops its two small defects and its stale doc

Parked: lane-pool-full, every code:implement unit refused start on 2026-12-04 (event e70b360f6a22eccc); lifts: supervisor

Capability: `code:implement`. Wave 1. Rows: `p-g7yn3j7q4x` (part 2 only; parts 1 and 3 are owner picks and the row stays
open); DF4 at `work-compat.mjs:45` (handed on by tier 7); scan-tier-7 DF5.

## Inputs

- `plan.md` Outcome 5, criterion 6.
- `src/runner/work-compat.mjs` near 45 (`stageSkill === 'fgos-coding-implement'`), near 159-160 (`skillForStep` may
  return null, so `skillPath` becomes `.claude/skills/null/SKILL.md`).
- The registry functions it already imports (`skillForStep`, `stepForPhase`, `resolveDomainName`).
- `docs/platform/runner/subcomponents/h-2e032393add1/spec.md` near 29 and 54 (Open Gaps lists settled items);
  `docs/platform/runner/spec.md` frontmatter (`updated: 2026-10-16`).
- Tests: `test/runner/work-unit-for.test.mjs` (owns `buildPrompt`), `test/runner/spawn-worker.test.mjs`.

## Files it may write

`src/runner/work-compat.mjs`, `test/runner/work-unit-for.test.mjs`,
`docs/platform/runner/subcomponents/h-2e032393add1/spec.md`, `docs/platform/runner/spec.md`, and its report.

## Steps

1. When the step has no skill, refuse by name (an error naming the domain, step and kind) instead of building a
   `null` path. Test it.
2. Replace the literal with the execute step's skill read from the registry (`skillForStep(domainObj, executeStep,
   kind)`); the coding result is unchanged. Test it.
3. Remove settled items from the subcomponent spec's Open Gaps; refresh the runner spec's frontmatter date and
   coverage to what was checked.

## Verify

`node --test test/runner/work-unit-for.test.mjs test/runner/spawn-worker.test.mjs`. Pass condition: criterion 6.

## Rollback

Revert the phase's merge commit.
