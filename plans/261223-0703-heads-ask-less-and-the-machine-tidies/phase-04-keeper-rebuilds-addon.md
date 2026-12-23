# Phase 4: The keeper rebuilds a stale addon

Capability: code:implement

## Inputs

- `plan.md`: criteria 3 and 4.
- `scripts/git-addon.mjs` and `scripts/lib/git-addon-stage.mjs` (`reuseGitAddon`, `ensureStagedOrBuiltGitAddon`).
- `apps/fgos/src/wiring/supervision/tidy.rs` from phase 3; `below_disk_floor` and the detached start of a review
  (`HostReview`) in `supervision.rs`.

## Steps

1. Give `scripts/git-addon.mjs` two flags over the existing doors: `--if-stale` builds only when the stage is missing or
   stale, and `--check` builds nothing and exits 0 when it is fresh, 3 when it is not. With no flag it still always builds.
2. Add the step `addon` after `catch-up` and `cases`. It does nothing when the main checkout has no
   `scripts/git-addon.mjs`, which is every project but the fgOS source.
3. The step keeps one record, `.fgos/runtime/keeper/addon-build.json`: the main commit, the process and the result. It
   returns at once when that commit is recorded fresh and its stage directory exists, or while the recorded process lives.
   Judge the process with `fgos_process::facts`, never by pid alone.
4. Otherwise run `--check`. When stale, and free disk is not below the floor, start `--if-stale` detached with a log under
   `.fgos/runtime/keeper/`, so the keeper's lock is not held during a build.
5. When a started build has ended, run `--check` again. Fresh is recorded. Still stale is one failure
   `addon-build-failed` naming the log, and that commit is not built again.
6. The keeper runs from an OS timer. The timer code already puts the folders of `node` and `cargo` on the unit's `PATH`
   (`packages/distribution/rust/src/timer.rs`, `wake_path`); prove that by its existing test, not on the host. A unit
   rendered before that may lack them: a missing tool fails the step by its name.
7. Tests: the script's flags with a stub cargo in the new Node test file. In `supervision_verbs.rs`, with a stub script: a
   stale stage starts one build, a second run during it starts none, a failed build is raised once, and a project without the
   script does nothing.
8. Name the step in the supervision spec.

## Decided

- Main moved while a build ran: compare the source digest that was built with the present one. When it changed, start over
  and raise nothing; only a build whose own sources are still stale is `addon-build-failed`.
- `--check` prints the digest and the stage directory, and the record stores both. An uncommitted edit of the sources in the
  main checkout is not rechecked until the commit changes; say so in the spec.
- `--check` exits 0 for fresh and 3 for not fresh. Any other exit, or no `node`, is the step's failure and starts no build.
- The script of today ignores unknown flags and builds. The step first makes sure the script knows `--check`, for example by
  a marker in its text, and does nothing when it does not, so it never builds in the foreground.
- Below the disk floor a stale stage is not built. It goes in phase 3's `kept` with a disk-floor code.
- Only the main checkout is rebuilt. A linked worktree has its own stage and is not the keeper's.
- No doctor row: the step runs only in the fgOS source checkout, which already needs `node` and `cargo` to build at all.

## Verify

`node scripts/run-tests.mjs test/distribution/git-addon-if-stale.test.mjs` and
`cargo test -p fgos --test supervision_verbs` pass, then `fgos coding test run --base <branch point>` shows no new red.

## Rollback

`git revert` of the phase commit; delete the state file and the log if wanted.
