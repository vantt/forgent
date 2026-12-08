# Phase 4: Doctor baseline on the activated release

Row: p-eiwz6yypdg (first half). Capability: `code:review` (measurement, no source edit). Criterion 4 (core).
Owning proof: the report.

## Inputs
- `plans/261207-1719-speed-stability-umbrella/reports/m2-doctor-time.md` (the earlier numbers: dev build, load average
  12, event-store group skipped; git 63 s, identity 22 s) and `m0-doctor-memory.md`.
- The activated release (`fgos` through the shim, not `npm run fgos:dev`, which stages 760 MB twice) and
  `fgos doctor --json` row output.
- `apps/fgos/src/wiring/doctor/git.rs`, `identity.rs` (read only).

## Footprint
`plans/261208-1153-p2-small-faults-group3/reports/doctor-baseline.md`.

## Steps
1. Ask the supervisor for one quiet run (host step: coordination-help) or run it where the lead may: record load
   average, root disk use and the release digest first.
2. Run `fgos doctor --json` three times under `systemd-run --user --scope -p MemoryMax=4G` and record wall time and
   peak RSS. Per-group time from the rows' own timings if the JSON carries them; otherwise a temporary timing patch
   in a scratch worktree, never landed.
3. Count spawns and file opens per group with `strace -f -c -e trace=execve,openat` (or the platform's equivalent) on
   one run. In particular: `ssh-keygen` runs, and opens under the git operation journal's ledger directory.
4. Count the number of times `Wal::scan` and `Wal::compacted` run per doctor run (a scratch counter, not landed).
5. Write the report: the table, the load context, and a ranked list of the causes by seconds. Say whether the git
   group's time is the ledger decode (the umbrella's hypothesis) or the directory read itself, because that decides
   what phase 5 can gain.

## Verify
The report holds three runs per figure and names the top two causes with numbers. Pass: phases 5 and 6 can be
planned from it without further measurement.

## Rollback
Delete the report; remove any scratch worktree.
