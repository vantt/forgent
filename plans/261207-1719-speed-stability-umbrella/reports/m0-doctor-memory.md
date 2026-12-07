# M0 doctor memory and identity row (phase 1)

Measured 2026-12-07 on a worktree build (`npm run fgos:dev -- doctor --json`), host with `systemd-run --user`
available: `systemd-run --user --scope -p MemoryMax=4G /usr/bin/time -v ...`. `ssh-keygen` starts were counted with a
PATH shim that appends a line per start then execs the real binary.

| Run | Peak RSS | ssh-keygen starts | Outcome |
|---|---|---|---|
| Before: row passes the clone root | 3.76 GB (3 760 320 kB), at the 4 GB cap | 0 before the cap bound it (cgroup `memory.events max` 174 628, swap full, process crawling) | killed by me at 11 min, exit 143 |
| After fix: row reads the state root | 3.69 GB, same shape | 0 by the time it was stopped (~14 min) | stopped by me, no exit |
| Temp-skip of the row (local only, reverted) | 3.70 GB, same shape | 0 | stopped by me, no exit |

## What the three runs say

- The row defect is real and fixed: `shared::read_view` took the clone root where the identity crate expects the
  state root (`machine::read`, `pins::list`, key files, `tmp/signing-*`). With the clone root this machine's id is
  not found, so every own event was verified (the 13 441 spawns / 10 578 `ssh-keygen` of the earlier measurement)
  and the scratch and pin files landed in the clone. With the state root the fold skips own events: the unit test
  `the_shared_directory_row_recognises_this_machines_own_events_by_the_state_root_and_spawns_no_ssh_keygen_for_them`
  shows the same fixture passing with only `git` on PATH, and failing (`1 dropped (ssh-keygen-missing ...)`) when the
  clone root is passed again.
- It is NOT the memory user. Skipping the row entirely leaves the same ~3.7 GB peak, and the `ssh-keygen` count
  was zero in all three runs while memory grew, so memory is used before any signature check. The step-3 suspect
  (full event-store read in `identity_log.rs` `read_stream`/`read`) lives inside the identity row only, so it is
  excluded too; no change was made there.
- Phase criterion 1 is therefore NOT met for the memory part: the doctor still exceeds 4 GB. The memory user is
  in another doctor row, outside this phase's footprint. Memory jumps from ~120 MB to ~3.6 GB within ~30 s about
  2 min into the run (baseline run: 316 MB, then 2.6 GB, then 3.7 GB). `doctor --only` selects fixes, not rows, so
  rows cannot be bisected from the CLI; the next step is a row-by-row timing/RSS bisect (heap profile or per-row
  logging) of `fgos doctor`, starting with the event-store, git and mailbox rows that read whole stores.

## Blast radius

`shared_directory_row` had one caller (`judge_rows` in the same file) and one test; no other file references it
(`rg shared_directory_row`). `shared::read_view` itself is unchanged; its other callers (identity provider) already
pass the state root. No contract outside `doctor/identity.rs` changed. GitNexus not consulted; rg cross-check only.
