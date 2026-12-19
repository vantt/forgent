# The 25 land-gate-failed records, grouped by cause

Measured 2026-12-18 by the planner of backlog row `p-ein2j3mkf7`. Inputs: `fgos friction list --json` (class
`land-gate-failed`, 25 records, 2026-12-13 05:54 to 2026-12-15 09:26 UTC) and the gate logs the old land door left in
`.fgos/runtime/land/land-<pid>-<start ns>-<attempt>.log`. Each record was matched to its log by start time (the
record's time minus the duration in its detail); 21 matched within 35 s. Four did not: #8 matched one log 32 minutes
after its computed start (an attempt-7 retry log), and #16, #18 and #19 have several candidate retry logs, so their
cause is the nearest one and is marked *approximate*. Records #5 and #14 were written by hand and name their cause.

## The fact that reframes the row

The land door has run no gate since 2026-12-16 (plan `261215-1220-land-trunk-transaction-only`; `docs/platform/land/spec.md`
§4 lists `land-gate-failed` among the retired codes). No record of the class exists after 2026-12-15, so the class
count has already fallen to zero. The checks did not go away: they moved to the coding domain's pre-land verification
(`domains/coding/AGENTS.md`, `fgos coding verify --base <target>`). The question this report answers is which causes
moved with them and are still avoidable.

## Groups

| Group | Records | Count | Cause | Status today | Owner |
|---|---|---|---|---|---|
| A. Machine load from concurrent heavy gates | #1, #3, #4, #5, #6, #8, #22 | 7 | Two lands each built their own cargo target and filled the disk (`linking with cc failed`, 18 GiB to 369 MiB free, #3 to #5); `architecture.test.mjs` read the authority model with the host's 5 s timeout (#6, #8, #22); the plan check's `resource-check` spawn timed out (#1) | Removed: land runs no build (2026-12-16), and the architecture test reads with a 60 s hang guard (`443f93c6f9`). Remainder: the pre-commit hook's plan check still reads the authority model through `scripts/lib/host-bin.mjs` with the 5 s default (one record `plan-check-authority-model-timeout`, 2026-12-18) | Plan `261217-2109-plan-contract-node-check-retired` (hook moves to `fgos coding plan check`, script deleted) |
| B. Tests that fail under load and pass alone | #2, #9, #16*, #17, #18*, #19*, #25 | 7 | ETXTBSY: a test writes an executable and runs it while another thread's fork holds it open (#2 `controller_launch.rs`); a stub head under the sandbox's private `/tmp` (#9, #17); BrokenPipe on a door that refuses before reading stdin (#16, #19); attempt-lock handover timing (#25); a defaulted question state (#18) | Fixed test by test after the records: `443f93c6f9` (gateway_control ETXTBSY, context_engine BrokenPipe), `ca923530ac` (assignment_runner and others through `fgos_process::test_support::install_script`), `41f82483a9` and `c2f53aece8` (supervision_verbs), `c11f4f9c1c` (questions_head), `4a69316784` (defaulted). **Still alive:** the ETXTBSY class (95 Rust files both set a 0o7xx mode and spawn a command; 15 use `install_script`; `controller_launch.rs:648,752` still write and run raw), and two new causes seen in `fgos coding verify` since: `mailbox_body` test (`git-driver-io: No such file or directory`, 2 records) and `git-addon-unavailable: digest mismatch` across the Node suite (`verify-addon-digest-race`, 32 of 44 failures in one run) | **This plan**, phases 1 to 3; `p-egzfva5zkx` (gateway_control ETXTBSY) is a source row |
| C. Red the branch did not cause | #7, #13, #14, #15, #20, #21, #23 | 7 | Trunk red: the one-door census row stale on two branches (#7, #21), main's node addon not compiling (`E0603`, #23, a paths land); another session's pending backlog row citing D-local ids, rendered into every land's tree (#13, #14, #15); D-local ids in `component-authority/spec.md` (#20, not attributed to its branch or to trunk) | The pending-row path is gone: land renders no work-item file, and `fgos backlog checkpoint` reports a bad file as a per-file finding. Trunk red met at verify stays | `p-ch3ylgdvwj` (trunk verifier), `p-4k7nx6y7yu` (trunk red), plan `261218-1502-review-findings-and-red-origin` (red-check origin, owner question `q-qmfoj45uwe`) |
| D. A real defect in the branch, caught as designed | #10, #11, #12, #24 | 4 | One new authority violation (#10), a parked phase without its `Parked:` line (#11, #12), unformatted Rust (#24) | Not avoidable as refusals. #24 cannot recur: `verify.regenerate.run` runs `cargo fmt --all` first. The plan check now also runs at `ready` | none |

\* approximate match, see above. Total: 7 + 7 + 7 + 4 = 25.

No record showed the causes of `p-3ycelhhfa5` (stale test not selected) or `p-cjwu5qtesl` (no clippy at the gate);
those rows stay as they are.

## Baseline for the re-measure

The successor signal is a red `fgos coding verify` that is not the branch's own defect. On this machine
`.fgos/runtime/coding/verify/*/*.json` holds 8 records since 2026-12-16: 2 green, 5 red at `tests`, 1 red at
`authority`. Friction since 2026-12-16: `test-flake-under-load` 2, `verify-addon-digest-race` 1,
`plan-check-authority-model-timeout` 1, `plan-check-forces-addon-build` 3 (the last two are owned by plan
`261217-2109`). Plan phase 4 repeats this count with the same query.

## Ideas for the owner (not in the plan, RUL104)

1. **A guard that keeps Rust tests on `install_script`.** Door rows scan only Node files under `src/` and `bin/`
   (`test/architecture.test.mjs`), so nothing stops a new test from writing and running a raw executable again.
   Benefit: the ETXTBSY class stays closed. Evidence: 7 fixes of that one class since 2026-12-13 (`443f93c6f9`,
   `ca923530ac` and this plan). Cost: the door-row scan reads Rust test files, a new reach for an existing mechanism.
2. **`fgos coding verify` respects the machine's free-disk floor.** The land door asks
   `fgos_run_supervisor::controller::launch::worker_start_hold` before it builds anything; verify builds in each
   worktree's own target and does not ask. Evidence: disk ran out under two concurrent gates on 2026-12-13 (#3 to #5),
   and the machine was at 100 % on 2026-12-16 (`execution-timeout` record). No verify has failed on disk since the
   split, so this is not proven to be needed.
