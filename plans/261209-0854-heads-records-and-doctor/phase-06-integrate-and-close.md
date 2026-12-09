# Phase 6: Integrate, full gate, close the rows

Criteria 10 and 11. Wave 3, after phases 1 to 5. Capability: `code:test`.
Owning proof: the full gate on the integrated tree is a wiring proof only; each behaviour has its owning test in its
own phase (design principle 8).

## Inputs

- Every phase's branch and result report under `plans/261209-0854-heads-records-and-doctor/reports/`.
- `plans/backlog/p-*-*.md` rows of the plan's `source`; the row `p-24dxhwq7zr` (the council cost follow-on, which
  stays proposed until the three record rows land, per its notes).
- `plans/261207-1719-speed-stability-umbrella/plan.md` (cites p-eiwz6yypdg) and
  `plans/261208-1033-full-gate-green-under-load/plan.md` (cites p-oltzcvhioi as source): read only.

## Footprint

`plans/261209-0854-heads-records-and-doctor/reports/closing.md` and the row files
`plans/backlog/p-oltzcvhioi-*.md`, `p-i3wtdpfeyk-*.md`, `p-eyasteoo6w-*.md`, `p-dy7wrhz5vr-*.md`, `p-pjg5arkr7q-*.md`,
`p-24dxhwq7zr-*.md`, `p-lkbkcthzmi-*.md`, `p-eiwz6yypdg-*.md`, `p-u4gmg3dqfx-*.md`.

## Steps

1. Merge the phase branches; regenerate files declared in `land.regenerate` after the merge. Check footprints did not
   drift (`fgos resource-check --plan plans/261209-0854-heads-records-and-doctor`).
2. Host step: ask for an idle machine, then `fgos release check --worktree <integration worktree>` on the combined
   tree (a branch that passes alone does not prove the merge). Also `npm test` and `cargo test --workspace` as the
   plan's criterion 11 requires.
3. Write `reports/closing.md` with a row-by-row table (row, disposition, fixing commit or evidence) and a
   `## Named debt` section that lists, by backlog id, every source row that stays open: p-eiwz6yypdg unless doctor
   reached 12 s, p-u4gmg3dqfx (the program board and the two drafts), p-oltzcvhioi if phase 3 was not landed. Add the
   same ids to `keepOpen` before the plan goes `done` (the check fails a `done` plan whose named debt is not listed).
   Dispositions to write: p-i3wtdpfeyk `done`, evidence commits `d06b613b3a` and `ee455dd153` and the two tests named
   in the plan's Prior art; p-eyasteoo6w, p-dy7wrhz5vr, p-pjg5arkr7q `done` citing phase 1's commit;
   p-lkbkcthzmi `done` citing `2c10a76a48` (log of reason and level), the spec and config lines already there and
   phase 2's report; then re-read p-24dxhwq7zr and either close it or note what remains of it.
4. The umbrella still cites p-eiwz6yypdg and the full-gate plan cites p-oltzcvhioi as source, so their closing lands
   would close rows this plan keeps open or settles. Do not edit those plans: raise one coordination-help (Host
   steps) asking the supervisor to tell their leads that this plan's closing report is authoritative for both rows.
5. Land machine: this planning machine has no supervisor or secretary. The owner (or the lead on the land machine)
   runs `fgos land` once at the checkpoint with phase code, reports, row edits and `status: done` together.
6. Pass condition: after the land `rg '^status:' plans/backlog/p-eiwz6yypdg-*.md plans/backlog/p-u4gmg3dqfx-*.md`
   still shows `proposed` (the kept rows), and the closed rows no longer do.

## Verify

`npm test`, `cargo test --workspace` and `fgos release check --worktree <path>` pass;
`node scripts/plan-contract-check.mjs --plan plans/261209-0854-heads-records-and-doctor` passes with `status: done`.

## Rollback

Revert the integration commits in reverse order; row files return to their previous status; reports stay as evidence.
