# Closing report: confinement to Rust

Written 2026-12-08 10:31 (Asia/Saigon) by head:lead-forgent-261124-1853-confinemen.

## Result

All five phases landed on main together as `180703e57d` (`land confinement-to-rust/p05`). The plan and its five
phases are set `done`.

- A confined head now gets a writable per-role Cargo build directory (resource `head-cargo-target`, spec §9.5), the
  one cause phase 1 found that kept declared verify commands from running in the cage. The cage still opens no
  `.fgos`, `.git` or release path to a grant.
- The Node twins `workspace-paths.mjs`, `resources.mjs` and `drivers/bwrap.mjs` and their tests are deleted, and their
  callers go through the host op `prepare-confinement`. The `process-facts-proc` door no longer allows
  `drivers/bwrap.mjs`.
- Phase 4 took branch 3: a peers head cannot run under `--unshare-pid` without a new run-supervisor verb for peer
  liveness. The grant is unchanged, as the plan allows (`cage-pid-namespace-spike.md`).

## Acceptance criteria

| # | State | Evidence |
|---|---|---|
| 1 | Met | Each phase's verify commands; the focused confinement tests pass (policy 26, driver 33, request 11) |
| 2 | Met | The three files are gone from `git ls-files` on main; `process-facts-proc.yaml` has no `drivers/bwrap.mjs` |
| 3 | Met as "no failure traced to this change" | No single full run was green on the branch or on main; every failure also failed on main or was attributed to load from parallel gates (`integration.md`, section Land on fg-server2) |
| 4 | Partly met: debt | `integration.md` holds the before table and the pid-namespace branch with its evidence. The live after-table rows did not run |

## Named debt

- Criterion 4 live rows: the declared verify commands, `friction record`, mail send and `questions answer` from Miu,
  each inside a confined head on an activated release that contains `180703e57d`, plus
  `test/live/head-grant-probe.live.mjs` in a confined supervisor and secretary. This needs a release activation and
  head sessions, which a lead does not start. The criterion carries no `core`/`debt-ok` mark, so it counts as `core`;
  the supervisor's order of 2026-12-08 was to close the plan, so this item goes to the supervisor and the secretary for
  a backlog row or an owner decision, and nothing here claims it passed.
- `p-oqs75qwyco` stays open, because the tighter pid-namespace design needs a new verb (branch 3).
- `p-fsg6aolefe` was marked done while this plan was still running: the supervisor reconciles it.

## Backlog

- Opened `p-7pkr6ojufv`: the holder-lock `predecessor_gate_is_killed_before_the_next_holder_proceeds` round-13 failure
  under load (commit `a5d1902d69`).

## Cleanup

No worktree or branch of this plan remains (`git worktree list` and `git branch --list 'confinement-to-rust/*'` are
empty). The land ticket `c-13588-1796669808325` ended `runner-gone` and merged nothing.

## Open items for the owner (from `integration.md`)

- There is no size budget for `head-<role>` build directories. A cold build is about 46 GB, and `fgos worktree targets --reap` removes it when idle.
- The in-cage `mailbox-record` bind looks removable. This is a RUL104 candidate and was not removed.
