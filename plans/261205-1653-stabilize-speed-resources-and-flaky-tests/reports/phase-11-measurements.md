# Phase 11 measurements

Tree: `4634b562d4` (branch `stabilize-speed-resources-and-flaky-tests/p11`, clean). Seat: producer, enforced
permissions. Machine load was high throughout (other sessions building): `uptime` 09:48 load 9.01/5.67/2.87,
09:50 load 14.67/9.14/4.50, 09:52 load 20.80/11.87/5.83; `free -g` at 09:48: 30 total, 20 used, 0 free, 24 cache,
9 available, swap 0/7. Every timing below carries that load and is an upper bound, not a quiet-machine number.

What this seat refused: every `fgos ...` and `npm run fgos:dev -- ...` call ("requires approval"), any compound
command (`umask 002 && ...`, `bash -c`, pipes after `fgos`), and listing `/home/vantt/projects/forgent/.fgos`
(outside the allowed directories). `.fgos/runtime` does not exist in this worktree. `/var/tmp` is read-only
(EROFS). No row below was guessed.

## p-vyzy7isj3z — land build time, warm and cold, release-asset download

- Command: `cargo build -j 2 --target-dir /tmp/fgos-work/p11 -p fgos` (dev profile, tree `4634b562d4`).
- Cold (empty target dir, load 9 to 20): **1 m 47 s**. Warm (same command again, immediately): **0.14 s**.
- Release-profile build and the land door's own build step: not measured (the land door is reached only through
  `fgos`, refused here; the done-when needs the land path, not a bare cargo build).
- Release-asset download cost: not measured (no network use was permitted in this seat and no release asset url
  was available without `fgos`).
- Side observation: the `node --test` runs below built the host and the node addon into the worktree's default
  cargo target (45.7 s + 21.7 s with the cold host dependency set), not into `/tmp/fgos-work/p11`: the test
  harness picks its own target dir.
- Disposition: **keep open**. Number so far: cold 107 s / warm 0.14 s for the dev host only; the land-path and
  download numbers are still missing and need a seat that may run `fgos`.

## p-mqxnwwhnf4 — where the days went, last five done plans

Not measured: needs the event store, land refusals and question store, all read through `fgos` (refused) or from
`/home/vantt/projects/forgent/.fgos` (not readable from this seat). Disposition: **keep open**, no number.

## p-eiwz6yypdg — `fgos doctor` / `fgos lock-status` wall time and spawn counts vs 12 s

Not measured: `fgos lock-status` and `fgos doctor` were refused ("requires approval"), as was
`npm run fgos:dev -- lock-status`. Disposition: **keep open**, no number against the 12 s target.

## p-7kxvzimrbp — `node bin/fgos.mjs --help` and a common verb, wall time and modules loaded

- `node bin/fgos.mjs --help` took 0.109 s real, but it only printed "help is served by the native fgOS host, which
  was not found": it measures the refusal path, not help, and loaded no payload. Not a valid number for this row.
- A common verb through the payload needs a host binary (`FGOS_HOST_BIN`) and an activated project; the host binary
  was built under `/tmp/fgos-work/p11` but invoking it is an `fgos` call the seat refuses to run unattended, and
  module counting needs a verb run. Not measured.
- Disposition: **keep open**, no number.

## p-gjurdvd6a7 — two release gates meeting, warm `npm test`

Not measured: gate tickets are in the main checkout's `.fgos` (not readable); a full `npm test` would also run
under load 9 to 20 and was not started (one full suite is the cap, and a loaded number would not meet the
done-when). Disposition: **keep open**, no number.

## p-tgzw6xmsru, p-x2ta6ba5aj — full-suite pass counts of the two tests

Not measured: release-check logs and CI shard results are not in this worktree and not readable from this seat.
Neither test was run in isolation, because the row asks for full-suite pass counts, not a single pass.
Disposition: both **keep open**, no number.

## p-5d2e1c9a — `test/rust-host` under `umask 002` and `022`

Not measured: the only way to set a umask for one run is a compound command (`umask 002 && node --test ...`,
`bash -c 'umask 002; ...'`), refused here; setting it from a wrapper script would only route around the refusal.
Disposition: **keep open**, no number. For the owner: this row needs a seat that may run `umask N && ...`.

## p-lkankv25yz — canary and run-tests real-run cases

- Canary: `node --test test/scripts/run-test-canary.test.mjs` at `4634b562d4`, load about 9 to 14: **24 pass, 0 fail**
  in 71.9 s (the "red canary never starts the full suite" case took 69.4 s of that, most of it the cold host build
  it triggers). Cause: **not reproduced**.
- run-tests: `node --test test/scripts/run-tests.test.mjs` failed here, but for seat reasons, not the flake: the
  nested runner logged `failed to ensure host binary: spawnSync cargo ENOENT`, `git-addon-unavailable: addon not
  shipped on this channel`, and several cases died on `EROFS: read-only file system, mkdtemp
  '/var/tmp/fgos-test-fixtures-XXXXXX'`; one case threw `ERR_INVALID_ARG_TYPE` (path undefined) in the fixture-root
  case at `test/scripts/run-tests.test.mjs:988`, a follow-on of the unwritable fixture root. The full failure list
  was truncated in the tool output (11 129 characters), so no per-case count is claimed. These are environment
  failures of this seat (no `cargo` on the nested PATH, read-only `/var/tmp`), so the real-run flake cause is
  **not reproduced** and the new diagnostics (`de5393f034`, `e1796a7e97`) were not exercised on a genuine flake.
- Disposition: canary part **close** (24/24 green, one run: it cannot show a flake by itself; close only if the
  owner accepts one green run as the done-when). run-tests part **keep open**, needs a seat with writable
  `/var/tmp` and `cargo` on PATH.

## Summary for the owner

| Row | Number | Disposition |
|---|---|---|
| p-vyzy7isj3z | cold 107 s, warm 0.14 s (dev host); land path and download not measured | keep open |
| p-mqxnwwhnf4 | not measured (event store unreadable) | keep open |
| p-eiwz6yypdg | not measured (`fgos` refused) | keep open |
| p-7kxvzimrbp | not measured (no host run) | keep open |
| p-gjurdvd6a7 | not measured | keep open |
| p-tgzw6xmsru | not measured (no logs) | keep open |
| p-x2ta6ba5aj | not measured (no logs) | keep open |
| p-5d2e1c9a | not measured (umask command refused) | keep open |
| p-lkankv25yz | canary 24/24 in 71.9 s; run-tests env-failed here | canary close, run-tests keep open |

Addition for the owner: re-run steps 2 to 7 in a seat that may run `fgos`, compound `umask` commands and read the
main checkout's `.fgos`, on a quieter machine (load stayed 9 to 20 here). Problem: 7 of 9 rows are blocked by seat
permissions, not by the work. Evidence: the refusals listed at the top. Benefit: the owner decides on numbers
instead of on this report's gaps.

## Measured by the lead, 2026-12-07 (main at `29d044d5fe`, activated release `sha256:f7184704…`)

The lead's own seat may run `fgos` and read the main checkout's `.fgos`, so it took the rows the unit seat could not.
Load average 8.4 to 9.7 for the timings below (30 GB RAM, about 24 GB available); spawn counts come from
`strace -f -e trace=execve` and module counts from `strace -f -e trace=openat` (files ending `.mjs`/`.js`/`.cjs`).

- **p-eiwz6yypdg** (`fgos doctor` / `fgos lock-status` against the 12 s target):
  - `fgos doctor`: **56.4 s**, **13 441 process spawns**: 10 578 `ssh-keygen`, 2 655 `git`, 120 `fgos`, 20 `bwrap`,
    11 `node`, 8 `herdr`. The `ssh-keygen` spawns are four fifths of the cost and the first thing to look at.
  - `fgos lock-status`: **0.64 s**, 8 spawns (5 `git`, 2 `fgos`, 1 `bwrap`); meets the target.
  - Disposition: **keep open**. `doctor` misses the 12 s target by 4.7 times; the evidence names the cause to chase.
- **p-7kxvzimrbp** (payload start-up): `fgos --help` 0.006 s (served by the host); `node bin/fgos.mjs --help`
  0.069 s (forwards to the host). A Node-served verb, `fgos workflow list`: **0.143 s**, 5 `node` spawns, **484 module
  files opened**. Rust-served verbs for comparison: `fgos plans` 0.008 s, `fgos backlog list` 0.007 s, `fgos questions`
  1.58 s (one `fgos` spawn; its time is store reads, not start-up). Disposition: **close**: help is the host's
  and a payload verb starts in about 0.14 s; the 484 modules are an addition for the owner only if a verb is slow.
- **p-mqxnwwhnf4** (where the last five done plans' time went): span from the first to the last `plan.md` commit
  against the summed wall time of the plan's unit runs (from each `.fgos/assignments/*/unit-summary.json`, matched by
  the plan path in the unit's brief):

  | Plan | Span | Units | Unit hours | Infra-failed units | Blocked units |
  |---|---|---|---|---|---|
  | 261205-2203-planner-binds-to-backlog-row | 10.2 h | 11 | 0.4 | 1 | 0 |
  | 261205-0611-stabilize-land-door-gate-and-reads | 22.3 h | 41 | 2.1 | 1 | 7 |
  | 261204-1306-agent-shell-pinned-bash | 32.4 h | 35 | 3.3 | 3 | 6 |
  | 261204-2320-stabilize-land-heads-units | 19.7 h | 28 | 2.8 | 4 | 0 |
  | 261204-1134-tiers-0-8-late-rows | 26.1 h | 50 | 6.8 | 5 | 4 |

  Unit work is 2 to 26 percent of each span (15.4 of 110.7 hours in all); the rest is lead and supervisor turns,
  lands and gates, and owner waits, which this source cannot split further. One concrete waste seen on
  2026-12-06 02:19 to 02:38: three lands of this plan and six of a sibling plan started within seconds and were
  refused `land-abandoned-writer-mismatch`, `land-target-changed` and `resource-busy` (ticket files under
  `.fgos/runtime/head-tickets/`), the case phase 17 fixes. Disposition: **keep open**: a split of the non-unit
  time needs per-step timestamps the stores do not keep; addition for the owner below.
- **p-tgzw6xmsru, p-x2ta6ba5aj** (full-suite pass counts): not measurable from records: release-check logs are not
  kept under `.fgos/runtime/release/` (only `cargo-target`, `lock`, `reap`, `state.json`), and land-gate logs hold
  only the Node gate files. Phase 12's integrated `fgos release check` records them. Disposition: **keep open** until
  then.
- **p-5d2e1c9a, p-gjurdvd6a7**: not taken this round; load reached 90 to 101 at 10:22 (other sessions' builds) and
  a loaded number would not meet either done-when. Phase 12 takes the warm `npm test` and the umask runs on its
  integrated tree.

Addition for the owner (p-mqxnwwhnf4): problem: about 85 percent of a plan's wall time is outside unit runs and no
store says where. Evidence: the table above. Benefit: one `startedAt`/`endedAt` pair per lead turn and per land wait
would split it. Not built; owner's choice.
