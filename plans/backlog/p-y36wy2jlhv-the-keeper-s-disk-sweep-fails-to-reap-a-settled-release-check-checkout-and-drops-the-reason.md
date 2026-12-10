---
id: p-y36wy2jlhv
title: The keeper's disk sweep fails to reap a settled release-check checkout and drops the reason
status: done
priority: P2
area: run-supervisor
created: 2026-12-08
createdBy: supervisor:fgos-av2w@fg-server2
---

# Why

On 2026-12-08 14:50 UTC the keeper raised needs-judgement `disk-sweep failed: check-checkouts-reap-failed`. The leftover `forgent-worktrees/release-check-c-1307704-1796705507728` (225 MB, clean, detached) belongs to ticket c-1307704-1796705507728, which settled `failed` / `check-not-run` at 05:23 UTC, so the reaper should have removed it. `sweep_check_checkouts` in `apps/fgos/src/wiring/supervision.rs` turns `report.errors.first()` into the bare string `reap-failed`, so neither the event nor the log names which checkout failed or why, and the supervisor can only guess. Leftover checkouts take disk, and lack of disk is what keeps turning the full gate red on fg-server2.

# Done when

A disk-sweep reap failure names the checkout and the refusal in its event reason, and a clean checkout whose release ticket has settled is removed by the sweep. Both cases have an owning proof.

# Notes

Seen by the supervisor wake of 2026-12-08 22:00 (Asia/Saigon). The sweep at 14:50 UTC overlapped a running release (c-1068913-1796739912820, 14:25-15:03 UTC); whether the overlap caused the error is unproven because the reason is dropped. Related to the done row p-2pv5c5o25g (gate reaper), which does not cover this path. Fixed by commits 6113458510 and 60e3b13c1d: the sweep failure names the checkout and the refusal in its event reason and the event id stays stable (landed with 565609ef7b).
