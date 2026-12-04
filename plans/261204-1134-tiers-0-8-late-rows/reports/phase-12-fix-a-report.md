# Phase 12 fix A: temp leftovers of three test files

Cause: `codex-auth-guard.test.mjs`, `ort-static.test.mjs` and `handoff-store.test.mjs` made directories with
`os.tmpdir()` (prefixes `codex-auth-guard-`, `ort-static-`, `rot-store-`) and never removed them, and did not import
the house helper `test/helpers/process-tmp-root.mjs`. The makers are the tests themselves; `scripts/lib/codex-auth-guard.mjs`
and `scripts/ort-static.mjs` create no temp dirs. `mailbox-live-confined.test.mjs` already imports the helper.

Fix: each of the three tests imports `../helpers/process-tmp-root.mjs` first, so `os.tmpdir()` is a per-process root
removed on exit (success, failure, signal). No assertion changed.

Proof: `node scripts/run-tests.mjs test/scripts/codex-auth-guard.test.mjs test/scripts/mailbox-live-confined.test.mjs
test/scripts/ort-static.test.mjs test/session-rotation/handoff-store.test.mjs` -> 41 tests, 28 pass, 0 fail, 13 skipped
(bwrap capability cases). The run printed no leftover-prefix report; the runner fails and names prefixes when any remain.
I did not capture the runner's exit code (the pipe hid it), so "no leftover" rests on the absence of that report.
