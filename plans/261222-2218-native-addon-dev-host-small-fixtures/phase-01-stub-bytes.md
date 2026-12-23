# Phase 1: stage stub bytes in both test files

Run frame approved by the owner in q-ldv7r454ff (7 dispatches, 2 writing; `slices-phase-01.json`), and the owner recorded the
`validateApprove` grant on 2026-12-23 (q-rnlstlkbs6). Case `wf-run-1797954795772-0f2cb31e` spent both writes on steps 1 to 7
and their proof. Step 8 runs in a second case of the same size, approved in q-cp2srjipdm (`slices-phase-01-step-8.json`).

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
2. Use the stub host everywhere `built.hostBin` is used, the comparison with `result.hostBin` included. Use the stub addon in the cargo environment test, the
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
   Correct the comment that says every command runs the real host, and the `settledEntries` comment about a detached
   `events sync` child, which the stub never starts.
6. In the four Cargo output layouts, keep the `INIT_CWD` call and the clean-up check in each. Run the call
   without `INIT_CWD` in `default` and `relative` only: `relative` is the one case where a relative `CARGO_TARGET_DIR`
   meets a working directory other than the checkout. Run the host's refusal only in `default`. A title claims only what its case
   asserts: only the `default` title keeps "hands back its exit and stderr"; the other three name the working directory
   and the clean-up. State in the result summary that the `default` case owns the exit code and stderr behaviour.
7. Compare the test titles with those at the plan's `base`. Change no time limit.
8. Added after the code review (`reports/dispositions.md`, M1 to M3; owner answer q-cp2srjipdm). In the stub host's
   `hook dispatch-decide` branch, change to the script's own directory before reading stdin
   (`cd "${0%/*}" && cat >/dev/null`; written `\${0%/*}` inside the JavaScript template literal), and say why in a short comment: the launcher sees a run directory as in use by a
   process's executable, working directory or `FGOS_HOST_BIN`, and macOS may hide the environment of a system binary such
   as `sh`. Correct the `settledEntries` comment: the launcher removes its own run directory, and the loop prunes one
   that was left. The commit message names the `default` layout case as the owner of the exit code and stderr behaviour.

## Verify

Run the two files at the same time, three times, in the phase worktree. The checkout must be staged first
(`node scripts/git-addon.mjs`), so that no round measures a build. `%O` counts 512-byte blocks.

```bash
out="$(mktemp -d)"
fail=0
for round in 1 2 3; do
  cat /proc/pressure/io > "$out/io-$round-before"
  /usr/bin/time -o "$out/native-$round.time" -f '%e s %O blocks' \
    node scripts/run-tests.mjs test/distribution/native-addon.test.mjs > "$out/native-$round.log" 2>&1 &
  native=$!
  /usr/bin/time -o "$out/dev-$round.time" -f '%e s %O blocks' \
    node scripts/run-tests.mjs test/rust-host/dev-host.test.mjs > "$out/dev-$round.log" 2>&1 &
  dev=$!
  wait "$native" || fail=1
  wait "$dev" || fail=1
  cat /proc/pressure/io > "$out/io-$round-after"
done
tail -n 3 "$out"/*.time
# Acceptance criterion 4: under 1 GB is 1953125 blocks, under 2 GB is 3906250 blocks.
awk '$3 >= 1953125 { bad = 1 } END { exit bad }' "$out"/native-*.time || fail=1
awk '$3 >= 3906250 { bad = 1 } END { exit bad }' "$out"/dev-*.time || fail=1
echo "fail=$fail logs=$out"
test "$fail" -eq 0
```

Then run the files that own the real-host proofs, and the affected tests:

```bash
node scripts/run-tests.mjs test/rust-host/help-routes.test.mjs test/architecture.test.mjs
fgos coding test run --base "$(git merge-base HEAD origin/main)"
```

Pass condition: all green, no limit raised, and the bytes written are under the bounds of acceptance criterion 4.
Record the wall time, the bytes written and `/proc/pressure/io` of each run in the closing report.

## Rollback

Revert the phase commit. Nothing outside the two test files changes.
