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

## Not measured

- The full `--workspace --bins --lib --tests` build, before and after. The figures taken while the plan was written (cold
  7 min 38 s, 14 GB, shared directory) remain the only ones for that shape.
- The same commands in the old shared directory (before): a no-change or touched build in one directory shared by one
  tree behaves as in that tree's own directory, so only the cross-tree case differs, and that case was wrong, not slow.
- The ONNX-linked test targets.
