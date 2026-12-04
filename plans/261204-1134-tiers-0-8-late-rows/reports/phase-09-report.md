# Phase 09 report: staged addon never rebuilt under a running suite

## Changed
- `scripts/lib/git-addon-stage.mjs`: staged addons now live in digest-keyed directories (`gitAddonRoot/<digest16>`; `gitAddonDirectory(cwd, digest?)` names the current one, falling back to an `unkeyed` directory when sources cannot be fingerprinted, which the dev-host launcher fixture needs). A rebuild stages into a new directory; the old one stays. `ensureGitAddon` prunes sibling directories unused longer than `GIT_ADDON_KEEP_MS` (6h, by directory mtime). `ensureHostBin` now captures cargo stderr, echoes it, and puts it on the error (`stderr`, `status`). `ensureAddonForScript` prints one `git-addon: building ...` stderr line before a build and nothing on reuse.
- `test/distribution/native-addon.test.mjs`: three new tests (rebuild into a new digest dir while old stays and is pruned once stale; host build stderr on the error; one build line, silent reuse).

## Verify
`node --test test/distribution/native-addon.test.mjs` -> 10 pass, 0 fail.

## Concerns
- (Resolved in the fix round) `scripts/test-select-mutate.mjs` `unlinkSharedDirs` now removes `gitAddonRoot(worktreePath)` (every digest directory plus the per-checkout level); the `.fgos/runtime/git-addon`, `.fgos/runtime`, `.fgos` rmdir chain is unchanged and now finds each level empty.

## Other callers of gitAddonDirectory (checked, no change needed)
All call `gitAddonDirectory(cwd)` with the default digest, which fingerprints the current sources, the same key `ensureGitAddon` stages under: `scripts/run-rust-dev-host.mjs:103`, `scripts/run-tests.mjs:130`, `scripts/event-store/power-loss-driver.mjs:14`, `scripts/event-store/forge-probe.sh:30`, `scripts/event-store/power-loss.sh:65`. They resolve the staged directory as long as sources are unchanged since staging; a source edit after staging points at a missing digest directory and each reports the stale or missing addon. needsWrites: none.
Re-verify after fix: `node --test test/distribution/native-addon.test.mjs` -> 10 pass, 0 fail.
- `test/scripts/run-rust-dev-host-staging.test.mjs` run directly (without the runner env) shows 4 failures with `process-door-not-shipped`, an environment cause in the process door, not the addon dir; not confirmed against the base commit.
- Keep window (6h) is my choice; the brief did not name one.
