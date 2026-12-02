# Tier 0: phases 1-8 landed, phase 9 interrupted (2026-12-02 13:40)

Phases 1-8 are on main. Phase 9 stopped at the release gate: at about 13:31 this lead's request socket
(`/run/user/1000/fgos/1bb8fe5392b223fe.sock`) began refusing connections, so the lead cannot read tickets, land,
raise events or send mail. The next lead resumes from the steps below. The plan table still shows phases 3 and 5 as
`draft` because the table landing was cut off. Both are landed.

## Landed commits

| Phase | Land commit | Branch landed |
|---|---|---|
| 1 | `fb4a769daa` | p01 |
| 2 | `205b830c2c` | p02 |
| 3 | `94df9e36c2` | p03c (p03, p03b superseded) |
| 4 | `570e504e2f` | p04 |
| 5 | `4604f4589e` | p05 |
| 6 | `cde23fb590` | p06b (p06 superseded) |
| 7 | `a5b44e062b` | p07 |
| 8 | `c1a8834058` | p08b (p08 superseded) |

## Phase 9: what remains

1. Read the release gate: ticket `c-610036-1796192694438`, `fgos release check --worktree
   /home/vantt/projects/forgent-worktrees/261202-0538-tier-0-process-and-shared-leaves-one-door-p09` (main at
   `4604f4589e`). If the ticket was lost with the socket, run the check again.
2. Set the source rows. Close 16 with the commits above. Keep `p-pjc36yau3r` open, because Windows clippy is not clean
   on the touched crates and CI cannot reach the step (below). Rows to phases:
   - 1: p-3edh5bpeet, p-5zazr53vd2, p-fdw5nlu3ev
   - 1 and 2: p-yahseaukly
   - 2: p-de33q7h2ds, p-mw7tpl7rky, p-vhjsoaicy5
   - 3: p-3ha3yzzsdl, p-o2wgf5g52o, p-ijbjnmrr4v
   - 4: p-edapguuh6j
   - 5: p-xqkchdr6iy
   - 6: p-wo7rsefi7n
   - 7: p-yaq4izm2x5
   - 8: p-wn7ss4iyab, p-ga5w77rudy
3. After p-wn7ss4iyab and p-wo7rsefi7n are `done`, open two rows. `fgos backlog add` refused both as near-duplicates
   while those rows were still open.
   - `packages/host-runtime/rust/src/activation.rs:22` `activated_host_bin` still runs the binary named by
     `releasePath`, with no inside-project refusal. run-supervisor and doctor call it. This is the H17 gap left on
     the Rust path.
   - `packages/execution/engine/src/credentials/store.rs:419` `is_durable_temp` is a third copy of the durable-file
     temp-name rule.
4. Open the CI row. The JSON was refused only as `merge-slot-busy`: the process-containment workflow is red on all
   three legs because cargo cannot fetch the private `pkm-core` dependency of `fgos-agent-context-engine`. This has
   been true since at least 2026-12-01. Run https://github.com/vantt/forgent/actions/runs/46822202464 (tip
   `94df9e36c2`). This is named debt for criterion 3 (`debt-ok`).
5. Set phases 3, 5 and 9 to `done` and the plan to `done`, and land with `fgos land --paths`.
6. Cleanup: hand the superseded worktrees to the supervisor. They are p03, p03b, p06 and p08 (they hold uncommitted
   copies of work that landed through the b/c branches) and p09 after the gate.

## Criteria, evidence on main `94df9e36c2` / `4604f4589e`

1. Met.
   - `/environ` reads exist only in `platform/linux.rs`; the other hit is a comment in `mapped.rs`.
   - A settle-window proof exists (`many_empty_argv_entries_in_one_scan_cost_at_most_one_settle_window`).
   - The gate-pid wait uses inotify/pidfd with a 10 ms safety cap and a fallback poll.
   - `judge_vectors.rs` owns the start-time string.
   - The bwrap end-to-end tests skip on this host, because user namespaces are refused. CI cannot run them either
     (criterion 3 debt).
2. Met.
   - Only `platform/windows.rs` and `tools/platform-probe` (standalone package, reason in
     `lead-261202-1110-tier-0-phase-02-windows.md`) call `CreateToolhelp32Snapshot`.
   - No `fn creation_time` or `fn open_for_wait` remains.
   - The Windows clippy step is in `process-containment.yml:55`.
   - The Windows `cargo check` with `-p fgos` stops in a C cross-compile on this machine (sqlite); that is the
     environment.
3. Debt (`debt-ok`): CI red on every leg from the `pkm-core` fetch (above). When the fetch is fixed, the known clippy
   warnings are listed in the phase 2 report.
4. Met. Neither script reads `/proc/<pid>/stat`. `record-mailbox-hook-fixtures.mjs:394` reads `/proc/<pid>/status`
   for ppid/pgid/sid, which the criterion does not name. The door row pattern is `/proc/(?!self/)[^/\s]*/stat\b`.
5. Met.
   - No `spawn_with_fds` in packages, apps or docs, and `fn tuple_of` is only in `control.rs`.
   - The phase 3 review found two regressions, both fixed and rechecked: the gate stripping a stale
     `FGOS_PIDNS_ANCHOR`, and a `close_range` fallback to a parent-listed fd set on kernels before 5.11.
   - The two `internal_lock_routes` quiesce tests fail only inside a PID-namespace sandbox (exit 12 `unavailable`,
     `route.rs` ~817).
6. Met. Only `random.rs` reads randomness. The door row `random-bytes` has count 2. The five crates' tests pass.
7. Met. There is a route proof `a_live_same_user_process_with_an_empty_argv_counts_as_unreadable`, and the process
   spec §6 and the changelog say the same.
8. Met. `is_own_temporary` is exported and used by `wal.rs`. The `.durable-file-` literals left in `wal.rs` are
   test-only. There is a unit test with `.durable-file-not-ours.tmp`, and the changelog fragment is present. The
   review found that no other temp shape ever existed (`42bc4c7cc0`), so a real crash cannot be stranded.
9. Met.
   - `ENV_ORDER` is gone, and the order comes from the addon (version bumped to 3).
   - `terminal-port.sh` asks `fgos identity`.
   - The door row names the script. The door check does not scan `plugins/`: row `p-f5cdjbk5lq` was opened.
10. Met. Both resolvers resolve by digest and refuse an activation inside the project, with tests. The `.fgos` walk
    test is in `test/util/host-bin-path.test.mjs`. `spawn-detached-fgos.mjs` also moved. H17 closes for the shim and
    the Node resolver. The Rust `host-runtime` path is the remainder (step 3).
11. Met. The graph spec "Implementation" line matches main, and the stale "Source (planned)" line is fixed.
12. Pending: the release gate (step 1) and the row statuses (step 2).

## What this run learned

- **Pre-existing dirt.** `fgos run` never commits a file that was dirty before the run (backlog row `p-764oahrzmy`).
  Every round that ended blocked or failed left work that no later unit could commit. Phases 3, 6 and 8 each had to be
  saved as a patch, re-applied in a fresh worktree (`-p06b`, `-p08b`, `-p03b`, `-p03c`), and, above about 25 KB, sent
  in chunks, because the request door answers `request-too-large`. That cost roughly two hours of this run.
- **Fallback walk.** On a gemini limit or lease conflict, the walk went to deepseek through pi, which failed every
  time (`p-h4iivn52op`). Runs were pinned to claude for quota reasons.
- **Land races.** `land-target-ahead`, `land-target-changed` and `merge-slot-busy` came from other sessions' and this
  lead's own widen commits. Each retry succeeded.
- **Review notes kept for the record.**
  - `environment_marked` now pays up to one settle window per contained git call when a same-user process has an
    empty env or argv.
  - `MappedControl::die_with_parent` re-implements `control::arm_parent_death_signal`: two doors for one job, a
    RUL104 follow-up.
  - The Windows `.cmd` shim accepts uppercase hex.
