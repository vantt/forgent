# Closing report: stabilize speed, resources and flaky tests (phase 12)

Lead `head:lead-forgent-261205-1653-stabil-16119`, 2026-12-07.

## Outcome

Every code phase is on main. The integrated release check on main `c40604347037` is green (ticket
`c-11345-1796659800755`). Phase 9's code is on main, but its gate is not active until the owner writes the
`land.gates` entry (q-u2iwvx2cct A), so phase 9 stays parked and the plan stays `running` until that lands. One
core criterion is short: the confined mailbox test (criterion 6) failed once in 17 full-suite runs after its fix
(question below).

## Release checks of this phase

| Ticket | Tip | npm test | cargo test --workspace | authority check |
|---|---|---|---|---|
| c-1749-1796651500389 | 4eba2dd068 | green, 6697 tests | timed out at 30 min (TMPDIR on disk) | green |
| c-3064-1796656292351 | bcccc470f7 | 1 red: merge-gate no-wait bound (p-3s3x2sjk7e) | green, 5459 passed | green |
| c-11345-1796659800755 | c40604347037 | green, 6670 pass, 0 fail, 27 skipped (1303 s) | green, 5457 passed | green |

The cargo step is back on `TMPDIR=/tmp/r` (d74ba089a3); npm stays on `/var/tmp/r`. q-nlnb3a7zf6 is cancelled as
moot. The merge-gate fix (c406043470, row **p-3s3x2sjk7e**, for the secretary to close): `DEFAULT_LOCK_WAIT_MS` is
exported from `src/runner/merge.mjs`, and the no-wait refusal is asserted under half of it instead of 5 s of machine
time. A refusal that waited would take the full 60 s against a holder that never releases, so the proof still
fails if it waits. Footprint widened for it under criterion 12 (ticket c-7588-1796658558590).

## Rows

| Row | Status | Evidence |
|---|---|---|
| p-vev2ruylen | done | 73d94867f2 (phase 1) |
| p-qkrdwo5xj6 | done | 29e2774cf3, d6e7d11f30; nightly run 47805532153 (2026-12-07) ran "Run mutation tests" to success |
| p-6ewcirmom5 | done | `stress.yml` (29e2774cf3); first scheduled run 47643174574, counts below |
| p-xzc4voe4zh | done | 29e2774cf3 (`release-packaging.test.mjs` pins the toolchain install) |
| p-3cqqsdefmb | done | e0d4b8bafd (phase 3) |
| p-mepuhdcxuy | done | 326ff57bc9 (phase 4) |
| p-gzi4phphm5 | done | 326ff57bc9 (phase 4) |
| p-k4tf5aerpc | open | 0016b2c908 (phase 5); the gc case's hidden-argv sensitivity is named debt (q-utf5q4rzfn A) |
| p-lkankv25yz | open | activation gate fixed in 0016b2c908; run-tests and canary cases clean in the last 5 full gates (since the /tmp quota fix); the done-when asks for 10 |
| p-2ti4sg4kph | done | 88f734c2f9; the linked-worktree test ran and passed in c-3064 (ok 4590) |
| p-wwegrs5c6e | open | 88f734c2f9 fixed one cause (hook lock wait); the pair test failed once after it (c-2681, 16:59, "both heads registered") and passed 16 of 17 full suites since the fix, the last 10 in a row |
| p-kvqp2ih4mf | done | 312a159ec8 (phase 7) |
| p-qetjbjkmwr | done | 7bed540227, ac4293f99e (phase 8) |
| p-q7rjys3wgu | done | 7bed540227, 11398db701, d74ba089a3; no EDQUOT since npm moved to `/var/tmp/r` |
| p-sejldapfcy | open | code 74d0aece41 (phase 9); waits for the owner's `land.gates` write (q-u2iwvx2cct A) |
| p-tslryr3buq | done | 92cd993290, ec7c602491 (phase 10) |
| p-owuhoifa2p | done | 8c890a6016 (phase 13) |
| p-fa33vwklcm | done | 32764f2a90 (phase 14) |
| p-zuw4pmzwxq | done | dd4de0d455, cda2b3da9d (phase 16) |
| p-kocmvdgak7 | done | efa191d2e3 (phase 17) |
| p-uagjwlfowo | done | closed with the plan's evidence (316509a052, `release_check_*` tests in `head_request.rs`) |
| p-2jadgugfkp | done | closed with the plan's evidence (f35cb010c2, 03b1aafaa7, gate-step scope tests) |
| p-7kxvzimrbp | done | phase 11: help is served by the host (0.006 s); a payload verb starts in 0.14 s |
| p-x2ta6ba5aj | done | 89056e639a dropped the wall-clock bound; the test passed 128 of 128 full `cargo test --workspace` runs in the release logs |
| p-tgzw6xmsru | done | passed 56 of 56 full-suite runs in the release logs, after 20 of 20 solo runs (plan 261204-0149); no failure recurred |
| p-vyzy7isj3z | open | phase 11: cold 107 s, warm 0.14 s (dev host); land path and download not measured |
| p-mqxnwwhnf4 | open | phase 11: unit work is 2-26 % of a plan's span; the rest has no per-step timestamps |
| p-eiwz6yypdg | open | phase 11: `fgos doctor` 56.4 s, 13 441 spawns (10 578 `ssh-keygen`) against the 12 s target |
| p-gjurdvd6a7 | open | warm `npm test` 1315 s at concurrency 6 (c-3064) next to the cold 1435 s; two gates meeting not observed |
| p-5d2e1c9a | open | no umask run: neither a unit seat nor this lead's confined session may run a compound `umask` command |

Draft plan `261117-0831-mail-frame-reword-remeasure` phase 1 names the same flake as p-wwegrs5c6e; it is not done
by this plan while that row stays open.

## Carried-in checks

- Phase 6: `instruction-projections.test.mjs` and the mailbox pair test ran unskipped in the release check (ok
  4589, 4590, 3726). The staged-change negative case and the 20-runs loop could not run in this lead's confined
  session (no host for a worktree run: `CONTEXT_ENGINE_HOST_UNAVAILABLE`); the release history above stands in
  for the loop.
- Phase 8: `run-tests.test.mjs` green in c-3064.
- Phase 11, p-5d2e1c9a: not run (above).
- Phase 5: named debt as recorded.

## Stress run 47643174574 (2026-12-06, debt-ok part of criterion 2)

Three rounds of five shards. `stress-failure-counts.txt`: `fgctl-stage.test.mjs :: A release build whose addon
compile fails is refused before any file is staged` failed 3 of 3 rounds; the run predates that test's fix
(cda2b3da9d, 2026-12-07), so a later scheduled run is the evidence for the current code. The file also has a
`:: ?` line (3 of 3) with no test name: the count script did not name one failure.

## Named debt

- Criterion 2 [debt-ok]: the stress counts above come from code before cda2b3da9d.
- Criterion 5: the gc case's hidden-argv sensitivity (q-utf5q4rzfn A, p-k4tf5aerpc open).

## Additions for the owner (not built)

- **Build once and download** (p-vyzy7isj3z). Problem: every land and release rebuilds the same code on each
  machine. Evidence: cold 107 s vs warm 0.14 s for the dev host alone. Benefit: lands stop paying a cold build.
- **A wait record** (p-mqxnwwhnf4). Problem: about 85 % of a plan's wall time is outside unit runs and no store
  says where. Evidence: the phase-11 table. Benefit: one start/end pair per lead turn and land wait splits it.
- **Moving the CLI's verbs off `bin/fgos.mjs`** (p-7kxvzimrbp). Problem: a payload verb opens 484 module files.
  Evidence: 0.143 s for `fgos workflow list` vs 0.008 s for a Rust verb. Benefit: small today; worth it only if a
  verb turns slow.
- **Doctor's `ssh-keygen` spawns** (p-eiwz6yypdg). Problem: 56 s, four fifths in 10 578 `ssh-keygen` runs.
  Benefit: doctor inside its 12 s target.

## Open questions

- q-cgrf5wfwr6: keep p-wwegrs5c6e open as named debt (A, the default) or reopen phase 6 for a second cause (B).
