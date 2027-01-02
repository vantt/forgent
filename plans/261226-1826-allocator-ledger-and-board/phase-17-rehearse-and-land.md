# Phase 17: Rehearse, land, close

Capability: `code:test`. Criteria: all on the landed tree; 8 is followed up live.

## Inputs
- The plan branch after phase 16, `passed`; `release-rehearsal.md`; `plan.md`, Host steps.

## Files
`plans/261226-1826-allocator-ledger-and-board/**`. A defect found by a stage is fixed in the files of phase 16.

## Steps
1. For each of stages 1, 2 and 3: ask the owner with `fgos questions ask` to open the session that runs it, naming the section of
   `release-rehearsal.md`, then park this phase on that question. A parked phase holds no lead awake.
2. When the answer says the stage was run, read its measures yourself, from the files the session wrote, against the stage's pass
   and stop conditions, and put them in `reports/`. A stop condition ends the rehearsal: fix on the branch, start again at stage 0.
3. Before stage 3, ask the supervisor for the two tiny plans and the pins (`plan.md`, Host steps).
4. After stage 3 passes, merge main once more, read what main changed in `tend_on_keep`, verify, and land the branch once. Main and the branch
   each added one doctor row (`strace-available` and `allocator-policy`), and both wrote the count 128, which git keeps without a conflict. The merged count is
   129, in `apps/fgos/src/wiring/doctor/mod.rs`, `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md` and
   `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`; prove it by counting the merged registry.
   Right after the land, `release.apply` goes back (`plan.md`, Host steps: the owner's session or the owner sets it, the supervisor lands it): the lead
   asks for it, since no head may change that key. Not before the land: a release of main would replace the trial build.
5. Closing report: name the follow-up of criterion 8, owner `supervisor`, due 24 hours after the release that carries this is
   active on both machines, and stage 4, which starts with that release. Ask the secretary for both rows.

## Verify
`fgos coding verify --base main --worktree <plan-branch worktree>` right before the land. Pass: `passed` is true and the reports of
stages 1 to 3 say pass.

## Rollback
During stage 3: `release-rehearsal.md`, Switching it off and going back. After the land: `plan.md`, Risks and rollback.

## Rehearsal runs
- Stage 1, 2026-12-30: the owner answered `q-sir2z37xjr` "Mở phiên chạy thử bước 1"; that answer covers this one run. It ran and did not
  pass: `reports/rehearsal-261230-1150-stage-1-verdict.md`. Phase 16 round 3 fixes the branch
  (`reports/rehearsal-261230-1200-round-3-brief.md`), then stage 0 and stage 1 run again, stage 1 with a new question to the owner.
- Stage 1, run 3, 2027-01-01, commit `31dc846f5c`: the owner answered `q-dmiknd3mnt` "Chạy ngay". It passed:
  `reports/rehearsal-270101-0943-stage-1-run-3-verdict.md`. It also found a slow keeper run under a hold, fixed in phase 16 round 4 before
  stage 2. Stage 1 is not run again as a whole; the lead measures the held run on the fixed commit.
- Stage 2, 2027-01-01, commit `ddf35fbcbe`, two virtual machines on fg-server2: the owner approved `q-sdku7jtqgx`. No stop condition, one pass
  condition not met: `reports/rehearsal-270101-1600-stage-2-verdict.md`. Phase 16 round 6 fixes two defects, then one full verify. Stage 2
  is not run again as a whole. Stage 3 stops at any keeper step over 60 s and measures the allocator step against the real origin.
- Stage 3, run 1, 2027-01-01, commit `a4152cb4ed` on fg-server2: the owner agreed to `q-5sobtwju4g` in the lead's chat. Stopped in part 2 by two keeper steps over
  60 s and taken back: `reports/rehearsal-270101-1928-stage-3-verdict.md`. Phase 16 round 7 fixes both, then one full verify, then run 2 with a new question.
  Run 2 goes by `reports/rehearsal-270101-2029-stage-3-run-2-brief.md`, commit `2c1d073764`.
  The owner question for run 2 is `q-afhuv22au6`. Phase 17 is parked on it.
