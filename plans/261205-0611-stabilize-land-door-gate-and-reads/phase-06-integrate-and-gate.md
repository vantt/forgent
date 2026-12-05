# Phase 6: Integrate, gate, close the rows

Done: closing check c-91790-1796503078690 green on afa4488796; closing report `reports/lead-261206-0338-closing-report.md`.

Capability: `code:test`. After phases 1-5 and 7-11.

## Files it may write

`plans/261205-0611-stabilize-land-door-gate-and-reads/reports/**`, `changelog.d/**`, and the backlog row files in the
plan's footprint.

## Steps

1. Merge the phase branches into one integration worktree; run `fgos release check --worktree <integration worktree>`
   (it is also the live proof of phases 2 and 3: doc-tests green on the shared build directory, the download test well
   inside its limit).
2. One `changelog.d/` fragment: a footprint-listed `.fgos/` file lands through the normal door; the release check's
   doc-tests and the fgctl download test no longer turn it red on a green tree; the timer and plain `fgos` resolve the
   same release; a confined shaper saves and lands its discussion through its own door.
3. Close each `source` row with its commit. If phase 2 stopped on the `release` recipe, p-q3vwjxfg6o stays open naming
   the owner question.
4. Closing report: debt-ok criteria recorded or named as waits; the owner list with reason and benefit (RUL104).

## Verify

The release check is green; `node scripts/plan-contract-check.mjs --plan plans/261205-0611-stabilize-land-door-gate-and-reads`
passes.
