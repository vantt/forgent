# Phase 7: The shipped gemini tiers name models agy serves

Capability: `code:implement`. Rows: `p-fgi5l7xhzn`, `p-xfydaawll4`.

## Facts

`core/config-standard/runner.yaml` (about :543-548) still names `gemini-3.8-flash-*` for every gemini tier, which agy
no longer serves; `packages/config/contracts/fixtures/repo-differences.v1.json` (about :265-285) gives reasons that
name 3.8. The owner showed agy accepting `gemini-4-hydrogen-{low,medium,high,xhigh}`. agy now also offers Neon,
Carbon and three Orchestrator models (p-xfydaawll4). This machine's `~/.fgos/config.yaml` (about :198) carries its own
gemini rows, outside the repository. Both gemini pools are on quota hold until 2026-12-08
(`plans/261204-1134-tiers-0-8-late-rows/reports/lead-261205-1041-closing-report.md`).

## Files

`core/config-standard/runner.yaml`, `packages/config/contracts/fixtures/repo-differences.v1.json`,
`packages/config/contracts/fixtures/registry-defaults.v1.json`, `packages/config/rust/tests/authoring_equivalence.rs`,
`packages/config/rust/tests/golden_migrate.rs`.

## Steps

1. Read `agy models` (and `agy --help` for an effort flag). Point the standard gemini cells at served ids: the
   hydrogen ids by effort tier, and Neon or Carbon in a tier only where agy's own list ranks them; pass effort as a
   flag instead of a name suffix only if agy accepts it.
2. Update the repo-differences reasons and the regenerated registry fixture to match.
3. Name in the closing report the `~/.fgos/config.yaml` gemini lines that override the standard on this machine; they
   are not edited.

## Verify

`cargo test -p fgos-config` passes; `rg -n 'gemini-3.8-flash' core/config-standard` finds nothing. Live half
(debt-ok): one gemini unit settles on the new ids after 2026-12-08.

## Rollback

Revert the phase commit.
