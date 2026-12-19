# Phase 3: `fgos coding test plan --json` before and after the toolchain port

Command (both bases): `fgos coding test plan --base <X> --json`, compared on its `data` object (the envelope's
`generated_at` differs per call).

Bases: `726c67c6a6` (the plan branch's branch point on main) and `1ced9d1e8f` (57 commits back; its diff to the branch
point holds 15 `.rs` files and 1 `.mjs` file, so both the Rust crate reach and the Node side are exercised).

## Step 1: before any edit

Run with `npm run fgos:dev -- coding test plan --base <X> --json` on the clean branch (HEAD `ac777a4894`):

| base | full | selected | crates (artifacts/tests) | data_hash (envelope) |
|---|---|---|---|---|
| 726c67c6a6 | false | 129 | 21 / 23 | dadcad78d828... |
| 1ced9d1e8f | false | 134 | whole workspace ("a workspace manifest or an unowned Rust path changed") | 08975a6a0e0f... |

## Step 6: after the move

A plan reads the working-tree change against `<base>`, so the move's own edited files join `paths` and a run on the
moved tree can never print the clean tree's bytes. The equal-output proof therefore runs the pre-move binary
(built from the clean HEAD with the move stashed) and the post-move binary on the SAME working tree and the same bases:

    fgos-coding-old test plan --base <X> --json   # built at ac777a4894
    fgos-coding-new test plan --base <X> --json   # built from the moved tree

| base | `data` of old vs new | diff lines |
|---|---|---|
| 726c67c6a6 | equal (131 selected, 21 crate(s) rebuilt, 23 with tests) | 0 |
| 1ced9d1e8f | equal (134 selected, whole workspace) | 0 |

The `npm run fgos:dev` output on the moved tree differs from the clean-tree output of step 1 only in `paths` (plus
`selected`/`reasons`/`untouched`/`run` for base `726c67c6a6`, which follow from the extra changed paths): the files this
phase edited. Nothing else changed.
