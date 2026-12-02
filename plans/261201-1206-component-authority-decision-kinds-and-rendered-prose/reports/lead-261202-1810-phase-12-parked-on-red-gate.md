# Phase 12 parked: the full gate is red on main and keeps no log

## Status

Phases 10 and 8 are on main. Phase 8 landed as `b049745eb0`, and the commit marking it done landed after it.
Phase 12 (integrate) is parked: `fgos release check` on the integrated tree is red, and the ticket does not say
which tests failed.

## What ran

1. Phase 8 unit `c-37122-1796193104665` (run before this session) committed `641ad07fe3`.
2. A review subagent found one blocking issue: the `isolation` rule sentence said something other than what
   `isolation()` in `test/architecture.test.mjs` enforces. The other findings and their dispositions:
   - N1 (accepted): the `order-downward` sentence gets a qualifier.
   - N5 (accepted): new test assertions for the `isolation` and `port-wiring` sentences.
   - N6 (accepted): the hand-written §3 head is corrected.
   - N2 and N3 (deferred): escaping in `cell()`, which other views share.
   - N4 (rejected): `model.rs` already rejects unknown rule kinds.
   - N7 (deferred): the model text in `layers.yaml` is outside this phase's scope.
3. Fix unit `c-17570-1796206480887` (gemini, chosen by decide) committed `b1d33616f7`. I re-checked it myself:
   - `cargo fmt --all --check` is clean.
   - `cargo test -p fgos-component-authority` passes 57 + 28.
   - `authority render --check` reports `drift: []`.
4. Phase 8 land:
   - First try, `c-19861-1796206819284`, failed in prepare with `git-spawn-failed: namespace-unavailable` (bwrap).
   - Retry, `c-20607-1796206987217`, landed. The worktree was removed.
5. Phase 12: created worktree `.../261201-1206-...-p12` at `b049745eb0` (both phases are on main, so main is the
   integrated tree). Ran `fgos release check --worktree <p12>`, ticket `c-21534-1796207689713`:
   - `green: false`.
   - `npm test` exit 1.
   - `cargo test --workspace` exit 101.
   - The result has no log or failing test names.

## Why I cannot narrow it

My shell is confined, so reproducing the gate here gives different failures:
- **Tests touching this plan pass:** `cargo test -p fgos-component-authority` and `-p fgos --test authority` (7 tests).
- **22 `fgos` tests fail, all from the sandbox:**
  - read-only filesystem;
  - the head request socket leaking into child `fgos` calls (`flag-not-forwarded:--dir`);
  - the PID namespace (`quiesce_scan` counts);
  - "the project has no name".
- **`npm test`:** needs `FGOS_HOST_BIN`, which my shell does not have.

So whether the unconfined red comes from this plan or is already red on main from other lands is not known.

## What would lift it

Someone with host access gets the failing test names of the gate at `b049745eb0`, either by running
`npm test` and `cargo test --workspace` there, or by making `release check` keep the failing tests' output. If a
failure is in this plan's footprint, the lead runs a fix unit. If main is red from elsewhere, the owning plan fixes
it and the lead reruns the gate.

## Backlog candidate

`fgos release check` returns only exit codes. A lead cannot tell which tests are red, and a confined lead cannot
reproduce the gate. The result should carry the failing test names or a log path.

## Open questions

None for the owner.
