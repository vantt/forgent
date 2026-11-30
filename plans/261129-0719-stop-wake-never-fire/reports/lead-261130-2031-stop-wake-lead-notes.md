# Lead notes: stop and wake (for the successor and the closing report)

## State at rotation, 2026-11-30 20:31

- Phases 1-8 done on main (phase 8 status `09ec3f6ba3`). Release `5fe0bf022660` (main `257b74847b`) is active on fg-server2.
- Phase 9 is ready. Owner question `q-qmblh7m64m` (open) holds every owner-only step: `fgos watcher status --json`, the sleep of this lead (`--wake-at` now + 2 minutes, `--plan plans/261129-0719-stop-wake-never-fire --phase 09`), and the 2026-11-26 kernel log. The owner's outputs land in `/var/tmp/r/0719-p9-watcher.json`, `/var/tmp/r/0719-p9-sleep.txt` and `/var/tmp/r/0719-p7-kernel.txt`.
- After the wake: read `fgos session list --json` (allowed for the lead), record the new placement's `wake` field (`resume` or `fresh`) and the keeper decision, write `reports/live-wake-check.md`, set phase 9 done, then write the closing report and set the plan done.
- Criterion 8: the last gate (`c-190070-1796041030594`) was red only on `test/session-host/head-request.test.mjs:817`, which comes from plan 0940's planner claim (`37d624e6bb`); supervisor event `bb12b89daa6ced4f`. Re-read the next gate on main before closing.
- Branch `stop-wake-never-fire/p06` (`27f1659314`) is kept unlanded as evidence for the urgent-yield debt.

## Named debt for the closing report

- Criterion 12 (debt-ok): urgent yield not delivered (`phase-06-urgent-yield.md`, Outcome).
- Phase 4 step 2: the coordination handoff as a record is not delivered (`phase-04-handoff-records.md`).
- The keeper's sleep of a live head has no production input (`phase-03-sleep-and-wake.md`).
- Phase 2: the refused-resume proof is partly simulated; duplicate `copy_tree`; the secretary's `ownWorktree` resume always misses; leftover-home check after `seed-failed`.
- Phase 3: the secretary role is hardcoded (no config names it); `collect_records` and `decide` use two clocks.
- Phase 4: `settled()` walks the trunk history every tick; no test of the no-trunk error.
- Phase 7: evidence items 2 to 4 need a live incident.
- Phase 1: start window measured from `envelope.json` mtime; `STOP_WAIT_MS` and `CLOSE_WAIT_MS` not tied; a stop fails if the host op is unavailable; network-namespace guard for `request-socket-unbound` needs a process-facts reader.
- Phase 5: no Rust-side validation of phase status; a live lead on an all-parked plan still holds a `maxLeads` slot; no test for an unreadable parked phase file.
- Execution infrastructure: both gemini pools quarantined; deepseek units die at the 10 MB output cap or the timeout and leave finished edits uncommitted; a later round never commits paths dirty at launch; `fgos run` from a confined lead refuses `--resume` and prompt-less `--sync` and ignores `--sync` with a prompt; release-check checkouts are not removed and filled the disk once; mail from this lead fails `caller-unknown`.
