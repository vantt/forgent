# Audit 4: infrastructure latency of fgOS (CLI per-invocation cost, background work, release pipeline)

Date: 2026-12-13 (Asia/Saigon). Repo: /home/vantt/projects/forgent. Active release sha256:4724a34c... (117 MB, 931 files).
Method: read-only verbs only, timed with `date +%s%N` (3 to 5 runs, warm median given, cold first run noted),
`strace -f -e trace=execve|openat` for spawn and file counts, `/proc/<pid>/{wchan,fd}` for stuck processes, code reading.
No state-writing verb was run. Caveat: during the measurements the machine was overloaded by other work (a
`cargo test --workspace` in another session; load average rose from 50 to 233 on 24 cores, swap 8 GB of 8 GB used),
and, as shown in finding 1, by fgOS's own detached sync children. Warm numbers are the floor; cold numbers show what an
agent meets under load.

## 1. Measured latency per verb

| Verb | Route | Cold first run | Warm median | Child processes per call |
|---|---|---|---|---|
| `fgos --version` / `--help` | host only | 81 ms | 18-22 ms | 1 (shim -> host) |
| `fgos friction rank --limit 1` | native (Rust) | 3 943 ms | 36 ms | 1 |
| `fgos backlog query ready` | native (Rust) | 1 478 ms | 190 ms (152-218) | 22 execve: 10 bwrap + 10 git + probe |
| `fgos lock-status` | native (Rust) | 17 306 ms | 2 000 ms | - |
| `fgos questions list` | native, but spawns Node | 15 269 ms | 1 800 ms | 53 execve: host, node, 2x the same 10-git preamble, plus a detached `events sync` |
| `fgos list` | legacy Node | 7 210 ms | 1 573 ms | host + node + git preamble |
| `fgos knowledge status` | legacy Node | 47 029 ms | 8 600 ms | - |
| `fgos doctor` | native + Node bridge | - | 56 s, 75 s, 356 s; then two runs (one under strace, one plain) did not finish in 590 s while 18-19 sync children ran | 815 execve: 103 host re-execs (101 `internal seat-binding explain/dry-bind/bind`), 194 git each wrapped in bwrap, 1 node |
| `node -e 0` (reference) | - | - | 17-26 ms | - |

So the platform floor is fine (host 20 ms, a pure Rust read 36 ms). The cost comes from four specific mechanisms,
below, and from the background I/O storm in finding 1, which makes every cold call 10x to 50x slower than its warm time.

## 2. Where the time goes (findings, in order of impact)

### F1. Detached `events sync` children pile up and thrash the disk (biggest, live right now)

- Every native invocation runs the Event Store end trigger (`apps/fgos/src/invocation_doors.rs:47-91`); when
  `lifecycle::sync_due` says a sync is due (`packages/event-store/rust/src/lifecycle.rs:68-78`, interval 60 s in this
  project's `.fgos/config.yaml:321`, default 300 s), it spawns one detached `fgos events sync --opportunistic`.
- The child records "attempt started" (`sync.json`) only after it gets the seal lock
  (`packages/event-store/rust/src/sync.rs:261-290`). Until then every new fgOS call sees the sync as due and spawns another.
- A legacy Node verb also spawns one: `fgos list` (traced) went host -> node in 0.27 s, node ran 1.8 s, then started `events sync --opportunistic`; that child lived 16 min (00:14:18 to 00:30:44).
- Observed: 3 children at 00:11, 14 at 00:19, 18 at 00:21, all in state `D`, wchan `folio_wait_bit_common`, each with
  `.git/fgos/git/compacted` open and reading a different `remote-*` file (`/proc/<pid>/fd`). Each is 340-540 s old.
- One straced child made 258 919 `openat` calls (two per ledger entry over 124 141 distinct `remote-*` entries) and
  ran 100 s; it finally exited on `flock(...) = EAGAIN`, i.e. it did all that I/O and then found the seal lock busy.
- Cause of the I/O: see F2. Effect: 14-18 processes each reading 506 MB through a page cache under full swap; every
  foreground fgOS call then waits on the same disk (explains cold runs of 4-47 s for verbs that take 36 ms-8 s warm).

### F2. The git WAL ledger is scanned whole on every fetch/push; it grows ~5 000 files a day (O(n^2))

- `.git/fgos/git/compacted` holds 126 522 files (506 MB): 124 149 are `remote-*` transfer receipts, one per fetch or push
  (`packages/git/rust/src/publication.rs:1445-1455`). Daily growth: 4 158-5 672 entries per day (Dec 4-12).
  `compacted-archive/entries` holds another 59 062. Entries move to the archive only after 30 days
  (`packages/git/rust/src/incidents.rs:667`), and only when `fgos git compact` runs.
- `GitDriver::fetch_mapping_provenance` (`packages/git/rust/src/driver.rs:2978-2995`) calls `wal.scan(WAL_SCAN_BOUND)`,
  which opens and verifies every ledger entry (`packages/git/rust/src/wal.rs:3757-3810`, bound 1 000 000 at `wal.rs:17`),
  then calls `wal.compacted(id)` again for every entry. It is reached from every Event Store sync
  (`packages/event-store/rust/src/refspec.rs:16`) and from the doctor's event-store row (`diagnostics.rs:27`).
  Other full scans: `distribution/rust/src/git_gate.rs:25` (release activation), `repository_config.rs:726`,
  `worktree.rs:1911`, `inspect.rs:1630`, `recovery.rs:90,146`.
- Just reading the ledger bytes (`cat` of all files, warm cache) takes 1.9 s; with JSON parsing, digest verification and the
  second open, and under contention, each sync spends tens of seconds to minutes here. Each sync also adds new
  `remote-*` entries, so the next scan is longer.

### F3. Each Rust host call re-hashes the whole release before serving verbs that need the payload

- `legacy_exec::resolve_payload` (`apps/fgos/src/legacy_exec.rs:88-181`) verifies the manifest and re-hashes every
  declared file, the 20 MB addon included: 927 `openat` under `libexec/legacy-node` in one `backlog query ready`.
  The code comment puts it at 0.19 s per release build; it is cached only per process.
- It runs even for pure reads: `with_door` in `apps/fgos/src/wiring/backlog_host.rs:358-363` calls `payload_root()`
  eagerly for the shipped registry, so `backlog query` pays it (190 ms vs 36 ms for `friction rank`, which skips it).
- Doctor spawns 101 `internal seat-binding` host processes; each pays host start-up again.

### F4. A fixed 10-call git preamble, each git wrapped in a bwrap pid namespace, run once by the host and again by the addon in Node

- Every resolving call runs `git var GIT_CONFIG_SYSTEM`, `git var GIT_CONFIG_GLOBAL`, `git config --list --show-origin`,
  `config`, `rev-parse`, `for-each-ref`, `cat-file` x2, `ls-tree` (+ a bwrap probe `/bin/true`) through
  `packages/process/rust/src/containment/linux.rs` (bwrap-pidns driver). bwrap adds 6-9 ms per git call
  (git alone 3-4.6 ms; bwrap+git 8.5-13.4 ms measured).
- Node verbs and the doctor bridge load the addon, which repeats the whole preamble in the Node process
  (`questions list`: 2 preambles). Doctor runs 194 git calls (87 `for-each-ref`, 83 `symbolic-ref`).

### F5. Node hop for verbs that are already "native"

- `fgos questions list` is a native route but calls the doctor Node bridge for the Work section
  (`apps/fgos/src/wiring/questions.rs:536-546` -> `src/setup/doctor-bridge.mjs:79`): ~1.6 s of its 1.8 s warm time.
- Legacy routes: 55 of 88 selectors are still `legacy-cli` (`packages/host-runtime/contracts/command-routes.json`).
  A legacy call costs host verify + node start + module graph (bin/fgos.mjs: 70 static imports, 39 dynamic; src/ is
  247 modules, 58 086 lines) + addon load (20 MB, hashed) + second git preamble: ~1.5 s warm (`fgos list`).
- Node opens ~1 000 payload files per call (src 321, core 198, docs 171, scripts 106, domains 92).

### F6. `npm run fgos:dev` builds and copies ~750 MB per invocation

- `scripts/run-rust-dev-host.mjs:131` runs `cargo build --locked -p fgos -p fgos-node-addon` on every call, then copies the
  debug host (531 MB) and debug addon (224 MB) into a staged dir (`:102-118`) and again per run (`:156,164`); the host then
  re-hashes them (the Cargo.toml comment measured 2.7 s for unoptimized hashing; sha2 is now opt-level 3 in dev).
  A no-op cargo build of the workspace under load is several seconds. Agents that must use fgos:dev for working-tree code
  pay this on every verb.

### F7. Lock contention evidence

- `fgos lock-status` (read) shows all 33 registry locks free at the moment of reading; contention is not on the registry
  locks but on the seal lock (F1: a sync child spent 100 s of I/O, then `flock EAGAIN`) and the disk.
- The release gate is a single machine-wide seat: backlog row `p-oltzcvhioi` ("a supervisor release run and a lead
  release check --worktree share the one gate seat; the loser waits 30 min and fails gate-lane-busy").
- Friction records with infra classes: `disk-full-from-worktree-builds` (2), `disk-full-enospc`, `held-low-disk`,
  `shared-cargo-target-rebuild-per-worktree`, `read-verb-slow`, `installed-release-lacks-verbs`,
  `installed-release-config-schema-stale`, `review-seat-timeout`, `execution-timeout`. Open owner question
  `q-fopxiddqun`: a release failed on a full /tmp again (16 GB of closed-lane cargo targets).
- Disk: `.fgos/runtime` 2.8 GB (git-addon 1.5 GB, land 865 MB, doc-locate 403 MB), `.fgos/assignments` 561 MB,
  release store 3.3 GB (48 releases kept).

## 3. Release pipeline

- Frequency: 48 releases staged since early November; about one a day, peaks of 6 in one day (2026-11-27). Agents need a
  release whenever a plan uses a verb or fix not yet in the active release (friction `installed-release-lacks-verbs`).
- `fgos release check` cycle: a green run took 41.4 min and 40.8 min (c-72016, c-75017, 2026-12-09); `npm test` alone
  1 354-1 435 s (`plans/261208-1033-full-gate-green-under-load/reports/lead-261209-0620-closing-report.md:22,25`).
  Last recorded full `npm test`: wall 461 s, CPU 5 469 s (`.fgos/runtime/test-suite-last-run.json`), i.e. about 12 cores
  busy for 8 minutes; under a shared machine it stretches to 23 minutes.
- One gate seat per machine: a second release check waits up to 30 min and then fails (row `p-oltzcvhioi`).
  Red runs (trimmed test binaries, full /tmp) restart the 40-minute cycle.
- Land gates run `cargo test -p <changed crates>` per land (`.fgos/runtime/land/*.log`); 34 land logs kept.
- Rough cost of one "change -> usable in the active release" loop: 40 min check + stage/activate + queue wait (0-30 min)
  + any red rerun (another 40 min), i.e. 1 to 2 hours, which matches a large part of the owner's 3-8 hours.

## 4. Top 5 fixes (expected gain)

1. **Make the sync child single-flight and claim the window first.** Claim `sync.json` (or take a non-blocking
   "sync-spawn" flock) in the parent before spawning, or at the very start of the child before any WAL work; exit at
   once if another child holds it. Gain: removes the 14-18 concurrent 506 MB readers; cold verb times should drop from
   4-47 s back toward their warm times (36 ms-2 s). Small change in `invocation_doors.rs` / `sync.rs`.
2. **Stop full-scanning the ledger on the sync path.** `fetch_mapping_provenance` only needs non-compacted chains: use
   `retained()` (operations dir, 281 entries) or `scan_counts`, or keep an index/high-water mark of verified ledger
   entries; and do not write a ledger file for read-only fetches (or archive `remote-*` receipts after hours, not 30 days).
   Gain: each sync from tens of seconds or minutes to well under 1 s; doctor's event-store and git rows likewise.
   One-off relief now: `fgos git compact` archives only entries older than 30 days (1 440 today), far too little;
   the retention for `remote-*` receipts must change.
3. **Verify the release once per release, not once per process.** Write a verified stamp (digest, inode, mtime, size of
   each file) at activation and check stat-only per call, or verify lazily only on the path that execs the payload.
   Also stop `with_door` from resolving the payload for read sub-commands. Gain: ~100-190 ms per native call and per
   host re-exec (doctor makes 103), and far less page-cache churn on 117 MB per call.
4. **Cut the git preamble: no bwrap for short read-only git calls, cache the resolved repo facts per process tree.**
   Pass the host's resolved root/config to Node (env or fd) so the addon does not repeat it; batch
   `for-each-ref`/`symbolic-ref` in doctor. Gain: ~70-100 ms per call, ~2 s per doctor run; more under load.
5. **Shorten the release loop.** Let the release check reuse the land gates' already-green results for unchanged
   components (test-affected selection instead of the whole `npm test` + `cargo test --workspace`), allow two gate seats or
   queue instead of fail-after-30-min, and give `fgos:dev` a no-build fast path (skip `cargo build` when the target is newer
   than the sources; hard-link instead of copy). Gain: release check from ~40 min to ~10 min for typical changes; fgos:dev
   from seconds to the normal host floor.

Further (bigger, owner's choice): a long-lived per-project fgOS daemon (keeps the verified release, the repo facts, the
WAL index and the Node payload warm; each CLI call becomes a socket round-trip of a few ms), and moving the remaining
55 legacy routes and the `questions` Work section off Node.

## 5. Unresolved

- Exact per-row doctor timing: `fgos doctor --json` gives no row durations, and both later runs (straced and plain) were killed at 590 s; the main cost is inferred from the F1/F2 scans and the 101 seat-binding spawns, not measured per row.
  dominant cost is inferred (F1/F2 scans and the 101 seat-binding spawns), not row-measured.
- The sync children were left running (read-only rule). They will keep re-spawning while fgOS calls happen; someone with
  authority should decide whether to stop them and to run `fgos git compact`.
- Measurements were taken on an overloaded machine; warm numbers on an idle machine may be lower.
