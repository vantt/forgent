# Phase 7 report: a writer unit cannot pass with unparsable source

## Cause

After a round settled `pass`, `commit_round` (`packages/execution/engine/src/unit_run/run.rs`) committed the in-scope
changed files with no parse check. A `.mjs` with a `SyntaxError` was therefore committed under a `pass` settle.

## Change

- New `src/unit_run/syntax_check.rs`: `unparsable_write(worktree, paths)` runs `node --check` on each existing
  `.mjs`/`.js`/`.cjs` among the in-scope changed files, through `fgos_process::spawn::run_bounded` (the door the verify
  command already uses; 30 s bound per file).
- `run.rs`: after the admission recheck and before `commit_round`, the in-scope changed files are checked. A failure
  settles the round `policy-refusal` (an existing outcome, so no cross-crate registry change) with
  `refused: {reason: "writes-unparsable", detail: "<file>: <first error line>"}`; nothing is committed.
- If `node` cannot run (not on PATH, or times out) the refusal reason is `writes-unchecked` and the detail says so; it
  never settles pass silently.

## Proof

Test `a_writer_round_with_an_unparsable_script_settles_a_named_refusal_and_commits_nothing` in
`packages/execution/engine/tests/unit_run.rs` (no existing test covers parse checks of written scripts).

`cargo test -p fgos-execution-engine --test unit_run`: 71 passed, 0 failed. Clippy on the crate printed no warning for
the touched files.

## Notes

Outcome is `policy-refusal` rather than a new `writes-unparsable` outcome because outcomes are a closed set owned by
`packages/execution/rust/src/outcome/mod.rs`, outside this phase's write scope; the named reason lives in `refused`.

## Review Fixes

- `src/unit_run/syntax_check.rs`: pass `["--check", "--", path]` so `--`-prefixed filenames cannot be parsed as Node
  CLI flags; skip symlinks via `std::fs::symlink_metadata` (`file_type().is_file()`); fix error message wording from
  "the worker's PATH" to "the runner's PATH".
- `src/unit_run/git_port.rs` and `src/unit_run/run.rs`: extracted `scoped_changed_paths` (shared with `commit_inner`)
  and `UnitGit::writes_to_commit`, and moved `unparsable_write` into `commit_round` (returning `CommitRound::Refused`
  before `finish_sync_merge` and `commit_unit_work_pinned`). Both `attempt_after` and `finish_pending_commit` now check
  the exact live set `commit_round` will commit — including pinned pre-existing dirt (`without_pinned`) and
  worker-resolved sync-conflict files (`sync.conflicts`).
- `tests/unit_run.rs`: extended `a_writer_round_with_an_unparsable_script_settles_a_named_refusal_and_commits_nothing`
  to cover `--`-prefixed filenames (`--require=evil.cjs`), pinned pre-existing dirt, conflicted sync merges,
  `finish_pending_commit` resume, symlink skipping, and out-of-scope / unpinned dirt exclusion.
- `cargo fmt --all` applied; `cargo test -p fgos-execution-engine --test unit_run` passed (71 passed, 0 failed);
  `cargo clippy -p fgos-execution-engine --tests` printed no warnings on touched files.
