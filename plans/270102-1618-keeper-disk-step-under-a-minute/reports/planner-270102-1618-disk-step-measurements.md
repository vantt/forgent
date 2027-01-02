# Disk step of the keeper on fg-server2: what was measured

Read on 2027-01-02 between 16:08 and 16:18 (+07) on fg-server2: 24 cores, load 34 to 42, worktree disk 90% full.

## The step over time

Source: keeper spans in `.fgos/observe` and `.fgos/runtime/scheduler/keep.log`. Hours are UTC.

| Period | Median of `disk` per hour |
|---|---|
| Quiet nights (2026-12-31 18:00 to 2027-01-01 02:00, and 2027-01-01 19:00 to 2027-01-02 00:00) | 7.6 to 8.6 s |
| Busy hours, 2026-12-31 to 2027-01-01 | 20 to 52 s |
| Since 2027-01-02 01:00 | 27 to 110 s |

Over the last 400 runs `disk` moves with the other steps (correlation 0.69 to 0.77 with snapshot, allocator, claims and
tickets), so load is the amplifier. Until 2027-01-02 00:00 `disk` was about as long as `snapshot`; since 01:00 it is
mostly 2 to 5 times as long. The change does not line up with one release activation.

## Parts measured from a confined session

| Part | Result |
|---|---|
| `fgos worktree targets --json` (listing only) | 56 directories; 4.5 to 24.4 s wall, depending on load |
| System calls of one listing | about 225,000 directories opened |
| Search of 87 worktrees, four levels deep, done alone | 1.25 million entries, 4.3 to 4.9 s |
| Same listing with 300 extra idle processes (20 open files each), run alone, two rounds | 4.5 and 4.7 CPU s without, 8.6 and 8.1 with |
| Scans per listing, counted from the directories present | 93 open-file scans and 56 process-table scans |
| Size walk of all listed directories | about 985,000 entries, 480 GiB, 20 s; the seat cache alone took 12 s |
| `node scripts/git-addon.mjs --check` | 1.0 s |
| `git ls-remote origin main` | 0.7 s |
| Done plans since 2026-12-09 that cite a row whose printed file is open | 16 of 178 |

## Limits

- The session sees only its own processes, so the scan cost on the host is inferred from the comparison above. The
  machine shows about 2,000 threads in `/proc/loadavg`; the number of processes was not read.
- The seat cache is listed but is not in the trim's size walk, so the trim's share of the 20 s is smaller.
- `plan-rows` (the last table row) is on main but not in the release that ran on 2027-01-02, so it took no time in these
  measurements.
- The 16 plans come from printed files, which can be behind the record.
- Time spent deleting was not seen and is not in these numbers.
- The cost of one record read inside the keeper was not isolated.
