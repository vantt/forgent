# Phase 3 progress: a staged addon is never moved away under a loading process

Plan `261218-1525-land-gate-failure-causes`, phase 3 only (wave 1). Branch `plan/lg13`, worktree
`forgent-worktrees/lg13`, from `origin/main` `66e6a0e080`. Row `p-v3lldourz3`. Plan and phase status stay `draft`.

## What was done

1. **Root cause reproduced before any change** (`phase-03-cause.md`). The dev launcher (`stageLauncherDoor`,
   `npm run fgos:dev`) was a second writer of the published addon directory. It copied its own build into that
   directory file by file, and its build (`cargo build -p fgos -p fgos-node-addon`, unified features) gives other
   addon bytes than the stage door's (`-p fgos-node-addon`) for the same sources. Reproduction: 67 of 87 tests failed
   with 84 `digest mismatch` lines. Control: 87 of 87 passed.
2. **Fix inside the stage door.** `publishGitAddon` in `scripts/lib/git-addon-stage.mjs` is the one function that
   publishes built bytes. It reuses an intact directory or publishes a private one with one rename. `ensureGitAddon`
   and `stageLauncherDoor` both call it. The launcher writes no file into the directory any more. `native-door.mjs`
   and `run-tests.mjs` are unchanged: the load door was right, and the stage door was bypassed.
3. **Proof.** The stage door's immutability test in `test/distribution/native-addon.test.mjs` is extended rather than
   duplicated. The launcher now stages other bytes for the same sources, and the test checks that no published file
   changes and that the addon still matches the digest a running test holds. Run as its own case first, it failed on
   the unfixed launcher (three files got new inodes). It passes with the fix.
4. **Learning.** The decision is in `docs/platform/git/spec.md` §20 (2026-12-18 entry). The census
   (`packages/git/contracts/mutation-census.v1.json`) pins both scripts and was regenerated.

## Decisions made inside the frame

- **The footprint grew.** `scripts/run-rust-dev-host.mjs` holds the cause, and `docs/platform/git/spec.md` takes
  the L5 question 6 entry. Both are now in `plan.md` and the phase table. No other active plan writes
  `stageLauncherDoor`. `261217-2011-macos-node-suite-portable` lists the launcher file for its process scan, which is
  a different function, so the worst case is a text merge.
- **The census is listed in the plan footprint only, as a generated hot file.** The census pins both scripts
  (`test/setup/git-mutation-census.test.mjs` fails without a regeneration), so this branch regenerates it. Listing it
  in phase 3's table row made `fgos coding plan check` fail `exclusion-in-one-layer` against phase 2's
  `packages/*/rust/**`. The census is a shared generated file, so `plan.md`'s hot-files line now says: each phase
  regenerates it on its branch, and phase 4 regenerates it on the combined tree.
- **One proof, extended:** the plan asked for "one new test". The behaviour (a published directory is never rewritten)
  already had an owning test, so it was extended (design principle 8).
- **The plan's suspected mechanism was not the cause.** `publishAddonDirectory` moves a directory aside only when a
  hash check (`intactGitAddon` without load) fails. That check does not time out under load and never fired. It
  stays as it is (RUL104).
- **Rust side not run.** No Rust file, and no file any crate reads, changed: `mutation-census.v1.json` is read only
  by Node. The selector names 23 crates only because the JSON sits under `packages/git/`. Following the shared-machine
  rule, the near-workspace cargo run was not started.

## Gates

Env for every run: `CARGO_TARGET_DIR=$HOME/.cache/forgent-cargo-lg13 CARGO_INCREMENTAL=0 TMPDIR=/var/tmp/lg13`. Load
average was 9 to 26 throughout (other heads).

| Gate | Exit | Result |
|---|---|---|
| `cargo fmt` / `cargo clippy -D warnings` | n/a | no Rust file touched |
| New proof, fail first (own case, unfixed launcher) | 1 | `fgos.node`, `manifest.json` and `native-addon.json` replaced |
| `node scripts/run-tests.mjs --test-name-pattern "published digest directory" test/distribution/native-addon.test.mjs` | 0 | 1/1 |
| `node --test test/distribution/native-addon.test.mjs` (whole file, alone) | 0 | 10/10 in 16 min 43 s on the rebased tree (the 600 s runner limit kills it under this load; see follow-ups) |
| `node scripts/run-tests.mjs test/scripts/run-tests.test.mjs` | 0 | 83/83 |
| `test/scripts/run-rust-dev-host-staging.test.mjs` (in each reproduction run) | 0 | green 5 of 5 |
| `test/rust-host/dev-host.test.mjs` | 1 | 8 of 9 red, the same 8 on `origin/main` code (pre-existing load timeouts); with the timeouts raised in a scratch copy, the 3 cases run (default layout, `.fgos` symlink, concurrent consumers) pass |
| Reproduction with the fix, 5 runs | 0 x5 | 87/87 each, 0 `digest mismatch`, the launcher recompiled and staged mid-run each time |
| `fgos coding test run --only node --base origin/main --dir <wt>` with forced mid-run rebuilds, twice | 1, 1 | 905 tests each, 3 red each, 0 `digest mismatch`; every red is environment or trunk (`phase-03-cause.md`) |
| `fgos coding authority check --diff origin/main --dir <wt>` | 0 | 0 violations |
| `fgos coding plan check <plan dir>` | 0 | ok |
| `node scripts/git-one-door-scan.mjs --write-census` | 0 | 0 undeclared sites; census regenerated |
| census tests (`git-mutation-census`, `e3-census`, `census-drift`) | 0 | 15/15 |
| `node scripts/check-decision-citation-drift.mjs` | 1, then 0 | first trunk red only (`ADR0096` without a gloss in backlog rows `p-cxqcfeuzog` and `p-a35yslgjvu`, on `origin/main`); 0 after rebasing onto `26f6c8cfb0`, which glosses both |

Red classification: none of this phase's own. `digest mismatch` is 0 in every run after the fix.

## Follow-ups (not built, RUL104)

- **Prune can remove a directory a suite still uses.** `pruneUnusedAddonDirectories` removes a superseded digest
  directory by its mtime (more than 6 h since its last write). A directory that is reused for over 6 h keeps its old
  mtime, so a stage for other sources in the same checkout could remove it while a long suite reads it. This was not
  observed or reproduced. It is an idea for the owner: touch the directory on reuse, or keep the directory a live
  manifest names.
- **`test/distribution/native-addon.test.mjs` exceeds the 600 s file limit on this machine under I/O load.** It took
  13 to 17 min alone (the suite baseline is 43 s of CPU), because each stub stage copies about 800 MB. This was
  pre-existing, and this phase adds one launcher call (about 20 s). The file belongs on the load-flake row, or the
  stub bytes could shrink.
- **`test/rust-host/dev-host.test.mjs`** fails 8 of 9 cases on this machine both on `origin/main` and with the fix
  (30 s spawn timeouts, 20 s deadline). With the timeouts raised in a scratch copy, the default layout, the `.fgos`
  symlink refusal and the concurrent-consumers case pass with the fix. Same load class.
