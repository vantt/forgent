stop: two keeper steps of the release under test ran over 60 s (`claims-release` 196 s once, `park-lifted` 72 to 88 s in three runs); the previous release is back.

# Rehearsal stage 3 result, 2027-01-01

Machine A `fg-server2-jdp2bv`. Commit `a4152cb4eddc82e9f53d87f77b740e43838a43ed`, artifact `sha256:34390948…`. Back on
`sha256:d68831b4…` since 19:23:01. Raw outputs: `/var/tmp/allocator-rehearsal-5/out`.

## Keeper step times (ms)

| Run | Release | total | snapshot | claims-release | park-lifted | allocator | disk | wake |
|---|---|---|---|---|---|---|---|---|
| before, last four | old | 33315 to 53489 | 16689 to 26932 | 2325 to 9142 | 645 to 1961 | none | 7292 to 11166 | 0 to 23024 |
| 1 | new | 266030 | 6745 | **196356** | 1210 | 17041 | 15621 | 25679 |
| 2 | new | 115217 | 6445 | 2200 | **72126** | 10601 | 8859 | 12245 |
| 3 | new | 139577 | 6445 | 2536 | **87736** | 15095 | 12053 | 12522 |
| 4, started before the way back | new | 132670 | 6558 | 2666 | **85742** | 12181 | 10751 | 12078 |
| after the way back, two | old | 29894, 36123 | 16255, 19952 | 2140, 2748 | 631, 912 | none | 8717, 10137 | 0 |

Runs that found the lock held logged `total=0` (`skipped-busy`). Full log: `p2-keep-full.log`, `back-keep-runs.log`.

- `park-lifted` is the repeating fault: about 100 times the old release, gone with the old release.
- `claims-release` 196 s happened once. That run removed 29 claims from origin: 24 of `done` plans, 4 of `withdrawn` plans and
  the discussion claim `p-lfac2clw5z`. Likely the cost of the one-time release of old claims; not proven.
- `allocator` against the real origin took 10.6 to 17.0 s; two of four runs were over the 15 s target.

## What happened

- 19:11:34 `release.apply` unset (standard `null`) and landed as `5a7feac2af`. No `release-requested` was open.
- 19:11:46 activated (exit 2, "checks need you"). `store status`: `missing`, `deferred`, `integrityErrors` empty.
- The seat appeared: epoch 1, holder A. The board showed A with 0 free lead rooms.
- One `supervisor-forgent` session ran from 19:12:31 to 19:13:37. No lead, planner or discovery started.
- 18 events appeared in the queue (16 `worktree-abandoned`, 1 `worktree-delivered`, 1 `branch-merged`); the queue was empty before.
- 19:23:01 `fgctl upgrade --from` the old release path, exit 0, store still whole and level with origin.
- `release.apply` put back byte for byte and landed as `430e783d62`. `supervisor.maxLeads` stayed 1. No hold was placed and no
  plan was pinned.

## Not shown

Parts 3 and 4 never began: no lead for either tiny plan, no `running` or `done`, no hold test, no time from `ready` to a live
lead, nothing about a second head. Machine B was not read beyond its row on A's board. The cause of the slow `park-lifted` was
not looked for. The idle-head restart count was not measured; the processes of the lead and the secretary kept their start times.

## Left as it is, and differences from the brief

- `270101-1732-cachedir-marker-comments-match-the-code` was approved at 19:00 (`q-4urm6br6pb`), so it is `ready`, not
  `draft`, unpinned; the old release may start it when a lead slot is free. `270101-1909-decisions-index-copy-becomes-a-pointer` is `draft`.
- The 29 removed claims stay removed. The seat ref and ledger events stay.
- `fgctl upgrade` replaces the machine-wide `~/.local/bin/fgctl` each time; it is the old release's again.
- The brief says `fgos events status`; neither release has it, `fgos store status` was read.
- `fgos worktree create --base` refused the short SHA; the full SHA worked.
- `fgos config set release.apply null` refused (comment would be lost); `config unset --acknowledge-comment-loss` was used.
- Backup in `/var/tmp/allocator-rehearsal-5/backup`: `.fgos` without build outputs and temporary checkouts; the git directory
  (`tar` exit 1, files changed while read) plus a verified bundle of all refs.
- Kept: the worktree `/var/tmp/allocator-rehearsal-5/wt` and the build outputs.
