# Lead handoff, 2026-12-08 15:10 (head:lead-forgent-261208-1033-full-g-42050)

Local, untracked. Written because the head-request socket answers `reply-timeout` to every verb since about 14:50,
when `/` on fg-server2 reached 100% for the second time (13:02 and 14:50). No event, mail, land or run could be sent.

## On main

| phase | state | main commit | note |
|---|---|---|---|
| 9 | done | 347b164ecf | reconciliation check exits 0 (230 rows) |
| 7 | done | 54fd3271c5 | node --check before commit, `--` before the path, checks the exact commit set |
| 1 | running | db92eaade7 | split landed (94 cases, 8 files); host timing, leak and scout-case cause still unmeasured: take from phase 10's release check |
| 2 | running | 762cb29ba1 | Rust multiprocess 20/20 under load (lead seat); node borrow cases 20x not run (no host seat) |

Phase table landed at 5efaa8a2c3 (7, 9 done; 1 running). Phase 2 is still `ready` in the table: set it `running`.

## Not landed

- Phase 5, branch `full-gate-green-under-load/p05`, worktree `...-p05`, tip d1115aa3f5: reviewed and rechecked
  (unrunnable `--test` refused; repeated `--test` kept, the land door dropped all but the last before;
  `.ts/.mts/.cts`; loader flags; `when` filter; gloss). Land refused on an unrelated fgos-crate test
  `wiring::dispatch_subs::tests::a_harness_probe_that_does_not_record...` (tests.rs:884): it reads the machine's
  global `~/.fgos/config.yaml` (modelPolicies only for gemini, so `tier-cell-missing`). Footprint widened with
  `apps/fgos/src/wiring/dispatch_subs/tests.rs` (criterion 10). The isolation unit (ticket c-981611-1796715937144,
  unit-run-1796715937993-bda745a4) died on ENOSPC with no change. Next: rerun that unit, then land p05.
- Phase 4, worktree `...-p04`, uncommitted edits in head_request.rs and its tests (env scrub, holder in refusal,
  two tests). Continuation ticket c-982731-1796715971325 most likely died on ENOSPC. Next: rerun the continuation
  (prompt asks to prefer existing records over the new `<k>.holder.json` sidecar).
- Phase 3 and 6: parked under q-5gejrw2neo (no unconfined seat); phase 8: parked under q-f6t2isjmw3.
- Phase 10: waits on all.

## Findings for the closing report

- Land door kept only the last `--test` (fixed in p05, `apps/fgos/src/wiring/supervision.rs:520`).
- Shared land cargo target raced (doctest extern crates missing while other lands built) on p02's first land.
- Phase 7 deferred: refusal detail dropped at `src/runner/work-dispatch.mjs:213`; 30 s check timeout can falsely
  refuse under load; `.js` JSX in outside projects is refused (criterion 8 names `.js`; owner choice).
- Loop retry case halts with exit 1 on an infra errorClass missing from `RECOVERY` (`src/runner/recovery.mjs:129-175`);
  diagnostic message now prints `dispatched` and `logs`.
- Machine seat pool is 4; dispatching more refuses `lane-pool-full` after 15 min. Every seat, including the lead's,
  is confined (non-initial PID namespace, no user namespaces).
- Lead loop evidence (scratchpad, not durable): mailbox_routes 20/20, questions_head 20/20, host interrupt 20/20,
  holder-lock multiprocess 20/20, all at load average 18-28.
