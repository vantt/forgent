# Phase 11 — fgOS project switch and deletions (step B)

> Re-plan 261217 (step B, branch plan/coding-pack-verify-b from b280e374e1): done in e6bd6be676. The heavy-run Node proof is retired into the Rust heavy-run test rather than moved; the recorder proof asserts raw records.

Prepared in wave 1 on its own branch (text only) as **two commits**: commit 1 = the `verify.tests` / `verify.checks`
values (requirement 1, first two bullets), landed by phase 10 step 9 ("A2"); commit 2 = everything else, landed in
step B (phase 13). One implementer. <!-- Updated: Red Team 2026-12-15 -->

## Context links
<!-- Updated: Rebase on harden-next-round 2026-12-15 --> Lines are the harden end state; re-check on main at start.
- `.fgos/config.yaml` `release.checks` (`:443-459` on harden: two `node scripts/test-affected.mjs run --only node|rust`
  entries + their `@fgos:why`), Plan 1's `verify:` section. Harden `2a167d7ad7` already removed
  `export-command-selectors.mjs` from the land gate and the regenerate command and deleted the script.
- `scripts/run-tests.mjs:120-127` (comments naming test-affected/test-deps), `test/node-files-baseline.txt:53,75`,
  `scripts/lib/test-dep-recorder.mjs:5` (header comment names `scripts/lib/test-deps.mjs`)
- `test/scripts/test-deps.test.mjs` (23 tests: 20 → Rust owners per phase 1; B20, B21, B24 move), 
  `test/scripts/run-tests.test.mjs:15,375-418,1696-1703`
- `packages/session-host/rust/src/release.rs:428-431` (doc comment of `RELEASE_BASE_ENV` names the script)

## Requirements
1. `.fgos/config.yaml` (each new key with `@fgos:why` naming this plan and the owner decision of 2026-12-15):
   - `verify.tests`: `node.run: [node, scripts/run-tests.mjs]`, `node.weights: test/suite-baseline.json`,
     `rust.artifacts: {fgos: fgos, fgctl: fgctl, fgos.node: fgos-node-addon, libfgos_node_addon.so: fgos-node-addon, fgos-coding: fgos-coding}`
     (copy the exact table from `scripts/lib/test-deps.mjs` at the branch point; Plan 2 phase 4 added one). `node.files`
     is not written: it equals the default (red team R15).
   - `verify.checks` (order: cheap first; every check always runs, no `when`):
     `authority: [fgos, coding, authority, check, --diff, "{base}"]`; `fmt: [cargo, fmt, --all, --check]`;
     `citations: [node, scripts/check-decision-citation-drift.mjs]`; `tests: [fgos, coding, test, run, --base, "{base}"]`.
     Four checks. No `selectors` check: harden `2a167d7ad7` deleted `scripts/export-command-selectors.mjs`; the route
     table and manifest are hand-edited data whose invariants are cargo tests beside `routing.rs` and `help.rs`, which
     the `tests` check reaches through the cargo adapter when those files change.
     One line in its `@fgos:why`: `release.checks` certifies the trunk tip before a release, `verify.checks` certifies a
     branch tree before land; the two lists overlap by design (red team R19).
   - `release.checks`: the two entries become `[env, -u, FGOS_STATE_ROOT, TMPDIR=/var/tmp/r, fgos, coding, test, run, --only, node]`
     and `… --only, rust]`; the `@fgos:why` sentence names `fgos coding test` instead of the script.
2. Delete `scripts/test-affected.mjs`, `scripts/lib/test-deps.mjs`, `test/scripts/test-deps.test.mjs`.
3. Move the three runner proofs (no weakening, same assertions):
   - B20 recorder test → new `test/scripts/test-dep-recorder.test.mjs`; it reads the JSONL records directly
     (owner → paths) instead of `buildDepMap`.
   - B21 `reuseGitAddon` test → `test/distribution/native-addon.test.mjs` (the file that already tests
     `scripts/lib/git-addon-stage.mjs`).
   - B24 reporter test → `test/scripts/run-tests.test.mjs`.
4. `test/scripts/run-tests.test.mjs`: retire `a test-affected heavy run stages the lock driver…` (owner now
   `test_run.rs a_heavy_run_holds_the_full_suite_lock_across_node_and_cargo_and_marks_the_node_child`; the staging
   step is a removed behaviour); drop the `runAffected` import; the closure check at `:1701-1702` asserts the cycle
   detector on `scripts/merge-test-shards.mjs` (imports `run-tests.mjs` directly) instead.
5. `scripts/run-tests.mjs`: comments at `:121-126` name `fgos coding test` (the pack) as the reader of the record and
   failed-files files. `scripts/lib/test-dep-recorder.mjs:5`: the header names `fgos coding test` (the pack's dep map)
   instead of `scripts/lib/test-deps.mjs` (otherwise the AC5 sweep hits it). No code change in either.
6. `test/node-files-baseline.txt`: remove the lines for `scripts/test-affected.mjs` (:75) and `scripts/lib/test-deps.mjs` (:53)
   (harden end-state line numbers; find them by path, not number).
7. `release.rs:428-430` doc comment: "a check that selects by change (`fgos coding test run`)".

## Owned files
- Modify: `.fgos/config.yaml`, `scripts/run-tests.mjs`, `scripts/lib/test-dep-recorder.mjs` (comment), `test/scripts/run-tests.test.mjs`, `test/node-files-baseline.txt`,
  `packages/session-host/rust/src/release.rs`, `test/distribution/native-addon.test.mjs`
- Create: `test/scripts/test-dep-recorder.test.mjs`
- Delete: `scripts/test-affected.mjs`, `scripts/lib/test-deps.mjs`, `test/scripts/test-deps.test.mjs`

## Verify (in phase 13, on the activated A release)
```bash
node scripts/run-tests.mjs test/scripts/test-dep-recorder.test.mjs test/scripts/run-tests.test.mjs test/distribution/native-addon.test.mjs
fgos config doctor            # no unknown key, no missing @fgos:why
cargo test -p fgos-session-host --lib   # comment only; compiles
```

## Done when
- The three files are gone; every moved proof is green in its new file; config carries the declared values.
