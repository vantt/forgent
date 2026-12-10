# Live rows in the confined supervisor (phase 2)

Run 2026-12-08 ~23:25-23:30 +07 inside head `supervisor-live-after-rc` (role `head:supervisor-live-after-rc`), release
`sha256:ea6b6ada…3b169` (rc.15, contains 180703e57d, per the owner's brief). Not landed, not released, as the owner ordered.

**Result: FAIL.** Step 3 has 5 failed probe rows and the npm smoke runs no test in the cage. Nothing was retried into green.

## Preconditions

| Item | Result |
|---|---|
| `df -h .` | 92 GB free of 457 GB (above the 60 GB floor). |
| `CARGO_TARGET_DIR` | `/home/vantt/projects/forgent-worktrees/targets/head-head_supervisor-live-after-rc`. It does **not** end in `targets/head-supervisor` as step 1 says; the cage names it per head (same as the secretary's). |
| Writable directories | `$CARGO_TARGET_DIR`, `/tmp` (`TMPDIR`), the plan's `reports/` directory. **`.fgos/runtime` is read-only**: the first probe run, which sent stderr there, failed before starting. |

## Rows

| Item | Command | `can-i` | Exit | Evidence | No-cage comparison |
|---|---|---|---|---|---|
| Probe | `node test/live/head-grant-probe.live.mjs > reports/probe-supervisor.json` | deny (`node` is not a verb; raw commands are never a row) | 0 | 34 verbs: 19 served, 3 refused as expected, 7 not called, **5 failed**. Step 3 requires no failed row: **FAIL**. | Not run outside the cage. Three of the five are probe gaps that would fail anywhere (below). |
| cargo smoke | `cargo test -p fgos-execution-engine --test confinement_request --locked` | n/a | 0 | `test result: ok. 11 passed; 0 failed`. **PASS.** | Same: exit 0, 11 passed. |
| npm smoke | `npm test -- test/scripts/check-decision-citation-drift.test.mjs` | n/a | **1** | `EROFS: read-only file system, mkdir '.fgos/runtime/git-addon/e9756c489113b5d0/…tmp'`, then `git-addon-unavailable: addon not shipped on this channel`; `run-tests: ERROR: no test was run`. **FAIL.** (The secretary's run exited 0 with the same message; here the exit is 1.) | Exit 0, 26 pass. **Cage-caused**: the test runner writes the git addon under `.fgos/runtime`, which the cage mounts read-only. |
| `fgos worktree targets` | `fgos worktree targets` | ask (no row matches) | 0 | Lists `targets/head-head_supervisor-live-after-rc` (and the secretary's). PASS, with the naming note above. | n/a |
| friction | `fgos friction record --subject session:live-after-rc --layer environment --error-class live-check --disposition advisory --producer supervisor:live-after-rc --detail-stdin` (stdin "live check after rc") | allow | 0 | `outcome: written`, id `rnd:e15a862c065b961f0340b5468c46e416`. PASS. | n/a |
| mailbox | `fgos mailbox send --to head:secretary-live-after-rc "live check, ignore"` (`mailbox list` names `forgent-claude-4e` as that role) | allow (`mailbox list`: ask) | 0 | `recorded 3dd9eb5113d5ab48 for forgent-claude-4e`, path `local-next-tool-call`. PASS. | n/a |
| questions answer | `fgos questions answer q-glbkewyaqq --text "live check, ignore"` | **deny** | 1 | `questions answer is not in the grant of head:supervisor-live-after-rc (supervisor) [verb-not-granted]`. Expected refusal: PASS. | n/a |
| land | `fgos land --paths …` | allow | not run | Skipped by the owner's order. | n/a |

## The 5 failed probe rows

| Verb | Code | Detail | Cause, judged |
|---|---|---|---|
| `session start` | `identity-unavailable` | `spawnSync …/releases/sha256:ea6b6ada…/bin/fgos ETIMEDOUT` (exit 2). | Likely cage: the same release answers `fgos identity resolve` in 0.005 s from this head, so the timeout is on the spawn of the release `bin/fgos` from inside the verb, not Identity itself. Needs a no-cage run of the same argv to confirm. |
| `session save` | none | `no planned call for verb: session save` | Probe gap: the probe has no planned call for this verb. Not cage. |
| `release check` | none | `no planned call for verb: release check` | Probe gap, as above. |
| `supervisor widen` | none | `no planned call for verb: supervisor widen` | Probe gap, as above. |
| `watcher tune` | `host-output-unreadable` | `watcher.enabled is not tunable` (probe argv `watcher tune --set enabled=1`). | Probe argv names a key that is not tunable; it would fail outside the cage too. |

The five match the secretary's run (`probe-secretary.json`). Full rows are in `probe-supervisor.json`.

## Open

- npm smoke in the cage: the test runner needs a writable git-addon directory; `.fgos/runtime` is read-only in the cage.
- `session start` spawn timeout inside the cage needs a no-cage run of `fgos session start no-such-persona --name probe-dry --json`.
- The probe (`test/live/head-grant-probe.live.mjs`, owned by plan 261124-0004) lacks planned calls for three verbs and uses a non-tunable key for `watcher tune`.
- Phase text expects `targets/head-supervisor`; the cage uses `targets/head-head_supervisor-live-after-rc`.
