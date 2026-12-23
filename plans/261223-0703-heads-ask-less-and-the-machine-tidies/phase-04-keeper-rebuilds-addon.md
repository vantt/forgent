# Phase 4: The keeper rebuilds a stale addon

Capability: code:implement

## Inputs

- `plan.md`: criteria 3 and 4.
- `scripts/git-addon.mjs` and `scripts/lib/git-addon-stage.mjs` (`reuseGitAddon`, `ensureStagedOrBuiltGitAddon`).
- `apps/fgos/src/wiring/supervision/tidy.rs` from phase 3; `below_disk_floor` and the detached start of a review
  (`HostReview`) in `supervision.rs`.

## Steps

1. Give `scripts/git-addon.mjs` two flags over the existing doors. `--check` builds nothing, prints the source digest and the
   stage directory, and exits 0 when the stage is fresh, 3 when it is missing or stale. `--if-stale` builds only when
   `--check` would say 3, and ends its log with one line that says how it ended. With no flag it still always builds. Both
   flags drop `FGOS_ACTIVE_MANIFEST_PATH` and `FGOS_ACTIVE_RELEASE_PATH`, or an inherited manifest hides a stale stage.
2. In `scripts/lib/git-addon-stage.mjs` a build takes the source digest before cargo starts and does not publish when the
   sources changed meanwhile. Today the digest is taken after the build, so old bytes can be published as fresh.
3. Add the step `addon` after `catch-up` and `cases`. It works on the main checkout only, and does nothing unless that is the
   fgOS source (`source_checkout` in `packages/distribution/rust/src/launcher.rs`) and the script there holds a unique marker
   for the two flags. An older script ignores flags and would build in the foreground.
4. Each run asks `--check`: it takes under a second. So there is no shortcut by commit, and a damaged stage or an uncommitted
   edit is seen. Exit 0 ends the step. Any exit but 0 and 3, or no `node`, is the step's failure and starts no build.
5. When stale, the step reads its one record, `.fgos/runtime/keeper/addon-build.json`: source digest, process, attempts.
   - The recorded process lives (`fgos_process::facts`, never by pid alone): do nothing. An unknown verdict is not alive.
   - Free disk is below the floor: build nothing, and put it in phase 3's `kept` with a disk-floor code.
   - The record is for another digest, or there is none: start `--if-stale` detached, with a log under
     `.fgos/runtime/keeper/`, so the keeper's lock is not held.
   - The same digest was built and the log says the build failed: a failure, and this digest is not built again. A log
     without an end line was interrupted, by a reboot for example: build once more, then it is a failure.
6. A failed build raises one event for its digest. `run_sweep_steps` puts `addon-` before the code and the queue drops an id
   it has seen, so the step answers `build-failed-<first 12 of the digest>: <log>`. The log names a missing `cargo`.
7. Tests. In the new Node test file, with a stub cargo: the exits of `--check`, that `--if-stale` builds only when stale, the
   inherited manifest, a damaged stage, and sources that change during a build. In `supervision_verbs.rs`, with a stub script:
   a stale stage starts one build; a second run during it starts none; a failed build is raised once and a commit that leaves
   the digest alone does not build again; another digest that fails raises its own event; an interrupted build is tried once
   more; below the disk floor nothing is built and `kept` says so; a script without the marker and another project's
   `scripts/git-addon.mjs` are never run.
8. Name the step in the supervision spec. The timer unit already has `node` and `cargo` on its `PATH`
   (`packages/distribution/rust/src/timer.rs`, `wake_path`, with its test); nothing is checked on the host. No doctor row: the
   step runs only where fgOS itself is built. Off unix the step does nothing if a detached start is not available there.

## Verify

`node scripts/run-tests.mjs test/distribution/git-addon-if-stale.test.mjs` and
`cargo test -p fgos --test supervision_verbs` pass, then `fgos coding test run --base <branch point>` shows no new red.

The census test (`packages/git/contracts/mutation-census.v1.json` holds a hash of both scripts) is red until phase 7 regenerates it.

## Rollback

`git revert` of the phase commit; delete the state file and the log if wanted.
