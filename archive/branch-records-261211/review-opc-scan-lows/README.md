# Record of branch `review/opc-scan-lows`

Verdict: PORTED (the extra commit) and ARCHIVED (the rest)

- Tip: `d184840f7f5c876786b539c353e0791018a89e92`
- Dates: 2026-09-25 to 2026-10-26
- Commits not on main: 1321 (1444 counting merge commits)

This branch is `review/doc-git-one-door` plus one commit, `d184840f7f`: trust the config door by where `readConfig` resolves, and refuse template-literal dynamic imports in the one-door scan. The first half was already on main (the `callsConfigDoor` check, the lookalike fixture and test). The second half was missing and is carried to main as a small change with its test (`scripts/git-one-door-scan.mjs`, `test/scripts/git-one-door-declarations.test.mjs`, case "template-literal specifier"); the test fails without the fix and passes with it. The remaining 1320 commits are described in `../review-doc-git-one-door/README.md`.
The tip stays reachable through the annotated tag `archive/review-opc-scan-lows`.


## The 20 most informative commit subjects

- `6be0d6f34f` 2026-09-25 fix(unification): resolve Phase 01 review findings R1-R4 (asgn_pi_lead_phase01_op_007)
- `4b0dabe6f3` 2026-09-26 fix(unification): resolve Phase 01 re-review findings (git commit tree authority, worktree verification, truthful evidence)
- `737a267e3e` 2026-10-06 feat(docs): propose the minimum documentation constitution and claim-ledger schema with a validator
- `6b6ae6bcf0` 2026-10-06 feat(docs): require full governance metadata at promotion and classify proof payloads as evidence
- `3a3f546617` 2026-10-06 feat(scripts): reject lost claim ids, shared-claim owners and missing dispositions in the inventory gates
- `021288dc54` 2026-10-06 feat(scripts): add the platform alias table, its resolver and the candidate-status metadata check
- `0fc64f2493` 2026-10-06 fix(scripts): close the gaps a hostile review found in the conservation and retirement checks
- `ffd79539db` 2026-10-06 fix(docs-gates): reject scopes that match nothing, require platform owners and carry decisions onto registry gap rows
- `cfecd5aba6` 2026-10-07 feat(docs-gates): bind reviewed decisions to the target unit text and close the gap and file duplicate holes
- `d2ec8b96ab` 2026-10-07 feat(docs-gates): add the partial-carry disposition and block it in strict and cutover runs
- `5519051da4` 2026-10-07 fix(docs-inventory): merge short blocks into the neighbouring unit so no source line is outside every unit
- `6c23967e74` 2026-10-07 feat(docs-alias): resolve line and relative references, refuse unknown anchors and check fromPath anchors
- `b2c84cdb73` 2026-10-07 feat(docs-gates): close the partial-carry bypasses, harden the alias resolver and record the fix round
- `a63b507494` 2026-10-08 feat(docs-gates): close reverse units with committed independent classification receipts
- `3553347a60` 2026-10-14 feat(doc-decisions): lint ordinary review reports before commit with the gate's verdict-line rule
- `379e44239d` 2026-10-22 feat(runner): implement documentation-cutover write lease core, registry row, door verb, doctor
- `53b2b718f9` 2026-10-24 fix(test): await native land preparation in the lease race mocks and refresh runner identity pins
- `8e7c6ee934` 2026-10-24 fix(ownership): apply authenticated passage rebinds and read historical preimages from their pin
- `c3882df263` 2026-10-25 fix(records): fail the audit report only on drift the rebind check does not account for
- `d184840f7f` 2026-10-26 fix(git): trust the config door by where readConfig resolves, and refuse template-literal dynamic imports
