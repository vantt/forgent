# Closing report: plan 261129-0719-stop-wake-never-fire

Status: done, 2026-11-30, closed at the supervisor's direction. All nine phases are done. One `[core]` criterion
(8) is red on main because of a test from another plan; see below.

## Criteria

| # | mark | state | evidence |
|---|---|---|---|
| 1 | core | met | phase 1, `test/session-host/head-stop.test.mjs` |
| 2 | core | met | phase 3, `cargo test -p fgos-supervision --test keeper` |
| 3 | core | met | phase 3, `apps/fgos/tests/sleeping_lead_worktree.rs` |
| 4 | core | met | phase 4, `discussion_source` tests |
| 5 | core | met | phase 3, `sources` and `keeper` tests |
| 6 | core | met | phase 5, `portfolio` and `sources` tests |
| 7 | core | met | `reports/live-wake-check.md`: slept 13:37:30Z, `wakeAt` 13:39:28Z, live again 13:40:39Z by the watcher, nobody acting |
| 8 | core | red on main, not from this plan | last gate `c-190070-1796041030594` failed only `test/session-host/head-request.test.mjs` ("discussion ds-aaaaaaaaaa-q was not claimed (land-root-not-a-repository)"); re-run on main `b66aa774ff` at 13:41Z still fails the same way. It comes from plan `261130-0940-any-agent-row-and-planner-claim` (`37d624e6bb`) and is routed to its lead (supervisor event `bb12b89daa6ced4f`). |
| 9 | debt-ok | debt | the live wake opened fresh with the handoff (`wake.reason: provider-unknown`), not by resume |
| 10 | debt-ok | partly | OOM proven (kernel log `/var/tmp/r/0719-p7-kernel.txt`, 75 OOM lines on 2026-11-26, one an `fgos` process); orphan sweep and stuck loop need a live incident |
| 11 | debt-ok | partly | same report, items 2 to 4 |
| 12 | debt-ok | debt | urgent yield not delivered (`phase-06-urgent-yield.md`); branch `stop-wake-never-fire/p06` (`27f1659314`) kept unlanded as evidence |

## Named debt (for backlog rows; the secretary opens them)

- Urgent yield (criterion 12) not delivered.
- Wake resume (criterion 9): the live wake answered `provider-unknown`; the refused-resume proof is partly simulated;
  duplicate `copy_tree`; the secretary's `ownWorktree` resume always misses; leftover-home check after `seed-failed`.
- Phase 4 step 2: the coordination handoff as a record is not delivered; `settled()` walks the trunk history every
  tick; no test of the no-trunk error.
- Phase 3: the keeper's sleep of a live head has no production input; the secretary role is hardcoded; `collect_records`
  and `decide` use two clocks; the keeper writes no decision line a person can read after the fact.
- Phase 1: start window measured from `envelope.json` mtime; `STOP_WAIT_MS` and `CLOSE_WAIT_MS` not tied; a stop
  fails if the host op is unavailable; the network-namespace guard for `request-socket-unbound` needs a
  process-facts reader.
- Phase 5: no Rust-side validation of phase status; a live lead on an all-parked plan still holds a `maxLeads` slot;
  no test for an unreadable parked phase file.
- Phase 7: evidence items 2 to 4 need a live incident.
- Found in phase 9: `fgos watcher status` does not exist (the plan named it); the watcher unit leaves `fgos`,
  `bwrap` and `git` processes behind; `mailbox-sync` logs `operation-recovery-required` on every run.
- Execution infrastructure: both gemini pools quarantined; deepseek units die at the 10 MB output cap or timeout and
  leave finished edits uncommitted; a later round never commits paths dirty at launch; `fgos run` from a confined
  lead refuses `--resume` and prompt-less `--sync` and ignores `--sync` with a prompt; release-check checkouts are
  not removed and filled the disk once; mail from this lead fails `caller-unknown`.

## Cleanup

- For the supervisor to remove (`fgos worktree remove --delivered-to main` / merged-branch cleanup): branches
  `stop-wake-never-fire/p01`, `p01b`, `p02`, `p03`, `p04`, `p05`, `p05b`, `p05c`, `p05d`, `p07`, `p08`, `p08b`, each
  an ancestor of `origin/main`.
- Unmerged, kept, nobody deletes: branch `stop-wake-never-fire/p06` (`27f1659314`) and its worktree
  `/home/vantt/projects/forgent-worktrees/261129-0719-stop-wake-never-fire-p06` (evidence for criterion 12).
- Not this plan's: the discussion worktree `ds-aozqmqwk5h-stop-wake-never-fire` belongs to its shaper.
