# Closing addendum: orchestration skeleton, players

Plan: `plans/261125-1125-orchestration-skeleton-players`. This addendum corrects the state recorded in
`lead-261218-1323-closing-report.md`, which was true when written and is out of date now. The closing report is left
as written; read it together with this note.

## What changed since the closing report

| Closing report said | State on 2026-12-18, checked against main and the work-item door |
|---|---|
| Phases 14 and 15 are "not pushed and not landed" on `plan/osp-p14` | Both are on main: phase 14 `2cff766ed6`, phase 15 `c3cb204414`. The local branch `plan/osp-p14` no longer exists. |
| Phases 14 and 15 and the plan stay `draft` ("owner rule") | The plan's own condition for holding them is met. `plan.md` and owner question `q-x6m4ptz4po` held phases 14 and 15 at `draft` until the lead-grant answer was recorded; the owner answered option A at 2026-12-18T04:47Z and it was acknowledged at 04:52Z, before the closing report was written. All six phase rows (8, 11, 12, 13, 14, 15) are now `done` in the work-item record and in the `plan.md` phase table, landed by the backlog checkpoint `5d209521a8`. |
| Step 5 of phase 15 (close phase rows and plan status) is left for the owner | Done through `fgos backlog set plan:<dir>#phase-<n> --status done`. The plan itself was already `done`. |

The closing report's phrase "owner rule while coding" is not stated in any plan, discussion or skill file that was
searched (the plan, `ds-yb4uz2p6hz`, `fgos-lead`, `fgos-cook`, the supervision spec). The only hold found is the
grant condition above. If the lead was told a separate rule in its brief, that rule has no written source here.

## Where the named follow-ups went

Each follow-up of the closing report has a backlog row.

| Follow-up | Row | Status |
|---|---|---|
| Signed signal entry, moved out with phase 2 | `p-jctgbaw444` | proposed; needs its own owner grant before ready |
| 1. A lead verifying its own slices (`--verify` refused) | `p-iebggzhqg6` | proposed; owner decision |
| 2. Approval inheritance across parallel phase worktrees untested | `p-tdbr3heele` | proposed |
| 3. Session-host section 8.9 verb table lacks the lead workflow rows | `p-ddnlv3ebgt` | proposed |
| 4. Periodic review brief reads keeper decisions from the event stream | `p-nn3g6o2jiq` | proposed |
| Not proven live: a confined lead opens and gates a case through the relay on an activated release | `p-msda3ux2m3` | proposed; opened 2026-12-18, it had no row before |

Items 1 to 4 are follow-ups found while building phases 14 and 15, not phases of this plan.

## Trunk red named in the closing report

The citation-drift check failure named there is fixed on main (`26f6c8cfb0`): the remaining findings were `D-ADR0096`
cited without a gloss in two backlog rows, and `node scripts/check-decision-citation-drift.mjs` reports no new
findings. Its tracking row `p-a35yslgjvu` is closed as `wontfix` with a reason naming that commit, because the work-item
door closes a row `done` only through a `done` plan that cites it, and the fix was landed directly. The two ADR-id
findings the closing report named in `p-jctgbaw444` and `p-mi3rofswm7` were already clean when checked.

## Changelog

The fragment `changelog.d/261218-1315-tool-job-player-and-lead-runs-in-cases.md` was consumed by the release
preparation for `v0.2.0-rc.44` (`05de3075b9`); its tool-job and lead-in-case entries are in `CHANGELOG.md`.

## Not checked

The `[core]` criteria evidence in the closing report was not re-run for this addendum. The test result recorded there
(one flake in `plan_check`, one load flake in `mailbox_body`) is as reported by the lead.
