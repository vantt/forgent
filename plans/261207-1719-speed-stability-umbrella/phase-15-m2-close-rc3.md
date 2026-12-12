# Phase 15: M2 close, rc3 and plan close

Done 2026-12-12: gate green (release c-2708249), criterion 13 met by supersession on the owner's confirmation (reports/closing.md), rows closed in the closing land.

Integration of phases 12-14 and the plan's closing land. Capability: `code:test`.

## Inputs
Phases 12-14 landed; every `reports/*.md` of this plan; discussion §7 inventory.

## Footprint
`plans/261207-1719-speed-stability-umbrella/reports/closing.md`, and the row files of p-724nd5ouro, p-eiwz6yypdg,
p-nncz5kvdtl, p-sr2f5prpnl, p-hegep72cd2, p-mqxnwwhnf4, p-nr4c6h5oz2, p-6rrwwlke77, p-yiowsownsw, p-33ekaafjer,
p-hp7nru5cwz, p-52fegurlvx, p-3rqqbow2zp, p-du3gbevrs5, p-b74au44z64, p-izacbgl3ou, p-2rrz76g6lv under
`plans/backlog/`.

## Steps
1. Gates on the integration worktree: `npm test`, `cargo test --workspace`,
   `fgos release check --worktree <integration worktree>`.
2. Ask for rc3 (`fgos supervisor raise --kind coordination-help --ref plan:261207-1719-speed-stability-umbrella
   --reason "rc3: <tip sha>, release check <ticket>"`); record its digest on both machines.
3. Count p-du3gbevrs5's false wakes over 24 h on the installed release (debt-ok if 24 h has not passed).
4. Write `reports/closing.md`: rc digests, each §7 row and its disposition with the fixing commit, named debt for
   criteria 7, 12 and the 24 h count if open. Ask the secretary for the backlog rows of any named debt.
5. One closing land: row files set `done` with their fixing commits (p-du3gbevrs5 `e5833f6a2e`, p-b74au44z64
   `dd43f091f2`, p-izacbgl3ou and p-2rrz76g6lv this plan), `closing.md`, and `plan.md` `status: done`. This land is
   also the live proof of phase 7.

## Verify
Gates green; rc3 digest recorded; the closing land accepted in one commit; `plans/backlog.md` regenerated shows the
rows done.

## Rollback
`git revert` the closing land; code phases stay.
