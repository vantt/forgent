# Live rows in the confined secretary (phase 3)

Run 2026-12-08 ~23:15-23:25 +07 inside head `secretary-live-after-rc` (role `head:secretary-live-after-rc`). Not landed, not released, as the owner ordered.
Result: **FAIL on two required rows; nothing was retried into green.**

## Preconditions

| Item | Result |
|---|---|
| `reports/activation.md` (phase 1) | **Missing.** Phase 1 never wrote it, so no digest, rc tip sha or ancestry check is recorded. The head's own release is `sha256:ea6b6ada…3b169` (from the error paths below). |
| `reports/no-cage-baseline.md` | **Missing.** No no-cage comparison could be attached to the failures below. |
| `df -h .` | 99 GB free of 457 GB (above the 60 GB floor). |
| `CARGO_TARGET_DIR` | `/home/vantt/projects/forgent-worktrees/targets/head-head_secretary-live-after-rc`. This does **not** end in `targets/head-secretary` as step 1 expects; it is a per-head directory. |
| `fgos session list` | `identity-unavailable` (spawnSync of the release's `bin/fgos` ETIMEDOUT). |

## Rows

| Item | Command | `can-i` | Exit | Evidence |
|---|---|---|---|---|
| Probe | `node test/live/head-grant-probe.live.mjs > reports/probe-secretary.json` | n/a | 0 | 34 verbs: 20 served, 2 refused as expected, 7 not called, **5 failed** (below). **Step 3 requires no failed row: FAIL.** |
| cargo smoke | `cargo test -p fgos-execution-engine --test confinement_request --locked` | n/a | 0 | 11 passed, 0 failed. PASS. |
| npm smoke | `npm test -- test/scripts/check-decision-citation-drift.test.mjs` | n/a | 0 (misleading) | **No test ran.** `EROFS` on `.fgos/runtime/git-addon/...`, then `git-addon-unavailable: addon not shipped on this channel`. The runner printed "no test was run". **FAIL.** |
| friction | `fgos friction record --subject session:live-after-rc --layer environment --error-class live-check --disposition advisory --producer secretary:live-after-rc --detail-stdin` (stdin "live check after rc") | allow | 0 | `outcome: written`, id `rnd:f22bcdd042b2373e27071024d6b70c78`. The first try, with a bare positional note, was refused `friction-invalid-input`; the verb needs the flags shown. |
| mailbox | `fgos mailbox send` to the supervisor head | allow | not sent | `fgos mailbox list` shows no supervisor head and `fgos slots` shows `live: 0`; no supervisor head is live, so no mail was sent. |
| throwaway question | `questions ask` then `answer` then `cancel` | allow / allow / allow | 0 / 0 / 0 | `q-glbkewyaqq` asked (stage `discovery`, text "live check, ignore"), answered with `--text`, then cancelled with `--reason`. Two earlier calls were refused for wrong flags (`--answer`, no `--reason`) and changed nothing. |
| `fgos worktree targets` | n/a | `ask` (no row matches) | not run | Step 4 mentions it only for the supervisor. |
| `fgos land --paths` | n/a | allow | not run | Skipped by the owner's order. |

`can-i` for the other step 5 verbs: `friction record`, `mailbox send`, `questions ask`, `questions answer` and `questions cancel` all answered `allow`.

## The 5 failed probe rows

| Verb | Code | Detail |
|---|---|---|
| `session start` | `identity-unavailable` | Identity did not answer: spawnSync of the release `bin/fgos` ETIMEDOUT. |
| `session save` | none | No code or detail in the row. |
| `release check` | none | No code or detail in the row. |
| `supervisor widen` | none | No code or detail in the row. |
| `watcher tune` | `host-output-unreadable` | `watcher.enabled is not tunable`. |

Full rows are in `probe-secretary.json`.

## Not compared

No no-cage comparison exists because `reports/no-cage-baseline.md` is not in this checkout. The verdict on whether these failures are cage-caused or already present without the cage is open until that file exists or a baseline run is made.

## Open for the lead or supervisor

- Phase 1 has not produced `activation.md`; this run is not tied to a verified rc.
- Identity timeouts (`session list`, `session start`) and the `EROFS` on `.fgos/runtime/git-addon` need a cause.
- `CARGO_TARGET_DIR` naming differs from the phase text.
