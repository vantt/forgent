# Phase 2: Read the macOS run, settle what is left, close

Parked: the branch must be refreshed onto main again (land refused land-conflict-aborted on docs/platform/git/spec.md and the census), and the lead's case door answers `fgos workflow propose` cut off before its refusal; lifts: supervisor

Capability: `code:debug`. Wave 2, after phase 1, in the same plan-branch worktree.

## Inputs

- The plan branch with phase 1 committed and pushed. The push starts `git-wal-macos.yml`.
- `plan.md` criteria 1 to 6.
- `plans/reports/agent-261216-1628-macos-ci-leg.md`: the macOS failures known before this plan, by cause.
- Rows that own other macOS causes: p-ciwn2xwl4i, p-jjusaqtge3, p-6vo5qjaaks.

## Files it may write

`packages/git/rust/src/wal.rs`, `.github/workflows/git-wal-macos.yml`, `.github/workflows/ci.yml`,
`docs/platform/git/spec.md`, `docs/platform/packaging-distribution/spec.md`,
`packages/git/contracts/mutation-census.v1.json` (regenerated), and this plan's `reports/`.

## Steps

1. Read the run of the pushed branch: `gh run list --workflow git-wal-macos.yml --branch macos-git-wal-port/plan`, then
   `gh run view <id> --log`. Read the steps, not the overall colour: the job may fail without failing the run.
2. For each failing journal test, find the cause from the log before changing anything. Fix it in `wal.rs`, push and
   read again. Never ignore a journal test on macOS, and never relax a sync or a check to make one pass.
3. If a journal test fails only because of something another row owns, such as listing lock holders, criterion 1 is not
   met. Raise it with `fgos supervisor raise --kind coordination-help --ref plan:261217-2007-macos-git-wal-port
   --reason "<test>: <cause>"`.
4. Sort the other `fgos-git` failures of the second step by cause. Match each to an existing row, or open one with
   `fgos backlog add --input -`.
5. In `ci.yml`, job `cross-os-macos`: if every `fgos-git` test passed, delete `fgos-git` from the crate list. If not,
   keep it. Either way, correct the comment, which still says the journal is Linux-only, and name the remaining causes
   and rows.
6. Make the macOS crate list in `docs/platform/packaging-distribution/spec.md` (bullet **CI legs are advisory**) say
   the same.
7. Run the pre-land steps of `domains/coding/AGENTS.md` on the plan branch, then the closing gate and the land. A rebase
   that changes `wal.rs` needs a new macOS run.
8. Write the closing report in `reports/`: the run id and commit for criteria 1 to 4, the failures by cause and row, and
   whether criterion 6 was met or is debt.

## Verify

```bash
gh run view <id> --json headSha,jobs
node --test test/repo/ci-workflow-advisory-legs.test.mjs
fgos coding test run --base <branch point>
fgos release check --worktree <path>
```

Pass condition: in a run whose commit holds the landed `wal.rs`, both steps `WAL unit tests` and
`No Git door refuses the WAL` succeeded; the other three commands show no new red.

## Rollback

Before the land, revert the phase's commits on the plan branch. After it, revert the land commit.
