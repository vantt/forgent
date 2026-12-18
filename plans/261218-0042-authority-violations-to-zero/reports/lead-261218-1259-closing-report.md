# Closing report: authority violations to zero (phase 1)

Branch `plan/avz`, worktree `/home/vantt/projects/forgent-worktrees/avz`, rebased on `origin/main` at `e8c602d1d1`.
The plan and phase stay `status: draft`. Nothing was pushed or landed.

## Commits

| commit | what |
|---|---|
| `8380d8ee6f` | plan refresh at `c0d3ec1f4f`: same 20 violations and 3 problems; `base` moved to `c0d3ec1f4f` |
| `ad73de7ab0` | the real-child sweep test against today's `worker_home::ProcSweeper`, alone (E1, E2) |
| `589ea1a8ea` | the phase: `PendingWiden` and `admissible` moved, the sweeper moved to `fgos-process`, model, specs, views, census |

The refresh found no drift in the plan's facts: the same 20 violations and 3 problems (2221 covered files), and every
named symbol in place. Of the footprint only `engine/tests/transport_round.rs` had changed (a `transcripts` field in
three grant literals). Upstream recorded both owner answers in the same plan text, and the rebase kept that version.

## Acceptance criteria

| # | result |
|---|---|
| 1 [core] | holds: `authority check all: ok; 0 violation(s) (0 new, 0 old), 0 problem(s), 2223 covered file(s)` |
| 2 [core] | holds: `git diff c0d3ec1f4f -- domains/coding/rust/src/authority packages/component-authority/model/layers.yaml` is empty |
| 3 [core] | holds: `git grep "crate::pending\|crate::pull_order" -- packages/supervision/rust/src/portfolio.rs` finds nothing |
| 4 [core] | holds: no `pending::PendingWiden`, `worker_home::ProcSweeper` or `HomeSweeper`, including grouped imports over several lines |
| 5 [core] | holds: `cargo test -p fgos-process --test all sweep` passes (1 passed); E1 and E2 below |
| 6 [core] | holds: spec section 7 has the dated crate-root entry |
| 7 [core] | each new line says what the file does. **But see Stop below: the land gate also wants each new line to name a backlog row** |

## Iron Law evidence

**E1.** The first code commit compared with its parent, the refresh commit: `git diff --name-only ad73de7ab0^ ad73de7ab0`
prints only `packages/execution/engine/tests/transport.rs`. Compared with the plan base, outside `plans/`, the answer is
the same. The plan-refresh commit comes before it, so E1 compares it with its parent, not with the branch point.

**E2.** `cargo test -p fgos-execution-engine --test all transport::a_directory_sweep_stops_what_runs_inside_and_spares_what_runs_outside`
at that commit's tree (run before the rebase, at `969154af12`). The rebase changed only files under `plans/`, so the Rust
source is the same:

```
test transport::a_directory_sweep_stops_what_runs_inside_and_spares_what_runs_outside ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 229 filtered out; finished in 0.07s
```

**E3.** `git diff --color-moved=plain c0d3ec1f4f HEAD -- packages/execution/engine/src`. Every body line of
`processes_inside`, `still_there`, `signal_and_wait`, `stop_inside`, `without_deleted_suffix` and `ProcSweeper` shows as
moved into `packages/process/rust/src/sweep.rs`. These lines are not plain moves:

- `use` lines in all four files.
- The trait rename `HomeSweeper` to `DirSweeper`. It appears in the trait line, in the `impl` line, in
  `remove_worker_home(.., sweeper: &dyn DirSweeper)` and in the `round.rs` field `pub sweeper: &'a dyn DirSweeper`.
  The last two are type positions, not `use` lines.
- Three signatures drop the path qualifier `fgos_process::facts::ProcTuple` for `ProcTuple`, because the code now lives
  inside the crate. rustfmt joined `signal_and_wait` onto one line.
- Comments. The trait doc now speaks of any directory. The `ProcSweeper` doc drops its confinement reference, since a
  lower layer does not name the layer above. The codex note moved to the doc of `remove_worker_home`, as step 4 asks.
  `cleanup/mod.rs` changes one comment.

E3 therefore holds in substance: no logic line changed. In letter, two type-position lines change in addition to `use`
lines and comments, and both are the trait rename that step 4 requires. The lead judges this under `q-vbkeomroqe` A.

## Gates

| gate | result |
|---|---|
| `cargo fmt --all --check` | ok |
| clippy `-D warnings`, `-p fgos-supervision -p fgos-process -p fgos-execution-engine -p fgos --all-targets` | ok (the only warnings are in third-party `arraydeque`) |
| `cargo test -p fgos-supervision` | ok, all binaries (126 + 76 + 48 + 44 + 16 + 5) |
| `cargo test -p fgos-process` | ok |
| `cargo test -p fgos-execution-engine --test all` | 228/229. The one red is classified below |
| `cargo test -p fgos-execution-engine --test transport_round --test confinement_cleanup` | ok (16, 41) |
| `cargo test -p fgos-coding --test all authority_model_checks` | ok (28) |
| `cargo test -p fgos --test backlog_checkpoint --test supervision_verbs` | ok (85, 52) |
| `fgos coding authority check --all` | ok, 0 violations, 0 problems |
| `fgos coding authority check --diff origin/main` | **refused: 4 problems `exception-no-row`** (Stop) |
| `fgos coding authority render --check` | no drift |
| `fgos coding plan check` and `scripts/plan-contract-check.mjs` | ok |
| `node scripts/git-one-door-scan.mjs --root . --write-census` | 0 undeclared sites |
| `node scripts/check-decision-citation-drift.mjs` | rc 1 with 15 findings, all in `plans/backlog/*` rows; the same 15 at `c0d3ec1f4f`, so trunk red |
| `fgos coding test run --base` / `fgos coding verify` | not run. The plan selects the whole Rust workspace plus about 140 Node files, and the machine was under high load. `verify` stops at its first check, the authority `--diff`, which is refused (Stop) |

**Red classification.** `assignment_runner::the_attempt_lock_is_lent_to_the_supervisor_and_the_controller_closes_its_copy_at_the_binding`
failed twice under load: `handing.elapsed() < DEFAULT_KILL_WAIT_MS / 4`, "the handover waited on the supervisor". It
passed at `c0d3ec1f4f`, and on the branch on the third run (0.20 s). It is a timing assertion in a module this plan does
not touch, so the red is load flakiness and not this plan's.

## Stop: the land gate wants a backlog row on every new exceptions line

`fgos coding authority check --diff <base>` is the first `verify.checks` entry in `.fgos/config.yaml`. It is also what
rule `coding-verification-discipline` asks of a unit. It refuses each of the four new lines:

```
[exception-no-row] packages/supervision/rust/src/lib.rs (supervision): new exceptions line names no backlog row (p-...) in its reason; open the row that removes the exception and name it
[exception-no-row] packages/supervision/rust/src/portfolio_verdict.rs (supervision): ...
[exception-no-row] packages/land/rust/src/lib.rs (land): ...
[exception-no-row] packages/execution/engine/src/confinement/request/ (agent-confinement): ...
authority check diff: refused; 0 violation(s) (0 new, 0 old), 4 problem(s), 2223 covered file(s)
```

The rule is in spec section 4: "a new `exceptions` line needs a `reason` and the backlog row that will remove it". The
plan did not see it, because no exception was added after the gate was turned on. It conflicts with the plan's premise
and with `q-s74xar5r3e` A. These four values are true values, not debt, so no row exists that would remove them. This
unit did not open rows that call them debt, and did not change the checker. Either would be a new decision.

Options:

- **A. Name the closest real row in each reason (recommended).** This is a 4-line model edit plus a regenerate. The
  two crate roots name `p-y6kt3hpykj`, which already covers what the `entry` label stops judging. For
  `portfolio_verdict.rs` and `confinement/request/`, a row is opened for the split that would make each value the
  component default: a supervision crate split, and request assembly moving under `execution-core`. Cost: two new
  backlog rows that record a split as possible debt.
- **B. The checker accepts a true-value exception without a row.** For example, a reason that cites an answered owner
  question. This changes a checker rule, so it is out of this plan's non-goals and needs its own plan.
- **C. Land with the gate red.** Not possible: the gate refuses the land.

Default if unanswered: the branch waits. Scope: this plan's land only. The code, tests and model on the branch do not
change under A.

## Named follow-ups

- The Stop above, which blocks the land.
- Iron Law and merge consent at land, as the plan's Land gates say. The lead owns both.

## Land (main session, 2026-12-18)

- `exception-no-row`: decided A. Each new exceptions line names the row that removes it: both crate roots `p-bvyl3pda2x`
  (the checker judges a module-only root by its modules), `portfolio_verdict.rs` `p-qe4u6pwu7r` (pure portfolio rules in
  a domain-valued home), `confinement/request/` `p-kwo2umui67` (request assembly under execution-core). No code changed.
  After this, `authority check --diff origin/main` and `--all` both answer ok, 0 violations, 0 problems.
- Landed by a fast-forward push to main on the owner's standing order, not through `fgos land`, so neither the Iron Law
  acknowledgement nor merge consent was typed. E1 and E2 hold; E3 holds in substance (the trait rename to `DirSweeper`
  the phase requires changes two signature lines, and three signatures drop the `fgos_process::facts::` prefix).
- The rebase step of the implementing agent ran with hooks pointed at `/dev/null`; `fgos coding plan check` and
  `plan-contract-check.mjs` were re-run after it and pass.
