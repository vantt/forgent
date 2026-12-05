land: reclaim delivered dead candidates, name the rest, and trim the land target to a budget

# Phase 7 report

## What changed per step

1. **Refused candidates** (`packages/git/rust/src/incidents.rs`, `worktree.rs`). `free_retained_land` still tries the normal release. When the refusal names `worktree-dirty-preserved`, `worktree-delivery-unproven` or `resource-recovery-required`, it now calls `GitDriver::reclaim_refused_land_candidate`. The existing `free_retained_land_chains` door is unchanged, and `land.rs` in supervision already prints the kept notes, so it needed no edit.
2. **Land target budget** (`packages/distribution/rust/src/targets.rs`, `apps/fgos/src/wiring/worktree.rs`). `trim_to_budget` is a new function in the targets door. It uses the existing `in_use_by_process` check and runs after a delivered `fgos worktree remove` and in `fgos worktree targets`. The result is reported as `landTarget`.
3. **Tests.** `packages/git/rust/tests/incidents.rs` has three new tests; `packages/distribution/rust/tests/targets.rs` has the over-budget, in-use and within-budget cases.

## How each refusal state is decided

The decision comes from the candidate's real state. The refusal code only selects the path.

- **Delivered**: the tip is an ancestor of the destination, or its tree equals a destination commit (`delivery_by_ancestry_or_content`).
- **Dirt**: each dirty file must hold exactly the destination's blob at that path. Staged changes, conflicts and non-plain files never count. A deleted tracked file counts only when the destination lacks it too.
- **Freed**: delivered, and all dirt equals the destination. The dirt is reset to the tip, then the candidate is removed through `remove_land_candidate` with a delivery proof. This is the same door `--delivered-to` uses.
- **Kept, work not delivered**: the note gives the path, up to 5 unmerged commits and up to 5 dirty files. It ends with `fgos git status` and `fgos worktree remove <path> --delivered-to <dest> --discard-ignored`.
- **Kept, delivered but an operation on the candidate is unsettled** (`resource-recovery-required`): the note says to run `fgos git recover` first.
- **Kept, removal refused for another reason**: the note carries the refusal cause.

Nothing is deleted unless the destination already holds it.

## The new key

`cleanup.landTargetBudgetGb`. It is an integer with a minimum of 0, and 0 sets no budget. It sits in `core/config-standard/cleanup.yaml` and `core/config-schema/cleanup.schema.yaml`, not under `land`.

The default is **20 GiB**. The land target reached 70 GB, and the brief says to take the default from the measured size of one full build. I did not measure a full build on this machine in this run, because a measurement would have meant building under the 8 GB memory limit. Treat 20 as a judgment call and recheck it; the lead may want to confirm it against `du -sh` of a fresh land target.

## Trim rules

- Only `deps`, `build`, `incremental` and `.fingerprint` entries are removed, oldest first, until the target is under budget.
- The directory must carry `CACHEDIR.TAG`, as `cargo clean` requires.
- Symlinks are unlinked and never followed.
- A target in use is kept whole.
- A trim failure never fails the worktree removal.

## Results

All commands ran with `-j 2` and a single crate at a time. The default `CARGO_TARGET_DIR` was read-only, so I used `--target-dir /tmp/fgos-work/p07-target`.

- `cargo test -p fgos-git --test incidents`: 29 passed.
- `cargo test -p fgos-distribution --test targets`: 8 passed.
- `cargo test -p fgos-supervision --test land`: 125 passed.
- `cargo fmt --check -p fgos-git -p fgos-distribution -p fgos-supervision -p fgos`: clean. Plain `cargo fmt --check` failed because my shell's working directory was `packages/git/rust/tests`, not the workspace root.
- `cargo clippy --all-targets --no-deps -- -D warnings`: clean for `fgos-git`, `fgos-distribution` and `fgos-supervision`.
- Clippy for the `fgos` app crate fails on lints in files this phase did not touch: `apps/fgos/tests/start_context.rs`, `apps/fgos/tests/supervision_verbs.rs`, `apps/fgos/src/routing.rs`, `apps/fgos/src/wiring/doctor/git.rs` and `apps/fgos/src/wiring/git_incidents.rs`. Nothing is reported for `apps/fgos/src/wiring/worktree.rs`. These failures are not fixed here, because those files are outside the write scope.

## Not done, and gaps

- **Step 4** is skipped; the lead does it.
- **Trim trigger.** The trim runs from the `fgos worktree remove` wiring and from `fgos worktree targets`. I did not verify that a land's own cleanup path calls the same wiring. If it does not, "after each land" is only met when the land's worktree removal goes through `fgos worktree remove`.
- **Dirt-equals-destination case.** The incidents tests cover the tip on the destination and freed, dirt kept and named, and unmerged commits kept and named. They do not cover a file whose dirt equals the destination's content. That path is only exercised indirectly.
