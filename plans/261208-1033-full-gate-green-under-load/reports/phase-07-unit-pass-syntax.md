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
