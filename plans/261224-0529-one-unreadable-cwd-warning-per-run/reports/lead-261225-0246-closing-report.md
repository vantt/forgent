# Closing report: one unreadable-cwd warning per run

The change is on main: `8f381a0498`, landed 2026-12-25 02:45 (Asia/Saigon). One fgos process now prints at most one
`warning: worktree-cwd-unreadable` line, naming the pid and command of every unreadable process that check found. What is
refused did not change. A user sees it once a release carrying this commit is activated.

## Acceptance criteria

Evidence is the closing gate, ticket `c-30980-1798138630716`, run on `df495c7ba6` (the landed branch tip).

| criterion | evidence |
|---|---|
| 1. at most one line | `one process prints one unreadable-cwd warning naming every non-dumpable process across relocate and remove` passed |
| 2. names every process | the same test finds both protected pids and their command name in the line |
| 3. refusals unchanged | `Worktree remove preserves a live cwd` and `unreadable_foreign_cwd_is_outside_scope_but_unknown_and_own_are_not` passed, neither edited |
| 4. `cargo test -p fgos-git` | the workspace Rust check of the gate exited 0 with no failed test |

## Closing gate

`noNewRed: true`, `green: false`. Rust, authority and format checks passed. Two Node tests are red and labelled inherited:

- `E3 census creates its own repositories and ignores caller repository paths` (its child timed out at 45 s).
- `CLI run against the real repo root, with the checked-in baseline, exits 0`: 8 citation findings, all in backlog rows.
  The script gives the same 8 on main without this change.

`concurrent dev consumers with distinct Cargo targets keep independent verified artifacts` failed once and is not in the
gate's final list of failing tests.

`fgos coding verify` was not run: the permission table does not grant it to a lead. The gate covers its authority, format
and test checks, the citation check was compared by hand, and the branch changed no plan file.

## Not explained

The workspace test run inside `unit-run-1798129232576-770225b8` failed one test of `-p fgos --test all` whose name was not
kept. The gate ran the same workspace tests with no failure, so it did not come back, but its cause is unknown.

## Runs

The approval `q-uz7hwkdt4o` allowed 10 runs, 5 of them writing. Used: 3, 2 of them writing.

## Left over

- Worktree and branch `261224-0529-one-unreadable-cwd-warning-per-run/plan` (`bb0d20f111`): holds an open, uncommitted merge
  of an older route. Its content is superseded by the land; it needs a person's word before removal.
- Worktree and branch `261224-0529-one-unreadable-cwd-warning-per-run/land` (`61be5071b4`): empty, no commit of its own.
- The land kept one candidate checkout: `land-4091904-1798141506145104991-2`, `land-cleanup-deferred: operation-id-conflict`.
- The plan names `packages/git/contracts/mutation-census.v1.json`; main deleted that file on purpose, so it was not changed.
- Backlog row p-u6zqkzhrtu (a sync run cannot commit the deletion of a conflicted file) still needs the link
  `--discovered-from p-3cemp2khsz`; the store answers `unknown-item` for the row.
- Source row p-3cemp2khsz is still open: `fgos backlog checkpoint` closes it from this plan's `done` status, and only the
  supervisor or the secretary may run that.
