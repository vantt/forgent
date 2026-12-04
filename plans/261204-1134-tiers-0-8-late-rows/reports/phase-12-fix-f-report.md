# Phase 12 fix F: a published staged-addon directory is immutable

## Change
`scripts/lib/git-addon-stage.mjs`: `ensureGitAddon` no longer publishes a digest directory file by file.
- After the cargo builds, if the digest directory already exists and is intact, it is reused untouched (env set, old digests still pruned).
- Otherwise `fgos.node`, the host, `manifest.json` and `source-digest` are written into a private `<digest>.<pid>.<rand>.tmp` directory beside it, then published with one `rename`. The manifest is built over the private files and its paths and `artifactDigest` are rewritten to the published directory name.
- If the rename loses to a concurrent stage and the winner is intact, the private directory is removed and the winner stays; a published directory that is not intact is moved aside, never written into.
- New `intactGitAddon` checks digest, manifest, addon hash, host and legacy payload. `reuseGitAddon` now builds on it (plus the addon load), so there is one check.
- The intact check used by staging hashes the addon and does not load it. A process that already holds another addon would refuse a load (`git-addon-second-load`) and would then replace a good directory.

## Proof
`node --test test/distribution/native-addon.test.mjs`: 11 pass, 0 fail. All earlier cases (reuse, prune, unkeyed, stderr capture, build line) are unchanged.
New test "a published digest directory is never rewritten…": a second stage from another `CARGO_TARGET_DIR` leaves inode and mtime of all four published files unchanged; two concurrent child-process stages both finish with a reusable directory and no `.tmp` directory left.

## Notes
- A second stage of the same digest now reuses the published bytes even when the new cargo output differs. That is the intent: bytes a suite loaded are never replaced.
- The reused directory's mtime is not refreshed, so the six-hour keep window counts from publication.
- The original failure was never shown directly; this removes the hypothesised cause.

Status: DONE

## Follow-up: door row count
The door row "temp file name of a Node write-then-rename" now allows 1 match in scripts/lib/git-addon-stage.mjs (was 7); the one match is the writability probe file, not the private staging directory (its name has a random part and matches no pattern). `node scripts/run-tests.mjs test/architecture.test.mjs`: 102 pass, 0 fail.
