# Closing report: backlog rows refuse near copies only and name the rows they resemble

**Outcome.** Phase 1 is on main as `abc3676cae`. `fgos backlog add` refuses a new row only at 0.956 or more against an
open row, and otherwise names up to three open rows scoring from 0.91 in `warnings` (`near-row: ...`). Plain `fgos`
behaves this way only after a release that contains this commit is activated; `v0.2.0-rc.34` was prepared just before it.

## Acceptance criteria

| # | Result | Evidence |
|---|---|---|
| 1 | met | `spaces.v1.json` declares 0.956 with the measure report as source; `declarations.rs` asserts it |
| 2 | met | `reports/measure-advice-floor.md` |
| 3 | met | `RowMatches::advice` and its band test in `packages/agent-context-engine/rust/tests/store.rs` |
| 4 | met | `apps/fgos/tests/backlog_add.rs`, including one test through the real search with the fake embedder |
| 5 | met | `backlog-door.v1.json` and the three specs; an independent review checked every claim against the source |

The closing gate was green on all four checks at `8ddb8d14f4` (release check `c-27993-1797419150434`, 60 minutes). The
landed tree differs from that tip only by the changelog roll-up of `v0.2.0-rc.34` (`a5d675a8b8`). No live test with the
real embedding model was run after the change; the thresholds come from the measure, which used the real model.

## What differed from the plan

- **The land rule changed during the plan.** `fgos land` became a trunk transaction: no format, regenerate, gate or
  `--test`. The branch was verified by "Pre-land verification" in `domains/coding/AGENTS.md` and landed without the
  `--test` argument the plan's host step names.
- **Footprint widened** by `packages/git/contracts/mutation-census.v1.json` (criterion 4): land no longer regenerates it.
- **Spec text corrected.** The branch first said a portfolio land renders a new row; `fgos backlog checkpoint` does.
- One test keeps the rules floor `ADVISORY_MIN` for a row score: its fixture scores 0.906 and it does not test the band.

## Earlier gate runs, and why none was this plan's red

| Run | Red | Cause |
|---|---|---|
| `c-11399-1797411271741` | naming; `a_batch_throws_the_failure_...` | misnamed report in the branch point; a timing test that passed in the later full runs |
| `c-3713-1797414635399` | doc-health, format; mailbox body test | identical on main; known random failure `p-gh6ihriifc` |
| `c-23081-1797415740971` | Rust did not build; claim lock window; doc-health, format | disk full, so not a result; the lock test has an 800 ms limit and passed in the later runs |
| `c-24658-1797416793845` | naming, format | reports and files on main, since fixed there |

## Left over

- Rows opened: `p-v5kfqaiq43` (three shipped texts still say a land carries pending rows) and `p-mvzxcjqlj2` (the census
  makes every two Rust branches conflict and repeats the full gate).
- Worktrees for the supervisor, all three tips contained in main:
  - `261216-1503-rows-duplicate-threshold-measured-with-advice-plan`: kept by the land, `worktree-worker-state-preserved`.
  - `261216-1503-rows-duplicate-threshold-measured-with-advice-p01`: open merge, pending Sync
    `6cf44f3b-2a65-4877-a8bb-6ac4dafb2335` (`p-ipwtb5tbz7`).
  - `261216-1503-rows-duplicate-threshold-measured-with-advice-p01-close`: open merge of main; its commit was refused
    because the hook finds no host in a linked worktree (`p-guggj5ur4z`).
- The plan's `done` reaches `plan.md` and closes `p-ruv3qjcgpj` at the supervisor's next `fgos backlog checkpoint`.
