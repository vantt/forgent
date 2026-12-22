# Phase 1: stage stub bytes in both test files

Parked: waits for the owner's approval of the run frame (7 dispatches, 2 writing; `slices-phase-01.json`). Lifts: q-ldv7r454ff.

## Inputs

- `plan.md` in this directory: the table "Which bytes must be real" and the acceptance criteria.
- `scripts/lib/git-addon-stage.mjs` (`publishGitAddon`, `intactGitAddon`, `reuseGitAddon`, `ensureHostBin`) and
  `scripts/run-rust-dev-host.mjs` (`main`, `releaseRunDir`): read only.

## Files

- `test/distribution/native-addon.test.mjs`
- `test/rust-host/dev-host.test.mjs`

## Steps

1. In the native addon file, make one small stub addon and one small stub host (mode 755) in a temporary directory at
   the top of the file. Keep `built = ensureGitAddon()` for the descriptor test and for the cases in step 3.
2. Use the stub host everywhere `built.hostBin` is used. Use the stub addon in the cargo environment test, the
   unpublished-host component test, `stubCheckout` by default, and the "unified-features" bytes of the launcher part of
   the immutability test.
3. Keep the real addon for the three places that load it: the script-reuse test, the "prints one build line" test
   (give `stubCheckout` an `addonFile` option), and the concurrent pair at the end of the immutability test
   (`ADDON_TEST_BYTES: built.addon` in the pair's environment only).
4. In `copyingCargo` and in the dev host file's stub cargo, replace each copy with a symlink to the source file: remove
   the output if it exists, then `symlinkSync`. Drop the `chmod` of the output, because it would follow the link to the
   source. Rename `copyingCargo` to match. The stage door and the launcher read through the link and write real files.
5. In the dev host file, write a stub host `sh` script in the fixture and pass it as `DEV_TEST_NATIVE_BINARY`:
   `hook legacy-probe` prints `Unknown hook kind "legacy-probe"` to stderr and exits 1; `hook dispatch-decide` reads
   stdin to its end and exits 0; any other call prints its physical working directory as JSON. Compare that with
   `fs.realpathSync(f.subdir)`, compare digests with the stub, and remove what is then unused (`nativeBinary`,
   `cargoOutput`, `releaseBinary`, the seal value and the project config or store set-up that only the real host read).
   Correct the comment that says every command runs the real host.
6. In the four Cargo output layouts, keep the `INIT_CWD` call and the clean-up check in each. Run the two calls that do
   not depend on the layout (no `INIT_CWD`, and the host's refusal) only in `default`.
7. Compare the test titles with those at the plan's `base`. Change no time limit.

## Verify

Run the two files at the same time, three times, in the phase worktree:

```bash
node scripts/run-tests.mjs test/distribution/native-addon.test.mjs
node scripts/run-tests.mjs test/rust-host/dev-host.test.mjs
```

Then run the files that own the real-host proofs, and the affected tests:

```bash
node scripts/run-tests.mjs test/rust-host/help-routes.test.mjs test/architecture.test.mjs
fgos coding test run --base <branch point>
```

Pass condition: all green, no limit raised, and the bytes written are under the bounds of acceptance criterion 4.
Record the wall time, the bytes written and `/proc/pressure/io` of each run in the closing report.

## Rollback

Revert the phase commit. Nothing outside the two test files changes.
