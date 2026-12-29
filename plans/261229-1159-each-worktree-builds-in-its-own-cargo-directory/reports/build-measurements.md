# Build measurements and census run

Machine fg-server2, 2026-12-29, `CARGO_BUILD_JOBS=8`, load average 16 to 52 while measuring. All directories were
under `/var/tmp` and removed afterwards.

## Census script with a seat's variable

Tree A: a copy of the branch whose `fgos-git` has one extra public function. It built the Git addon into a shared
directory (`node scripts/git-addon.mjs`). Tree B: the branch's own worktree, with no staged addon and its own directory
in `CARGO_TARGET_DIR`, ran `node scripts/git-one-door-scan.mjs --root .`.

- B's cargo output named 78 workspace package paths, every one inside B; none of A.
- That first run exited 1 on a declaration in `scripts/lib/git-one-door-declarations.v1.json` that pins a source line the
  change edited (a second pinned line had moved too). With both updated the scan exits 0 with 0 undeclared sites.

## `cargo build -p fgos`, one directory per worktree (after)

| tree | build | seconds | size |
|---|---|---|---|
| B | cold | 94 | 4.7 GB |
| B | no change | 0.3 | |
| B | one leaf crate touched | 8.6 | |
| A | cold | 59 | 3.9 GB |
| A | no change | 1.5 | |

The Git addon build alone took 5.6 GB in each directory.

## Full workspace, shared directory (before)

`cargo build --workspace --bins --lib --tests --keep-going` on a copy of the branch, `CARGO_BUILD_JOBS=8`, load 38 at
the reading, no `ORT_LIB_LOCATION` in the environment. No target failed.

| tree | build | seconds | size |
|---|---|---|---|
| A | cold, 304 crates | 214 | 21 GB |
| A | no change | 0.5 | |

The size was read after the run was stopped, when the next step (one leaf crate touched) had already started.

## Full workspace, the remaining figures (taken after the landing)

Same command and `CARGO_BUILD_JOBS=8`, on two `git archive` copies of the landed commit ffca8e6507 (A and B, both
written before anything was built), each build directory named in `CARGO_TARGET_DIR` under
`/data/project-data/forgent/batch-targets/measure`, removed afterwards. No `ORT_LIB_LOCATION`. Every build exited 0.
The leaf crate touched is `packages/convention/rust/src/lib.rs` (its dependents rebuild, 25 crates). Load is the
1/5/15 minute average before and after; other work ran on the machine the whole time.

| directory | tree | build | seconds | crates compiled | size | load before | load after |
|---|---|---|---|---|---|---|---|
| shared (before) | A | cold | 268 | 304 | 20 GB | 31 21 21 | 31 30 25 |
| shared (before) | A | no change | 3.0 | 0 | 20 GB | 30 30 25 | 30 30 25 |
| shared (before) | A | one leaf crate touched | 74 | 25 | 22 GB | 30 30 25 | 33 31 26 |
| shared (before) | B | after A | 5.0 | 0 | 22 GB | 33 31 26 | 31 31 26 |
| own (after) | A | cold | 305 | 304 | 20 GB | 30 31 26 | 67 49 34 |
| own (after) | A | no change | 1.1 | 0 | 20 GB | 67 49 34 | 67 49 34 |
| own (after) | A | one leaf crate touched | 60 | 25 | 22 GB | 67 49 34 | 54 49 35 |
| own (after) | B | cold | 220 | 304 | 20 GB | 54 49 35 | 42 44 36 |
| own (after) | B | no change | 0.9 | 0 | 20 GB | 42 44 36 | 42 44 36 |
| own (after) | B | one leaf crate touched | 54 | 25 | 22 GB | 42 44 36 | 54 47 38 |

Reading: warm builds cost the same in both layouts. The price of an own directory is one cold build (about 4 to 5
minutes at load 30 to 67) and 20 to 22 GB per directory, so about 44 GB for two filled worktrees against 22 GB shared.
The shared "B after A" row is the fault itself: B compiled nothing and took A's artifacts as its own. The seconds were
taken at different loads and are not a precise before/after comparison.
