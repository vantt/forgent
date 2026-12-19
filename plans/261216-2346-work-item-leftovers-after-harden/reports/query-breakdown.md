# Query read path: breakdown before and after phase 1

Phase 1 of `plans/261216-2346-work-item-leftovers-after-harden`, row p-razedv4um5. Measured 2026-12-17 (Asia/Saigon)
on this machine, in the main checkout `/home/vantt/projects/forgent` (the portfolio: 2,363 `project:work-item` events,
a 2.2 MB read checkpoint). Method as `plans/261125-2137-domain-agnostic-item-component/reports/query-bench.md`: one
warm-up run, then 10 runs each of `backlog query <q> --json`, end to end with process start, timed by the shell. The
load is the 1-minute load average from `/proc/loadavg` (1, 5 and 15 minutes are given where recorded).

## Verdict

The in-path cuts took 15 to 25 ms off every query: medians 119-120.5 ms for the same tree built beside it and 128-144 ms on the activated release before, 95-108.5 ms after, all at load below 4; the instrumented run goes from 125.8 to 94.9 ms. Three
of the four medians are still over 100 ms in the valid after-run, so the 100 ms target is not met by in-path cuts
alone. Phase 1 stops cutting here, as the plan's Non-goals and step 4 require; the options for the rest, each with its
measured cost, are under "What is left" below. Criterion 3 (the median on the activated release that carries this
change) stays the fg-server2 live proof.

## Before

### Activated release (plain `fgos`, release built from 6843667507)

2026-12-17 00:17, load 0.85 / 3.04 / 14.14:

| query | median ms | max ms | timings ms |
|---|---|---|---|
| `ready` | 131.5 | 157 | 137, 121, 131, 139, 124, 124, 157, 135, 116, 132 |
| `order` | 130 | 152 | 124, 152, 116, 131, 135, 121, 138, 146, 129, 123 |
| `what-if p-09351985` | 132 | 151 | 124, 151, 142, 137, 121, 129, 122, 113, 151, 135 |
| `stale-blocked` | 132.5 | 157 | 124, 126, 140, 147, 117, 157, 128, 129, 136, 139 |

Repeated 2026-12-17 01:02, load 3.53 / 24.41: medians 135, 128, 144, 141 ms; and 01:03, load 4.22 (above the bar,
advisory only): 124, 122.5, 124.5, 122.5 ms. The release binary run directly without the `fgos` shim answers
`ready` in 123 ms (01:03, load 3.5), so the shim is not where the time goes (`fgos --version` is 5-7 ms either way).

### Same tree, built in the phase worktree (release profile, the A/B baseline)

`cargo build --release -p fgos` of `origin/main` c9fcea9e4e (no code change since 6843667507), run directly.
2026-12-17 01:02, load 3.37:

| query | median ms | max ms |
|---|---|---|
| `ready` | 120.5 | 136 |
| `order` | 119 | 125 |
| `what-if p-09351985` | 120 | 131 |
| `stale-blocked` | 120 | 129 |

### Child processes of one `backlog query ready --json` (before)

`strace -f -e trace=execve`, steady state (Git config memo warm). 12 execs:

| # | Process | What needs it |
|---|---|---|
| 1-2 | `fgos` shim, then the release binary | process start |
| 3-4 | `bwrap --unshare-user ... /bin/true` | the sandbox probe, once per process: Git children run confined, and the probe proves bwrap works before the first one |
| 5-6 | `bwrap ... git for-each-ref refs/fgos/events/ refs/fgos/branch-events/ ... refs/heads/` | the ref tips: the read checkpoint stands in for the history only while every event ref still names the commit it certified |
| 7-8 | `bwrap ... git cat-file --batch` (`HEAD:.fgos/events`) | the tracked legacy fence |
| 9-10 | `bwrap ... git cat-file --batch` (`seal.json` of `refs/fgos/legacy`) | the legacy seal that authenticates the fence |
| 11-12 | `bwrap ... git ls-tree -r <legacy tree>` | the list of legacy files |

Children 7 to 12 read the legacy history, which holds only `project` (Work) and `project:porting` events. The query
reads `project:work-item`: none of the three answers can change its result. On a cold Git config memo (one run in
four traced) a run also starts `git var GIT_CONFIG_SYSTEM`, `git var GIT_CONFIG_GLOBAL`, two `git config --list` and a
`git rev-parse`; the memo (`66524523b5`) serves them on every later run.

### Time per stage (before)

Median of 11 runs of the base tree with temporary timing marks (stderr, never committed), 2026-12-17 01:02, load 3.18.
The marks are where the code is; "between" is the time since the previous mark.

| Stage (code) | ms |
|---|---|
| process start to `main` | 3.7 |
| routing, composition root, store doors entered | 0.6 |
| open the store: Git driver, sandbox probe, config memo (`event_store_clone::open`) | 5.2 |
| load the read checkpoint (parse 2.2 MB JSON, `checkpoint::load`) | 11.8 |
| own unsealed files (`read_own`) | 0.1 |
| list the ref tips (`for-each-ref` child) | 5.9 |
| check the checkpoint against the tips and receipts (`verify_retained`) | 0.1 |
| validate every event (hash recompute) and copy it into the position map (`order_retained`) | 24.5 |
| filter, position map, causal sort twice (`order_retained`) | 9.5 |
| concurrent pair list, return and drop of the copied input (`fold_history_with`) | 4.5 |
| legacy view: fence, seal, tree (three Git children) | 17.2 |
| result: full order, delta and verified-view copies | 5.7 |
| hand the result to the work-item log (`read_checkpointed` return) | 2.1 |
| keep this stream's envelopes, drop the rest (`StoreLog::envelopes`) | 3.6 |
| decode payloads into work-item events (`StoreItemLog::events`) | 4.0 |
| fold the view (`View::fold_converging`) | 4.0 |
| the query and its JSON | 0.8 |
| output, the store's end-of-verb trigger, exit | 22.1 |
| **total** | **125.8** |

## What phase 1 cut

All three cuts are inside `packages/event-store/rust/src/` (the read path every store reader shares); no new
mechanism, port, cache or confinement change.

1. **No legacy read for a stream the legacy history holds no event of** (`read.rs`, `legacy_view`). A read whose
   streams include neither `project` nor `project:porting` answers an empty legacy view without reading the fence,
   the seal or the legacy tree: three confined Git children fewer, about 17 ms. The selection rule is the one
   `legacy_files` already applied to pick files; both now read it from one function (`reads_legacy`). A read of
   `project` or `project:porting` is unchanged, fence check included; sync's fence check is untouched. Owning proof:
   `legacy_reader::a_read_of_a_stream_the_legacy_history_holds_no_events_of_reads_neither_the_fence_nor_the_legacy_tree`
   (`packages/event-store/rust/tests/legacy_reader.rs`; it fails on the base: one fence read).
2. **The ordering moves events instead of copying them twice** (`order.rs`, `order_retained` takes its input by
   value). Each event was deep-copied into the position map and again into the answer; now it is moved. The public
   `order` keeps its signature and copies its borrowed input once, as before. About 12 ms (validation stage 24.5 to
   18.3 ms; sort and return stages 14 to 2.3 ms); the result copies after it got slower by 5.5 ms (11.2 ms, fresh
   pages instead of reused ones), so the net is about 12 ms.
3. **One causal sort when no promote is present** (`order.rs`). Without a `store.promote` every retained event is its
   own block, so the preliminary sort already is the answer; it was run a second time over identical blocks. The
   work-item stream has no promote. Under 1 ms on this data. Proven by the existing ordering tests (unchanged
   behaviour).

## After

### Child processes (after)

`strace -f -e trace=execve` of the worktree release build, 2026-12-17 01:03. 5 execs (no shim: the binary was run
directly):

| # | Process | What needs it |
|---|---|---|
| 1 | `fgos` | process start |
| 2-3 | `bwrap --unshare-user ... /bin/true` | the sandbox probe, once per process (a cross-process memo of it is a Non-goal) |
| 4-5 | `bwrap ... git for-each-ref ...` | the ref tips: without them the checkpoint could stand in for a ref that moved |

No event read is left that the answer does not use: the store reads the checkpoint and this machine's own unsealed
files of `project:work-item` only, and folds that one stream. The claim port is not opened (`NoClaims`).

### Times (after, worktree release build, run directly)

The plan names the dev host (`npm run fgos:dev`) for the after-run; that host is a debug build, so its times say
nothing about a release and are not used. The after-run is `cargo build --release -p fgos` of the phase tree, run
directly, beside the base build above.

2026-12-17 01:02, load 3.49 / 24.05:

| query | median ms | max ms | timings ms |
|---|---|---|---|
| `ready` | 104.5 | 126 | 94, 99, 105, 104, 107, 126, 117, 97, 124, 98 |
| `order` | 108.5 | 114 | 109, 111, 103, 114, 95, 108, 97, 112, 87, 114 |
| `what-if p-09351985` | 104 | 124 | 105, 124, 98, 106, 103, 98, 117, 94, 95, 111 |
| `stale-blocked` | 95 | 127 | 105, 97, 107, 90, 98, 127, 89, 90, 90, 93 |

Advisory (load 4.24, over the bar): 95.5, 100.5, 95, 93.5 ms. A third run was void (load 149).

### Time per stage (after)

Median of 11 instrumented runs, 2026-12-17 01:02, load 3.16:

| Stage | ms | Needed because |
|---|---|---|
| process start to `main` | 2.9 | |
| routing, composition root, store doors entered | 0.7 | |
| open the store (probe, memo) | 5.1 | the probe once per process; config from the memo |
| load the read checkpoint | 14.1 | the existing per-machine checkpoint; without it every run walks the event commits |
| list the ref tips (`for-each-ref`) | 5.4 | proves the checkpoint still matches the refs |
| validate every event (hash recompute) | 18.3 | the checkpoint is a machine-state file; every event in it is re-proven against its hash |
| sort, pairs | 2.3 | |
| legacy view | 0.2 | (was 17.2) |
| result copies (delta, verified view, full order) | 11.2 | fields of `ReadResult` other readers use; the work-item log uses only `sequence` |
| hand over, keep this stream, drop the rest | 5.8 | |
| decode payloads | 3.8 | |
| fold the view | 3.9 | |
| query and JSON | 1.4 | |
| the store's end-of-verb trigger (`doors.leave`) | 15.9 | see below |
| output and exit | 4.1 | |
| **total** | **94.9** | |

## What is left, and the options (not taken: each is beyond phase 1's frame)

Per the plan, phase 1 does not take any of these; the lead asks the owner with these numbers.

| Option | Measured gain | Why it is beyond the frame |
|---|---|---|
| A. Run no end-of-verb store trigger for a read verb (`backlog show` and `query`): today `doors.leave` re-reads `.fgos/config.yaml` (48 KB) and the global config and runs the store's seal and sync timers after the answer is printed | about 16 ms | outside the footprint (`apps/fgos/src/invocation_doors.rs`, the route's store mode in `command-routes.json`); it changes when the store's timers fire, a lifecycle policy choice |
| B. Trust the read checkpoint's events as already validated (pass them as the verified view) | about 18 ms | a trust-boundary change: the checkpoint is a machine-state file anyone with the account can edit; today a tampered event is refused by its hash |
| C. A view snapshot of the folded work-item view (L3 "db is view"), keyed by the ref tips | most of checkpoint load, validation, result copies, decode and fold: about 55 ms | a new mechanism (Non-goal); needs its own rebuild and invalidation rules |
| D. A `ReadResult` without the delta and verified-view copies for a reader that uses only the sequence | about 8-11 ms | a change of the store's public read contract and its other readers (`packages/supervision`, `packages/execution/node-addon`), outside the footprint |
| E. A cross-process memo of the sandbox probe, or no confinement for read-only Git children | about 7-8 ms | Non-goals: a cross-process memo, or a confinement change |
| F. Keep the 100 ms target as named debt | none | the owner's call; medians now sit at 95-108 ms |

A alone, or A with E, would bring every median measured here under 100 ms with margin; neither is a new store
mechanism, but both are outside this plan's frame, so they are a question for the owner, not a cut.

## Re-check on the activated release that carries phase 1 (2026-12-19)

Run 2026-12-19 01:37-01:48 (Asia/Saigon) from worktree `wq13` at `origin/main` f5c5f7dfa6, against the main checkout.
Phase 1's code (7766e4bdd8) has been on main since 2026-12-17, its changelog line is in `CHANGELOG.md` since rc.36,
and the activated release is v0.2.0-rc.45 (`sha256:a664b01b…`, built from f6e4ea1831, activated 2026-12-18 19:51),
which carries it. The start condition of phase 1 (land point 2 on main, its release activated) holds; nothing in the
read path changed since 7766e4bdd8 (`git log 7766e4bdd8..HEAD` over the phase's source paths touches only test
install, macOS file identity, `set --status ready`'s plan check and the clone door's tier, none of them on the query
path). No code change was made in this re-check: no further in-path cut was found (below).

**The data grew.** The read checkpoint now holds 2,771 `project:work-item` events in 2.54 MB (2,363 and 2.2 MB on
2026-12-17): 17% more in two days. Every in-process stage left (checkpoint parse, hash validation, result copies,
decode, fold) is linear in that count, so the floor phase 1 left rises with the portfolio.

**Children, rc.45 (strace, binary run directly).** 5 execs, the same as the after-table above: the binary, the
sandbox probe (`bwrap … /bin/true`, 2 execs) and one `for-each-ref` (2 execs). The pre-phase-1 release
(`sha256:23e1e47c…`, staged 2026-12-16 16:22) on the same data starts 11: probe, `for-each-ref`, two `cat-file` and
`ls-tree`. Both answer the same `ready` list (byte-identical but for `generated_at`).

**Times, interleaved A/B.** The machine was shared with other agents' builds, so the two releases were run
alternately (one warm-up each, then 10 rounds of pre, rc.45) and CPU time of the process tree was read from
`getrusage(RUSAGE_CHILDREN)` beside the wall time; the ratio, not the absolute value, is the load-robust number.
01:47-01:48, 1-minute load 54 falling to 47 (over the 4 bar: not criterion 3's measure):

| query | pre wall / CPU median ms | rc.45 wall / CPU median ms | rc.45 / pre (CPU) |
|---|---|---|---|
| `ready` | 136.8 / 136.6 | 101.4 / 101.1 | 0.74 |
| `order` | 167.8 / 165.0 | 125.7 / 124.5 | 0.75 |
| `what-if p-09351985` | 212.1 / 212.2 | 145.7 / 141.4 | 0.67 |
| `stale-blocked` | 153.0 / 155.4 | 119.0 / 119.3 | 0.77 |

rc.45 alone, 01:37, load 5.8 (still over the bar), through the `fgos` shim: medians 129.5, 136.5, 139, 146.5 ms;
the release binary directly: 127.5, 140, 152, 138 ms; CPU medians 95-120 ms (10 ms resolution of `/usr/bin/time`).
The query is CPU-bound (CPU about equal to wall), so the absolute figures move with clock and cache contention; a
load below 4 did not occur during the session, so no valid absolute median is recorded here. Criterion 3 stays
fg-server2's live measure; on this evidence it will not pass on the current data without one of the options above.

**Validation, in isolation.** A scratch release build linking `fgos-event-store` read the same checkpoint file 15
times (load 6-8): parse 6.4 ms; `Envelope::validate` over all 2,771 events 11.3 ms, of which the copy into a
`serde_json::Value` (`to_value`) 3.3 ms, the RFC 8785 canonical line 5.1 ms, SHA-256 1.1 ms, field checks about
1.7 ms; one deep copy of the event list 2.0 ms. The canonical writer (`packages/canonical-json`, outside this plan's
footprint) allocates a `String` per string and key and looks each key up again; a writer without those could take a
few ms off validation, and the `to_value` copy goes only if that crate accepts a borrowed record. Together at most
about 5 ms on this data: a polish item, not a route to 100 ms, and outside the footprint, so not taken.

**No further in-path cut.** What runs is what the after-table names. Nothing repeats inside the process (one probe,
one `for-each-ref`, one checkpoint load, one validation pass, one fold); the rest of the time is in the options A to
E above, each beyond phase 1's frame. With the data's growth, the options whose cost does not grow with the stream
(A, E) save a fixed 16 and 7-8 ms, while B and C remove work that grows with it.

**Closing note of the re-check.** Phase 1 is complete on main: criterion 1 holds (children and reads named above),
and criterion 2 was re-run on f5c5f7dfa6 on 2026-12-19: `cargo test -p fgos --test backlog_door` 29 passed;
`cargo test -p fgos-work-item` 130 passed; `cargo test -p fgos-event-store` lib 10 passed, `all` 184 passed with 4
timing failures under a machine load of 40 to 200 (`kill_append` seal boundaries, `seal_cas_race`, `sync_review`
unreachable remote, `reader_seal_stress` smoke: a 20 s rendezvous timeout and `event-seal wait exhausted`) and one
hang (`p02_review::maintenance_reads_beside_a_writer_mid_header…`: its 5 s `recv_timeout` panics under load and leaves
the paused writer blocked, so the binary never exits); each passed when rerun alone at load 13 to 26, and the four
other event-store targets passed (13 tests). The affected run (`fgos coding test run --base f5c5f7dfa6`) selected 12
Node files the map has not seen; 58 of 59 cases pass, and the one red
(`test/config/verify-regenerate-formats-rust.test.mjs`) reads `.fgos/config.yaml`, which a provisioned worktree does
not carry. The mutation census regenerates with no diff. The next step is the owner's choice among A to F; the lead
asks it (plan "Beyond the rule").

## Reproduce

- Before/after binaries: `cargo build --locked --release -p fgos` with `CARGO_TARGET_DIR` set, in a worktree at the
  base and at the phase commit; run from the main checkout as `<binary> backlog query <q> --json`.
- Children: `strace -f -tt -s 300 -e trace=execve <binary> backlog query ready --json`.
- Stage times: temporary `eprintln!` marks with wall-clock microseconds at the points named in the tables (main,
  `with_door`, `StoreItemLog::open`, `read_stream`, `read_checkpointed`, `read_from`, `order_retained`,
  `Door::query`, `doors.leave`); never committed.
