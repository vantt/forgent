# Closing report: heads stop asking to run read verbs, and the keeper does the cleanup

Branch landed: `heads-ask-less-and-the-machine-tidies/close` (it contains the whole `.../plan` branch), tip `814565f8e5`, landed as `330ca3b20f`.
Rows closed: `p-3attbwpqby`, `p-4hrd4znxmj`.

## Criteria

| # | Mark | Result and evidence |
|---|---|---|
| 1 | core | Met. Every manifest leaf says `effect: read` or `write` (`test/cli/fgos-manifest.test.mjs`), and a declared read is never asked of any persona (`no_read_of_the_command_manifest_is_asked_of_any_persona`). The private stores `session read` and `friction show` stay closed (`a_read_runs_for_every_head_and_a_closed_read_is_refused_with_no_row`). |
| 2 | core | Met. A write no row allows is still asked: the permission suites of `fgos-session-host`. |
| 3 | core | Met. Catch-up, cases of done plans, kept worktrees and the addon build each have `a_keeper_run_...` tests in `apps/fgos/tests/supervision_verbs.rs`. |
| 4 | core | Met. The same tests run the keeper twice; a failing step raises one event and the next step runs. |
| 5 | core | Met. The skills and the standing rule say the machine does it. What the keeper leaves is printed by `fgos keeper run` and kept in `.fgos/runtime/keeper/cleanup-kept.json`. |
| 6 | debt-ok | Nothing is hidden: text loaded for heads and workers tells them to use `gh` and `ssh`. The uses are in `research-261223-0904-git-credential-use.md`. No actual run was measured. |
| 7 | core, live-proof | Follow-up below. |

## Closing gate

Ticket `c-589061-1798035802451`, on tip `76163a30f3`, green on all four checks (Node suites, Rust suites, authority, format)
with `noNewRed: true`. It ran outside a sandbox, so the `a_keeper_run_...` tests, which skip themselves in one, really ran.

The landed tip is not the gated tip. While the gate ran, main changed three skill files, one instruction, one spec and plan
texts, and the land stopped on two generated files (`land-conflict-aborted`). The coding doctrine's rule for that case was
followed: take main's copy, regenerate, land again, with no second gate. Compared file by file, `814565f8e5` differs from
`76163a30f3` only in bytes equal to main and in the regenerated `rules.json` and mutation census. The architecture, census,
packaged-definitions, mirror and manifest tests pass on it; the projection tests pass on a writable copy of it.

The last reviewed run settled as `execution-failure`: its `cargo test --workspace` was red inside the worker's sandbox and one
reviewer seat returned no report in round 2. The other seat passed both rounds. The gate passed the same Rust suites.

## Follow-up: criterion 7, owner `lead:SUPERVISOR`

Due one week after the release that carries this plan is activated. Two counts for that week, taken on the host: owner
questions whose ref starts with `case:head-window-` (under 5; 43 before), and mails that ask for one of these cleanups (none).

## Named debt

1. `~/.ssh` and `~/.config/gh` stay visible to confined seats (criterion 6).
2. If the keeper dies between two writes, two addon builds can overlap: one wasted build, no corruption.
3. `fgos can-i identity` answers `ask` for the bare form although the call runs.
4. A done plan's case whose attempt died without a settle stays open. The keeper names it `reservation-live` on every run;
   `fgos workflow close` by hand closes it.
5. `core/skills/_shared/catchup-self-recovery.md` still describes the removed verbs `fgos catchup` and `fgos approve`.

`p-7pgk2ppji2` (the supervisor closes cases of done plans) may be answered by the keeper's case step; the secretary judges.

## Run frame

About 56 of the 63 approved dispatches and 23 of the 24 approved writing runs, over all cases of the plan.

Dispositions of every validation, review and gate: `lead-261223-0845-wave-1-validation-dispositions.md`,
`lead-261223-1020-wave-1-code-review-dispositions.md`, `lead-261223-1452-phase-7-last-run-dispositions.md`.

## Left for the machine

Superseded worktrees, every tip contained in the landed branch: `-p03`, `-p04`, `-p05`, `-p07`, `-plan`. Open cases of this
plan: `wf-run-1797997575896-93224ba4`, `wf-run-1797999320062-da1f8253`, `wf-run-1798006369106-01bb2d57`,
`wf-run-1798033464756-80281c15`. The keeper removes and closes them once the release with this change is active.
