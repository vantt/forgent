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

## Not measured

The run was stopped on purpose: it held up the landing and disk was tight. These are still owed before the plan closes,
so criterion 6 is not met yet:

- full workspace, shared directory: one leaf crate touched, and tree B building after tree A;
- full workspace, a worktree's own directory (after): cold, no change, one leaf crate touched, size;
- a second worktree's own directory for the full workspace.
