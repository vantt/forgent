# Phase 12 fix E: intermittent nested runner status 1

## Result

Not reproduced. Only change landed: the real-run cases now show the nested runner's log.

## (1) Diagnostics (done)

`test/scripts/run-tests.test.mjs`, the cases that spawn the runner for real against a fixture tree:

- "the script itself, spawned as a real process ... exits 0": the driver now passes `log: (m) => lines.push(m)`, prints the lines to stderr, and the status assertion message carries them.
- "a real run measures its CPU and each test file's ...": the driver returns `lines` next to status/fileCpu; every assertion message is the JSON of status, fileCpu, lines and the driver's stderr.
- "a test file that exits after its first case ...": already carried lines, status and stderr; unchanged.

No assertion was weakened; each one now only has a message.

## (2) Reproduction attempts

In this confined session (`/var/tmp` is read-only), with the staged addon fresh:

- `node scripts/run-tests.mjs test/scripts/run-tests.test.mjs` alone: real-run cases pass.
- Three concurrent runs in one checkout: `run-tests.test.mjs` + `test-proof-inventory.test.mjs`; `run-tests.test.mjs` + `native-addon.test.mjs`; `run-tests.test.mjs` alone. The real-run cases passed in all three. No `git-addon-unavailable` line appeared.
- The only failures were 4 cases that need `/var/tmp` (EROFS, sandbox): fixture root and the SIGTERM/SIGINT/SIGHUP gate cases. They are unrelated and fail identically on every run.

Not reproduced, so no cause is proven and no fix is landed for it.

## Unproven hypothesis (for whoever sees it again)

`ensureGitAddon` in `scripts/lib/git-addon-stage.mjs` publishes the files of a digest dir one by one: `fgos.node`, host, `manifest.json`, then `source-digest`, each by rename. If two stages in one checkout produce different bytes for the same source digest (different `CARGO_TARGET_DIR`, ort-static env), a reader can see the new `fgos.node` with the old manifest, and `loadNativeAddon` throws `digest mismatch` (`src/native/door.mjs:60`). `reuseGitAddon` swallows that and the caller rebuilds, replacing bytes under a running suite. A fix would publish a whole directory by a single rename and never touch a published one. It was not built because the failure was not shown; the next failing gate now prints the nested runner log, which will say whether this is the cause.
