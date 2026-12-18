# Phase 3: why a staged addon changed under a running suite

Plan `261218-1525-land-gate-failure-causes`, phase 3, row `p-v3lldourz3`. Measured on 2026-12-18 in the linked
worktree `forgent-worktrees/lg13` (branch `plan/lg13` from `66e6a0e080`), with a private `CARGO_TARGET_DIR`.

## Cause

There were two writers of the checkout's staged addon directory
(`.fgos/runtime/git-addon/<checkout>/<source digest>/`), and only one of them kept the rule that a published
directory is never written into.

1. **The stage door** (`ensureGitAddon` in `scripts/lib/git-addon-stage.mjs`) builds with
   `cargo build -p fgos-node-addon`, then publishes a private directory with one rename, or reuses the one already
   published for these sources (`ab6a93062e`, 2026-12-05).
2. **The dev launcher** (`stageLauncherDoor` in `scripts/run-rust-dev-host.mjs`, from `ab5a5fdf6b`, 2026-10-21)
   builds with `cargo build -p fgos -p fgos-node-addon`, then copied `fgos.node`, `fgos`, `fgos-coding`,
   `manifest.json` and `native-addon.json` into the same directory, one file at a time, whenever the bytes differed.
   `ab6a93062e` made the stage door immutable but left this second writer as it was.

The two cargo calls give different addon bytes for the same sources: building `fgos` and `fgos-node-addon` in one
call unifies the features of their shared dependencies. Measured in this worktree:

| Build | `libfgos_node_addon.so` sha256 |
|---|---|
| `cargo build --locked -p fgos-node-addon` (stage door) | `900fdaf9…05a1a1` |
| `cargo build --locked -p fgos -p fgos-node-addon` (dev launcher) | `81e501d6…93b410` |
| `cargo build --locked -p fgos-node-addon` again | `900fdaf9…05a1a1` (cargo prints `Compiling fgos-node-addon`) |

So every switch between the two doors recompiles the addon and leaves other bytes in the shared target directory,
and the launcher then wrote those bytes into the published directory. A test file reads the staged manifest once,
at import (`land-fixture.mjs`, `scoped-commit.test.mjs`, `worktree-fixture.mjs`: `readStagedManifest(built.manifest)`),
and `loadNativeAddon` (`scripts/lib/native-door.mjs:103`) hashes the addon file again whenever its inode or mtime
changes. Once the launcher replaced `fgos.node`, every later port opened by such a file answered
`git-addon-unavailable: digest mismatch`.

The launcher runs inside a suite in two ways: `test/scripts/run-rust-dev-host-staging.test.mjs` calls
`stageLauncherDoor()` on the real checkout, and any `npm run fgos:dev -- ...` in the same worktree (a lead running
`fgos:dev -- coding verify`, or a second command while the suite runs) stages through it. Either one rewrites the
directory when the target directory holds the other door's bytes, which it does after any `fgos:dev` call in that
worktree.

The plan's suspected cause, a load probe in `publishAddonDirectory` that times out under load, is not it: that probe
is `intactGitAddon` without `load`, a hash check that does not time out, and it never fired in the reproduction.

## Reproduction (before the fix)

```bash
export CARGO_TARGET_DIR=$HOME/.cache/forgent-cargo-lg13 CARGO_INCREMENTAL=0 TMPDIR=/var/tmp/lg13
node scripts/git-addon.mjs                        # stage door publishes D with 900fdaf9…
node scripts/run-rust-dev-host.mjs version        # launcher rebuilds and writes 3ca3b3a2… into D in place
node scripts/run-tests.mjs test/git/land.test.mjs test/git/scoped-commit.test.mjs \
  test/git/land-recovery.test.mjs test/git/worktree.test.mjs test/runner/worktree-ports.test.mjs \
  test/scripts/run-rust-dev-host-staging.test.mjs
```

| Run | Result | `digest mismatch` lines | `D/fgos.node` after |
|---|---|---|---|
| Reproduction (after an `fgos:dev` call) | exit 1, 87 tests, 20 pass, 67 fail; stderr has `Compiling fgos-node-addon` | 84 | `900fdaf9…` (rewritten mid-run from `3ca3b3a2…`) |
| Control, same command again (target and `D` now hold the same bytes, so the launcher writes nothing) | exit 0, 87 pass | 0 | unchanged |

After `fgos:dev` the directory held the launcher's bytes. The run's stage recompiled the stage door's bytes into the
target directory and reused the intact directory. Mid-run, the staging test's `stageLauncherDoor()` copied the target
bytes into the directory, and the git test files failed. The shape matches today's records: 33 to 45 failures in
`test/git/{land,scoped-commit,land-recovery,worktree}` and `test/runner/worktree-ports`, and `Compiling
fgos-node-addon` in the same run's stderr.

## Fix

The launcher stages through the stage door. `publishGitAddon(env, cwd, { addonFile, hostFile })` in
`scripts/lib/git-addon-stage.mjs` is the one function that publishes built bytes: it reuses an intact directory
published for these sources, or publishes a private one with one rename. `ensureGitAddon` builds and then calls it.
`stageLauncherDoor` calls it with the launcher's target directory and no longer writes any file itself. The
launcher's own process door may now load the stage door's build of the same sources; its host child still runs from
its per-run copy of what it just built (unchanged). An unkeyed tree (a launcher fixture without a workspace) uses the
same `unkeyed` directory name as before.

The proof extends the stage door's owning immutability test in `test/distribution/native-addon.test.mjs` instead
of adding a second one (one proof per behaviour): "a published digest directory is never rewritten: a second stage of
the same sources, or the dev launcher with other bytes built from them, reuses it, and a concurrent pair both end
loadable". No existing test proved it: that test staged through `ensureGitAddon` only, with a stub cargo that copies
the same bytes for every target directory, and `test/scripts/run-rust-dev-host-staging.test.mjs` only checks that an
unchanged door is not rewritten. Written first as its own case, it failed on the unfixed launcher: `fgos.node`,
`manifest.json` and `native-addon.json` got new inodes and mtimes. It passes with the fix.

## Verify runs (after the fix)

Same environment, branch `plan/lg13` at the fix commit.

**The reproduction, 5 times** (`repro.sh`: before each run, `node scripts/run-rust-dev-host.mjs version`; then the six
files above; 25 s into the run a third process runs the launcher again, which recompiles the addon and stages mid-run):

| Run | Tests | Failed | `digest mismatch` | Launcher recompiled `fgos-node-addon` mid-run, finished before the suite | `D/fgos.node` before / after |
|---|---|---|---|---|---|
| 1 | 87 | 0 | 0 | yes (20:51:38, suite ended 20:52:07) | `900fdaf9a999` / `900fdaf9a999` |
| 2 | 87 | 0 | 0 | yes (20:53:21 / 20:53:43) | same |
| 3 | 87 | 0 | 0 | yes (20:54:56 / 20:55:18) | same |
| 4 | 87 | 0 | 0 | yes (20:56:33 / 20:56:55) | same |
| 5 | 87 | 0 | 0 | yes (20:58:13 / 20:58:38) | same |

**Two consecutive verify-style Node runs** (row `p-v3lldourz3`'s done-when). A full `fgos coding verify` with the whole
Rust workspace was not run on this shared machine. Instead each run was
`fgos coding test run --only node --base origin/main --dir <worktree>`, the pack's Node runner over the 113 files this
change reaches. That set includes `test/git/{land,scoped-commit,land-recovery,worktree}`,
`test/runner/worktree-ports`, the launcher's staging test and `native-addon.test.mjs`. While the suite ran, the dev
launcher forced an addon rebuild and a stage at about 2, 6 and 12 minutes.

| Run | Window | Node tests (first pass) | Failed | `digest mismatch` | Launcher rebuilds during the run | `D/fgos.node` after |
|---|---|---|---|---|---|---|
| 1 | 20:59:52-21:20:08 | 905 | 3 | 0 | 2, each `Compiling fgos-node-addon` | `900fdaf9a999` |
| 2 | 21:20:08-21:44:17 | 905 | 3 | 0 | 2 compiles (one stage finished in the window) | `900fdaf9a999` |

The reds were none of this cause:

- `test/distribution/native-addon.test.mjs`, both runs: killed at the runner's 600 s file limit. Alone it passes 10
  of 10 in 16 min 43 s on this machine under I/O load; its suite baseline is 43 s of CPU, and each stub stage copies
  about 800 MB. Pre-existing slow file, environment.
- `test/helpers/process-tmp-root.test.mjs` (run 1): an ENOENT on a seal-wait fixture under load. The file passed its
  rerun.
- `test/event-store/door-fixtures.test.mjs` (run 2): the census bench `spawnSync` ran past its 45 s timeout under
  load. It passes alone (1 of 1).
- `test/scripts/check-decision-citation-drift.test.mjs`, both runs: trunk red. A backlog row file on `origin/main`
  (`p-cxqcfeuzog`) cites `ADR0096` without a gloss, and `node scripts/check-decision-citation-drift.mjs` reports the
  same finding on the branch point.
