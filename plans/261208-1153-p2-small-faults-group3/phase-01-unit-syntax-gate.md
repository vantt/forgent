# Phase 1: A unit that commits unparsable source settles execution-failure

Row: p-ancvomg2vt. Capability: `code:implement`. Criterion 1 (core). Owning proof: one test in
`packages/execution/engine/tests/unit_run.rs`.

## Inputs
- `packages/execution/engine/src/unit_run/git_port.rs`: `commit_inner` (the `in_scope` list is computed after the
  merge-in-progress and foreign-staged-index refusals; `Self::failed(base, reason, error)` is the refusal shape).
- `packages/execution/engine/src/unit_run/run.rs`: `commit_round` and `finish_pending_commit` (a commit with
  `status: failed` becomes `execution-failure`; `work-missing` is the model).
- `packages/execution/engine/src/unit_run/verify.rs` and `fgos_process::spawn::run_bounded` (the existing bounded
  process run; reuse it, start no process another way).
- `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md` (where commit refusal reasons are listed).
- Existing tests in `packages/execution/engine/tests/unit_run.rs` that drive a commit with a fake worktree.

## Footprint
`packages/execution/engine/src/unit_run/git_port.rs`, `packages/execution/engine/src/unit_run/run.rs`,
`packages/execution/engine/tests/unit_run.rs`, `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md`,
`changelog.d/261208-1153-p2-small-faults-unit-syntax-gate.md`.

## Steps
1. Read the prior art: `git log -S'syntax-invalid'` and `-S'node --check'` over `packages/execution` (empty at
   planning time); read how `work-missing` reaches the unit summary so the new reason travels the same way.
2. In `commit_inner`, after `in_scope` is known and before the commit request is built, run `node --check <file>` for
   each in-scope path ending `.mjs`, `.cjs` or `.js`, in the worktree, through `run_bounded` with a short timeout.
   One small function next to `partition_paths`; no new module, no language table beyond those three extensions.
3. A file that fails the check yields `Self::failed(base, "syntax-invalid", ...)` naming each failing path and the
   first line of the parser error; nothing is committed. A `node` that cannot start or times out is not a verdict on
   the work: the unit settles as an infrastructure `execution-failure` (commit `failed`, reason `writes-unchecked`),
   nothing is committed and a resume retries the commit.
4. Make sure the reason reaches the unit summary and the attempt outcome `execution-failure` without a new outcome
   (extend the one place `work-missing` is mapped, if a map exists). List the reason in the runner subcomponent spec.
5. Test (one behaviour, one proof): a round that changed a `.mjs` file with an unterminated string is refused with
   `syntax-invalid`, the named file, and no commit; the same round with a parsing file commits. Say in the test title
   why no existing test proves it (no commit-time content check existed).
6. Changelog fragment (`- Fixed:`).

## Verify
`cargo test -p fgos-execution-engine --test unit_run syntax` then `cargo test -p fgos-execution-engine`. Pass: the
new test and every existing `unit_run` test pass. Run with a fresh `CARGO_TARGET_DIR` (the shared one has linked
old code before).

## Rollback
`git revert` the phase commit.
