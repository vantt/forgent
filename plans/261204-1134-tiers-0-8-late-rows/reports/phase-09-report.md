# Phase 09 report: staged addon never rebuilt under a running suite

## Changed
- `scripts/lib/git-addon-stage.mjs`: staged addons now live in digest-keyed directories (`gitAddonRoot/<digest16>`; `gitAddonDirectory(cwd, digest?)` names the current one, falling back to an `unkeyed` directory when sources cannot be fingerprinted, which the dev-host launcher fixture needs). A rebuild stages into a new directory; the old one stays. `ensureGitAddon` prunes sibling directories unused longer than `GIT_ADDON_KEEP_MS` (6h, by directory mtime). `ensureHostBin` now captures cargo stderr, echoes it, and puts it on the error (`stderr`, `status`). `ensureAddonForScript` prints one `git-addon: building ...` stderr line before a build and nothing on reuse.
- `test/distribution/native-addon.test.mjs`: three new tests (rebuild into a new digest dir while old stays and is pruned once stale; host build stderr on the error; one build line, silent reuse).

## Verify
`node --test test/distribution/native-addon.test.mjs` -> 10 pass, 0 fail.

## Concerns
- `scripts/test-select-mutate.mjs:48` removes `gitAddonDirectory(worktreePath)` (now only the current digest directory, not the root); `gitAddonRoot` is the right call there. Outside my write scope.
- `test/scripts/run-rust-dev-host-staging.test.mjs` run directly (without the runner env) shows 4 failures with `process-door-not-shipped`, an environment cause in the process door, not the addon dir; not confirmed against the base commit.
- Keep window (6h) is my choice; the brief did not name one.
