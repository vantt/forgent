# Phase 7: specs and changelog

## Context
Design section 10 and the corrections in `plan.md`. Use the documentation write door (`fgos doc locate`) before adding
text. `docs/platform/store/spec.md`, `docs/platform/git/spec.md`, `changelog.d/README.md`.

## Files owned
The two specs, one new file in `changelog.d/`. No code.

## Steps
1. Store spec: section 2 (window, period), 3 (owns `refs/fgos/window/*`), 5 (class, `period`, recorded form and why),
   9 (`dropped`), 11 (new subsection: ref names, snapshot, the one safety rule), 13 (gated prune; a ledger is pruned
   only with all its fold rules), 14 (way back skips window ledgers), 18 (limits: forked number below the window,
   mirror pushes, when space really returns), 19 (owning tests), one new decision-history entry with owner answers
   1-5. Mint its id with `fgos identity mint d-adr`; if it fails, report it rather than invent one.
2. Git spec section 4: the family row and leased delete. State that no fetch mapping is added.
3. Changelog: a component may now declare a window ledger; nothing uses it yet.
4. Write against the code as merged; re-check every claim after phases 3-6 land on the plan branch.

## Tests
Links and named test files exist; `fgos coding verify` doc checks in phase 8.

## Risk
Text written before the code settles drifts: finish last within its wave.

## Rollback
Revert.
