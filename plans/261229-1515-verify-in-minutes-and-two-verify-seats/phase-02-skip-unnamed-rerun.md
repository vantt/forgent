# Phase 2: Skip the rerun that cannot change the verdict

Capability: `code:implement`. Criteria 1 and 2.

## Inputs

`mark_origins` (`packages/session-host/rust/src/release.rs`, from line 1316) and `domains/coding/rust/src/verify.rs`.
Plans 261229-1325 and 261229-1405 change `failing_tests` in the same file: keep this change inside `mark_origins`.

## Steps

1. `mark_origins`: a red check with an empty `failing` list is `incomplete` without a run at the branch point, note
   "names no failing test, not compared". No checkout when no red check is left to compare. A tip that is its own branch
   point, and a recorded green of the base, keep today's answers. `RunOptions` gets `rerun_unnamed`; `release check`
   passes false.
2. `verify.branchPoint.rerunUnnamed` (standard `false`, schema), read from the trusted main checkout.
3. Evidence gets `branchPoint: {seconds, skipped: [check names]}`; `render_text` prints one line.

## Tests

Extend the owning proof `a_red_check_fails_the_branch_only_when_the_branch_point_does_not_have_it_too`
(`domains/coding/rust/tests/verify.rs`) with shell checks: an unnamed red makes no checkout; a named red still compares;
key `true` restores the run. Update the `release.rs` test that expects `introduced` for an unnamed red, and say in the
commit that the label changed and the verdict did not.

## Verify

`cargo test -p fgos-session-host && cargo test -p fgos-coding`

## Corrections from the reality check (binding, override the steps above)

- [core] A check with any failing part that names no test (a compile error or a crashed test binary after another runner named failures) is `incomplete`, never `inherited`. Today `mark_origins` answers `inherited` when node fails like trunk and cargo then fails to compile: a false green. Prove it with a two-runner fixture.
- Do not add `rerunUnnamed` or `verify.branchPoint.rerunUnnamed`: an unnamed red fails either way.
