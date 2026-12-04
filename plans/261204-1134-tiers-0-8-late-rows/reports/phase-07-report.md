# Phase 7 report: tests leave no temp dirs and the suite says so

## What changed

Node (`scripts/run-tests.mjs`, `test/scripts/run-tests.test.mjs`):
- `leftoverTempPrefixes` counts every entry under the run's own fresh temp root (not only `fgos-*`), grouped by name
  prefix with the mkdtemp suffix cut off; only the run's own `.fgos-run-owner.json` marker is excluded. The root is the
  per-run dir, so every entry was created during the run (`srh*`, `hc*`, `rot-*`, `mbx-bind-*`, `fgos-release-*` now count).
- `diffFgosWrites` skips paths under `.fgos/runtime/dev-host` (`isDevHostRunPath`): the dev door creates and prunes
  those directories itself.
- Tests: the leftover test now leaves `rot-*` and `srh*` dirs and expects the run to fail naming them; the prefix test
  covers a non-`fgos-` name and the owner marker; a new test shows a `dev-host/run-*` tree is not a leak while another new
  `.fgos` path is.

Rust (each removes its temp dir on pass and on panic, by a drop guard):
- `event-store/tests/read_head_children.rs`: `logging_git()` returns a holder guard; the last holder removes
  `es-read-head-bin-*` (it used to remove at start only and never at end).
- `run-supervisor/tests/support/herdr.rs`: `FakeHerdr::drop` also removes its `fgos-fh-*` base dir.
- `run-supervisor/tests/release_slot_step.rs`: `Case` drops its `fgos-release-*` dir.
- `run-supervisor/src/head_client.rs`: test servers' `hc-*` dir is removed by the server thread's guard.
- `apps/fgos/src/wiring/mailbox_identity.rs`: `TmpDir` guard for `mbx-ident-*`, `mbx-claim-rot-*`; `mbx-bind-*` removed
  by its server thread.
- `apps/fgos/src/wiring/session_rotation_hook.rs`: `fgos()` returns a `FgosDir` that removes its `srh-*` root.
- `session-host/src/rotation/`: one shared `#[cfg(test)] TestDir` in `mod.rs`, used by `handoff`, `last_message`,
  `measure`, `contributor` (`rot-*`).

## Verification

- `node --test --test-name-pattern="leftoverTempPrefixes|dev door run directory|owns it" test/scripts/run-tests.test.mjs`
  → 3 pass, 0 fail.
- Full `node --test test/scripts/run-tests.test.mjs` in this sandbox: the tests that stage a run
  (`runSelectedTests`, including the rewritten leftover test) fail with `EROFS: mkdtemp '/var/tmp/fgos-test-fixtures-XXXXXX'`
  because `/var/tmp` is read-only here. This is environmental (same failure on the untouched tests); the rewritten
  leftover test could not run to completion here and needs a run on a machine with writable `/var/tmp`.
- `cargo test -p fgos-session-host --lib rotation` → 34 passed.
- `cargo test -p fgos-run-supervisor -p fgos-event-store` → all test results ok, 0 failed.
- `cargo test -p fgos --bin fgos mailbox_identity` → 8 passed.
- `cargo test -p fgos --bin fgos session_rotation_hook` → 15 passed, 1 failed:
  `a_session_opened_by_hand_gets_the_rules_...` panics with `"the project has no name"`; it reads the worktree's real
  `.fgos` config, not a temp dir, and is unrelated to this change (not confirmed against the base commit).
- The brief's `cargo test -p fgos mailbox_identity session_rotation_hook` is not valid cargo syntax (one filter only);
  ran the two filters separately.

## Fix: runner bookkeeping files counted as leftovers

The land gate failed every suite with `test suite left temporary directories behind: file-limits.json*: 1,
file-timeouts.jsonl*: 1, test-file-cpu.jsonl*: 1, write-witness.jsonl*: 1`. Those are files `scripts/run-tests.mjs`
itself writes into the run temp root; `leftoverTempPrefixes` excluded only the owner marker.

- `scripts/run-tests.mjs`: the six file names are constants listed once in `RUNNER_OWN_FILES` (owner marker, watchdog
  limits, watchdog timeouts, git spawn spy, test-file cpu, write witness). The writers use the same constants and
  `leftoverTempPrefixes` skips every name in the list.
- `test/scripts/run-tests.test.mjs`: the `leftoverTempPrefixes` test asserts a root holding only `RUNNER_OWN_FILES`
  counts nothing, and a root with those plus `rot-*` and `srh*` entries still reports `{ 'rot-': 1, srh: 1 }`.
- Ran `node --test --test-name-pattern="leftoverTempPrefixes|owns it" test/scripts/run-tests.test.mjs` → 2 pass, 0 fail.
  `node scripts/run-tests.mjs test/scripts/run-tests.test.mjs` fails here with `EROFS` at `/var/tmp` (read-only
  sandbox) in tests that stage a run; not caused by this change. The full land gate was not re-run.

## Not done

- The "TMPDIR set to an empty directory, empty afterwards" check was not run: this session could not set `TMPDIR` for
  cargo nor list `/tmp`. Run it where that is possible.
