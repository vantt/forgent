# Phase 1: Query read path: measure, break down, cut in-path work

Row: p-razedv4um5. Size: one to two agent sessions. Wave 1. Starts once HNR land point 2 is on main and its release is
activated.

## Inputs

- `reports/planner-261216-2358-leftover-reconciliation.md` § p-razedv4um5 (state, stale p18 note, causes).
- `plans/261125-2137-domain-agnostic-item-component/reports/query-bench.md` (method and every earlier table) and
  `reports/supervisor-261214-0850-git-config-memo-bench.md` there (the 9 to 4 Git children cut).
- `plans/261125-2137-domain-agnostic-item-component/phase-18-query-read-path.md` (what p18 changed: `show` folds once).
- Code: `apps/fgos/src/wiring/backlog_door.rs` (`Door::query`, `Door::view` = `View::fold_converging(self.log.read_since(0)?)`),
  `apps/fgos/src/wiring/backlog_host.rs` (`with_door`, `StoreItemLog::read_since`, `NoClaims`),
  `packages/work-item/rust/src/query/`, the event-store read path (`packages/event-store/rust/src/read.rs`,
  `open_read.rs`, `walk.rs`, `refs.rs`), `packages/git/rust/src/driver.rs` and `driver/config_memo.rs` (prior art,
  `66524523b5`), `packages/process/rust/src/containment/linux.rs` (sandbox probe).
- Spec: `docs/platform/work-state/spec.md` (query section), `docs/platform/git/spec.md` (config memo).
- Prior art first: `git log -S'read_since' -S'fold_converging' -S'config_memo'` and the event-store spec's decision
  history, to learn whether a narrower read or a cache existed and why it went (the Node consumers had `cachePath`
  view caches, retired in `c59e306753`; a Rust copy of that is out of scope here).

## Files it may write

apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/tests/backlog_door.rs,
packages/work-item/rust/src/**, packages/work-item/rust/tests/**, packages/event-store/rust/src/**,
packages/event-store/rust/tests/**, packages/git/rust/src/driver.rs, packages/git/rust/src/driver/**,
packages/git/rust/tests/**, packages/git/contracts/mutation-census.v1.json (regenerated, never by hand),
packages/process/rust/src/containment/linux.rs, packages/process/rust/tests/containment_bwrap.rs,
docs/platform/work-state/spec.md, changelog.d/261216-2346-backlog-query-read-path.md,
plans/261216-2346-work-item-leftovers-after-harden/reports/query-breakdown.md.

## Steps

1. On the activated release (land point 2 or later), with the 1-minute load average below 4, run the query bench of
   `query-bench.md` (10 warm runs each of `ready`, `order`, `what-if <id>`, `stale-blocked`, `--json`, end to end) and
   record medians, maxima and the load in `reports/query-breakdown.md` ("before"). If every median is already at most
   100 ms, record it, skip to step 6 and say so.
2. Break one `fgos backlog query ready --json` run down: `strace -f -tt -e trace=execve,openat` for children and
   files, and a timing of each stage (process start to `main`, sandbox probe, each Git child with its argv, event
   read bytes and time, fold, query, JSON out). Write the table and name, for each child, probe and read, what in the
   answer needs it.
3. Cut only work the answer does not need, inside the existing path:
   - a Git child whose fact the config memo already proves: serve it from the memo (extend `config_memo.rs`, no
     second memo);
   - a Git child or ref listing the query does not use (`NoClaims` already skips the claim port for non-claim
     calls; check what `ready`'s claim filter really reads);
   - a sandbox probe repeated inside one process: run it once per process;
   - event read or fold of streams or records the item view never reads, if the store already offers a narrower read
     (a new read port is out of scope);
   - repeated work inside `View::fold_converging` or the query functions.
4. Do not add a view cache, snapshot or index file, a cross-process probe memo, or any change to which children run
   confined. If step 5 still shows a median over 100 ms, stop after step 6 and give the lead the breakdown and the
   options with their measured gain (view snapshot under L3 "db is view", confinement of read-only Git children,
   a cross-process probe memo, or keeping the target as debt); the lead asks the owner.
5. Rebuild the host for this worktree only (`npm run fgos:dev -- backlog query ready --json` runs the working-tree
   code) and repeat the step 1 bench through the dev host, marked as dev-host numbers ("after, dev host").
6. Write the settled fact (what a query reads and spawns now) into the query section of
   `docs/platform/work-state/spec.md`, and one `changelog.d/261216-2346-backlog-query-read-path.md` fragment if a user
   sees a speed change.

## Verify

Pass when all succeed from the phase worktree:

- `cargo test -p fgos --test backlog_door`
- `cargo test -p fgos-work-item`
- `cargo test -p fgos-git` and `cargo test -p fgos-event-store` and `cargo test -p fgos-process`, for each crate the
  phase changed
- `node scripts/test-affected.mjs run --base <branch point>`
- the mutation census regenerates with no diff beyond the phase's own change (the regenerate step the land door names)
- `reports/query-breakdown.md` has the before and after tables and names the reason for every remaining child, probe
  and read (criterion 1)

## Rollback

`git revert` of the phase commit. The phase writes no state outside its worktree.
