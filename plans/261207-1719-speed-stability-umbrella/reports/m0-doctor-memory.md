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

## Culprit named (row bisect, 2026-12-07)

Method: the doctor judges its groups in order (`GROUPS` in `apps/fgos/src/wiring/doctor/mod.rs`). A temporary per-group
log of wall time and `VmRSS` (reverted, not committed) ran the built host directly under
`systemd-run --user --scope -p MemoryMax=4G -p MemorySwapMax=0`, and `gdb` as the parent (SIGINT at the moment RSS
passed 1.5 GB) took the stack. Note: `npm run fgos:dev` is not a fair vehicle on this machine, its launcher copies
the 500 MB host and 260 MB addon twice and thrashes the full swap before doctor starts; the host binary was run directly
with the three `FGOS_*` variables the launcher sets.

| Group | Wall | RSS after |
|---|---|---|
| config | 0.3 s | 63 MB |
| confinement | 1.8 s | 75 MB |
| documentation | 9.9 s (cold cache) | 81 MB |
| git (`node-version-and-git` ... `git-incidents`) | 63 to 83 s | 100 MB |
| event-store | killed by the 4 GB cap, RSS 106 MB then 1.1 GB then 2.4 GB within 2 s | 4 GB |
| execution | 4.3 s | 102 MB |
| holder-lock | 0.2 s | 102 MB |
| identity | 21.6 s | 156 MB |
| mailbox, observe, packaging, run-supervisor, session-host, terminal | 0.3 to 4 s each | 390 MB |

**Culprit: the row `event-store-machine-id`** (the first row that needs the event-store status; `event-store-incidents`
reuses the same memoised value). Stack at the jump:
`event_store::machine_id` -> `Context::status` -> `fgos_event_store::diagnostics::status`
(`packages/event-store/rust/src/diagnostics.rs:146`, a full `read::read` of the project streams with `project: true`)
-> `read::fold_history` (`read.rs:583`) -> `order::order_retained` (`order.rs:178`):

```rust
result.concurrent.push((a.h.clone(), b.h.clone()));
```

`order_retained` builds the list of every concurrent pair of events across streams: for each event it walks all earlier
events of every other stream and clones two hash strings per pair. The list is quadratic in the number of events and,
on this machine's store (22 k attestations, hundreds of thousands of events across `refs/fgos/events/*`), reaches
GBs in seconds. `diagnostics::status` never reads `ReadResult.concurrent` (it reads `deferred`, `missing` and
`skipped_mirrors`), so the whole list is thrown away. The other readers of `concurrent` are the `events read` answer
(`read.rs:28,109,160,190,881`).

This is outside the footprint of this unit (`packages/event-store/rust/src/order.rs` and `read.rs`, shared with every
`fgos events` verb), so no fix was made here and no doctor-side workaround exists: the row has no way to ask `status`
for a read without the pairs. Proposed fix, for the owner of the event-store crate: make the concurrent-pair list
lazy or opt-in (a `ReadRequest` flag the `events read` verb sets and `diagnostics::status` does not), or count pairs
instead of materialising them. Owning proof: a test in `packages/event-store/rust/tests/` that reads a fixture with two
streams of N events each and asserts the status path allocates no pair list.

Control: with the event-store group skipped (temporary, reverted), the same `fgos doctor --json` exits 0 in 140 s wall
at 390 MB peak. So criterion 1's memory part is unmet only because of that one row.

Second finding (time, not memory): the git group spends 63 to 83 s in `Wal::scan` over 158 987 compacted-ledger files in
`.git/fgos/git/compacted` (631 MB). `scan` validates every ledger file (`compacted()` read, hex decode, digest) and is
called from `hook_wired` (`hooks_provenance`), `fetch_mapping_provenance` and the journal row, so one doctor run
validates the ledger several times. Also in `packages/git/rust/src/wal.rs`, outside this footprint.

## Fix and measurement (event-store pair list, 2026-12-07)

Fix: `order_retained` takes a `concurrent_pairs` flag; `read::read_without_concurrent_pairs` (new thin entry over
`read_from`) passes `false` and `diagnostics::status` calls it, so status builds no pair list. `read`,
`read_with_view`, `read_checkpointed`, `order::order` and `fold_history` pass `true`, so the `events read` answer
(`ReadResult.concurrent`, memo, node addon) is unchanged. Not changed (outside this unit's footprint):
`checkpoint.rs:192` seal path calls `fold_history` and still builds the list although it reads only
`events/deferred/missing`; it can use the same flag.

Proof: `a_status_read_builds_no_concurrent_pair_list_and_answers_the_rest_like_a_full_read` in
`packages/event-store/rust/tests/reader_review_regressions.rs` (two origins of 20 events: full read lists pairs, status read
has none, sequence/deferred/missing equal). `cargo test -p fgos-event-store`: 206 passed, 0 failed;
`cargo test -p fgos --bin fgos event` 35 passed, `... doctor` 199 passed.

Measure: host built with `CARGO_TARGET_DIR=/home/vantt/.cache/fgos-target-evstore`, run directly with the three
`FGOS_*` variables: `systemd-run --user --scope -p MemoryMax=4G -p MemorySwapMax=0 timeout 600 <host> doctor --json`
-> peak RSS 703 744 kB (0.70 GB), wall 2:12.7, exit code 0 (before: killed at the 4 GB cap). The four `event-store-*`
rows pass. `data.ok` is false only for rows that need the Node payload or hooks (the hand-staged manifest paths
escape the checkout, "Node rows bridge failed"), a harness artifact unrelated to memory.
