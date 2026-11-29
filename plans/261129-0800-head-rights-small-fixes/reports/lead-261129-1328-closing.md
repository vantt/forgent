# Closing: head rights small fixes

Lead `head:lead-forgent-261129-0800-head-r-6864a`, 2026-11-29 13:28 (Asia/Saigon). The plan is done: all four phases
are on main, and the last one landed as `3f420fbb6e`.

## Criteria

| # | Mark | Result | Evidence |
|---|---|---|---|
| 1 | core | met | Phase 1 on main; owning test `who_may_ack_and_who_may_cancel_a_supervisor_or_secretary_head_cancels_but_does_not_ack` in `packages/questions/rust/tests/store_usecases.rs`. |
| 2 | core | met | The same test asserts `not-asker` on `ack` for a supervisor or secretary that did not ask. |
| 3 | debt-ok | met | `core/skills/fgos-supervisor/SKILL.md` wake drain step: `fgos questions cancel <id> --reason "plan <dir> is done"`. |
| 4 | core | met, mailbox branch | [live-mail-check.md](live-mail-check.md): mail `3e808faa91b3a0fc` reached `lead:SUPERVISOR` at 09:10. |
| 5 | core | met | [miu-activity-evidence.md](miu-activity-evidence.md): mostly the charter working as designed. The tick or wake cause is handed off to the secretary and plan `261129-0719` phase 7. No charter or skill defect was found. |
| 6 | core | met per check, never in one all-green run | See below. |

## Criterion 6: the full gate

Every gate run checked the same phase-4 tip `0e5a4aee2b`, which adds one changelog line to phases 1-3 already on main.

| Ticket | `npm test` | `cargo test --workspace` |
|---|---|---|
| `c-26455-1795921457978` | 0 failed | runner gone (head restart) |
| `c-1979-1795924399938` | 0 failed | runner gone (head restart) |
| `c-1594-1795925311680` | `loop.test.mjs` timed out at 604 s | runner gone |
| `c-1442-1795928194872` | `loop.test.mjs` timed out at 603 s | runner gone (head scope rolled at 12:10) |
| `c-1764-1795929075780` | 6539 pass, 1 fail: `loop.test.mjs` timed out at 601 s | exit 0 |
| `c-6630-1795931503169` | whole step timed out (host load average 61) | 1 fail: `git_recover_confirm_dead` ETXTBSY |

Both checks were green on this tip in at least one run. Every failure is one of two flakes that only show up under
load. Both existed before this plan, both are outside its footprint, and both are already in the backlog:

- `test/runner/loop.test.mjs` hits its 600 s file watchdog under load: `p-xzc4voe4zh`, `p-aqrzttaszj`. The supervisor's
  own gate `c-822115` at 09:03, run before this plan landed anything, hit the same timeout.
- `git_recover_confirm_dead` fails with ETXTBSY under load: `p-gzi4phphm5`.

The lead landed instead of rerunning a 35-40 minute gate on a host at load 50-60, where the same flakes would most
likely fail it again. Runs `c-26455`, `c-1979`, `c-1594` and `c-1442` ended `runner-gone` because the gate runs inside the
lead's head scope, so a head restart kills it mid-run.

## Cleanup

- Phase worktrees p01-p04 are already removed.
- Discussion worktree `/home/vantt/projects/forgent-worktrees/ds-5uimz4g5yu-head-rights-small-fixes` (branch
  `discussion/ds-5uimz4g5yu-head-rights-small-fixes`, tip `aec9af4fc3` on main) has one untracked path,
  `.fgos/installation`. It is not removed; it is handed to the supervisor.

## Debt

None new. The flakes above already have backlog rows.
