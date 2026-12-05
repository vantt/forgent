# Phase 11: Measure what the owner decides on

Capability: `code:test` (measurement only; no code change). Rows: `p-vyzy7isj3z`, `p-mqxnwwhnf4`, `p-eiwz6yypdg`,
`p-7kxvzimrbp`, `p-gjurdvd6a7`, `p-tgzw6xmsru`, `p-x2ta6ba5aj`, `p-5d2e1c9a`, `p-lkankv25yz` (its canary and
run-tests cases).

## Files

`reports/phase-11-measurements.md` only.

## Steps

Each measurement names its command, the tree (sha) and the machine load; scratch copies live under
`.fgos/runtime/tmp/` and are removed after.

1. p-vyzy7isj3z: land build time with the shared target warm and cold, and the cost of downloading a release asset.
2. p-mqxnwwhnf4: for the last five done plans, where the days went (unit runs, owner waits from question timestamps,
   refused lands, waiting for a gate), read from the event store, land refusals and questions.
3. p-eiwz6yypdg: `fgos doctor` and `fgos lock-status` wall time and host/git spawn counts at HEAD, against the 12 s
   target.
4. p-7kxvzimrbp: `node bin/fgos.mjs --help` and one common verb, wall time and modules loaded.
5. p-gjurdvd6a7: two release gates meeting on this machine (from gate tickets: waits, `gate-lane-busy`), and warm
   `npm test` time.
6. p-tgzw6xmsru, p-x2ta6ba5aj: full-suite pass counts of the case-close concurrent-prune test and
   `holder_lock_gate_passes_on_a_local_mount_with_the_real_git`, from release-check logs and CI shard results.
7. p-5d2e1c9a: one `test/rust-host` run under `umask 002` and one under `022`.
8. p-lkankv25yz: the canary (`test/scripts/run-test-canary.test.mjs`) and run-tests real-run failures read from their
   new diagnostics (`de5393f034`, `e1796a7e97`); name each cause found or "not reproduced".

For each row the report says: close (with the number that meets its done-when), keep open (with the number), or an
addition for the owner (problem, evidence, benefit).

## Verify

The report exists and every row above has a number and a disposition.

## Rollback

Delete the report.
