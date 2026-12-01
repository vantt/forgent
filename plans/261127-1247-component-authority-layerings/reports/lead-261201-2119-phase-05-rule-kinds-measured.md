# Phase 5 report: rule kinds in report mode, measured

Branch `component-authority-layerings/p05`, landed as `27a12f7338`. The measure is
`reports/measure-layerings.md`; refresh it with `FGOS_LAYERING_REPORT=<path> node --test test/architecture.test.mjs`
(a plain test run writes nothing).

## Rounds

1. `be51d42ed6` (gemini): three rule kinds, edge readers, coverage, fixtures, report-mode tests, first measure.
2. Review fixes: gemini hit `provider-limit`, deepseek failed with no claim (`infra-exec-failed`); a `claude`
   round made the fixes but could not run the test (no host binary in its sandbox); a second `claude` round
   fixed the regression the next review found. Its run ended `verdict-inconclusive`, so the supervisor
   committed the test file as `fb2cf54c1f` (event `72c4bb4228a20220`). The lead ran the test and regenerated
   the report (below) and lands the report from the main checkout.

## Verify

Lead's run on the final test code with a host built from the worktree (`FGOS_HOST_BIN`, scratch target dir):
`node --test test/architecture.test.mjs` 107 of 108; the one failure is the A4 literal guard with
`git-addon-not-shipped` (native addon absent in the lead sandbox; the land gate ran with it and passed). A plain
run left `git status` clean.

## Stop rule

The first measure after the crate-edge fix reported 386 exception lines (stop triggered). The second review
showed it inflated: the fix round had dropped the guard that exempts edges leaving the outer value, so every
infra-to-infra edge counted. Corrected: `hexagon` port-wiring 483 as declared / 479 after re-rank, 173 files,
**145 exception lines (lower-bound estimate) against 150: clear**. No owner question. Because the figure is a
lower bound, phase 6 re-measures while it writes exceptions and stops for the owner if the real new lines pass 150.

## Review findings and dispositions

First review (`be51d42ed6`):

| # | Finding | Disposition |
|---|---|---|
| 1 | a plain test run rewrote the tracked report at a plan-id path | accepted; written only on `FGOS_LAYERING_REPORT` |
| 2a | `portWiring` named `infra` and `entry` | accepted; ends read from the layering's values |
| 2b | `domains/`, `core`, `domain` in the path-derived rule | rejected: the one path-derived rule is fixed in code (same as phase 4 finding 5) |
| 2c | edge set chosen by layering id | rejected: which reader feeds which layering is code; acceptance 3 names the pairings |
| 3 | three helpers copied | accepted; `doorText`, `resolvedRelativeImports`, `readRepoSource` reused |
| 4 | hexagon never saw Cargo crate edges | accepted; added |
| 5 | `#[cfg(test)]` fixture proved nothing | accepted; test-only file and negative assertion |
| 6 | stop rule counted files, not lines | accepted; `exceptionLinesNeeded` |
| 7 | no "how resolved" column | deferred to phase 6, which resolves each violation |

Second review (fix round):

| # | Finding | Disposition |
|---|---|---|
| A | infra-to-infra guard dropped, measure inflated (blocking) | accepted; restored |
| B | fixture lacked an infra-to-infra edge (blocking) | accepted; existing proof extended |
| C | `exceptionLinesNeeded` unproven, figure is an estimate | accepted; test added, report says lower bound |
| D | refresh line carried a plan path | accepted |
| E | value names in a doc comment | accepted; removed |
