# Closing evidence: the keeper holds driven and failed cases

State on 2026-12-22 15:10 (+07): built, reviewed and gated on branch `keeper-holds-driven-and-failed-cases/plan`, commit
`3747a02b3f`, base `457d6eb251`. **Not landed**: the land waits until 2026-12-23T03:25Z.

## Criteria

| # | Evidence | State |
|---|---|---|
| 1 to 4 | five new tests in `packages/workflow/rust/tests/projection.rs`; the 18 projection tests pass, `fold.v1.json` unedited | met |
| 5 | fg-server2 only, see below | open: needs fg-server |
| 6 | RUL-WF-42, both decision histories and the changelog fragment | met |
| 7 (live proof, supervisor) | follow-up row to open at close; due 24 hours after the release that carries the plan is activated | later |

## Criterion 5

The branch's own binary read the main checkout's ledgers on fg-server2 (`workflow records --json --dir <main>`). The
`npm run fgos:dev` wrapper could not: the lead's sandbox refuses `.fgos/runtime/dev-host`.

| `wf-run-*` records | Installed release | Branch |
|---|---|---|
| none of `needs`, `hold`, `waitingOn`, `outcome` | 34 | 0 |
| `hold: case-driver:conductor` | 0 | 40 |
| `outcome` | 10 | 12 |

The totals differ (44 and 52) because this plan's own case opened in between. No record here has `needs`, so the
Playbook and failed-run half is proven by tests only until the same command runs on fg-server's ledgers.

## Review and gate

- Implementation unit `unit-run-1797924879176-097a189b`: reviewer and red-team seats passed it, no findings on the code.
- It still settled `execution-failure`: the runner's `cargo test --workspace` runs in the sandbox, where
  `cargo test -p fgos --bin fgos` has 13 red tests. Eight are the ones of row p-o6jwhzcwkp; the other five are one in
  `execution_routes` (confinement), three in `mailbox_identity` and one in `session_rotation_hook`. The whole Rust
  suite passes outside the sandbox, so the case's `child-verified` receipt is unreached for an environment reason.
- `fgos release check --worktree` (ticket c-29267-1797925645789): `noNewRed: true`. Rust tests, authority and format pass;
  the Node check is red with origin `inherited`: the mutation census test, "a supervisor killed midway" and "a pane
  that sits idle after omp gave up on a provider wait".
- Plan contract, authority diff and citation drift pass. `fgos coding verify` itself cannot run in the lead's sandbox
  (`verify-evidence-unwritable`), so these were run one by one.

## Deviation to know

Criterion 4 is read more narrowly than its words: a prose-only gate of a case that has **failed** keeps
`case-failed:<outcome>`. Reason in `dispositions.md`.

## Left, in order

1. After 2026-12-23T03:25Z (check `date -u`): refresh the branch on origin/main and regenerate, as a unit in case
   `wf-run-1797924328244-ca9091d5` (9 dispatches left, 3 writing).
2. Repeat the release check on the new tip, then `fgos land keeper-holds-driven-and-failed-cases/plan`.
3. Criterion 5 on fg-server; the follow-up row of criterion 7; then the plan is `done`.
