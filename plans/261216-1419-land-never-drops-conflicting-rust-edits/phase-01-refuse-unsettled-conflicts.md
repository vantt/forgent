# Phase 1: Refuse a conflict the regeneration cannot settle

## Inputs

- `plan.md` in this directory: the three cases and the approach.
- `packages/supervision/rust/src/land.rs`: `branch_attempt` (conflict list and `base_files`), `plan_outside_slot` (the
  one call of `regenerate`), `regenerate`, `reusable`, `judge_unwritten_index`, `overlay`.
- `packages/supervision/rust/tests/land.rs`: `Fixture`, `a_conflicting_census_lands_regenerated`,
  `a_conflict_outside_the_declared_files_refuses_before_any_candidate_is_prepared`.
- `docs/platform/supervision/spec.md`: "Lead to land" and the dated decision list that holds PS-4.
- `domains/coding/AGENTS.md`, "Land-ready close step"; `domains/coding/task-specs/implement-item.md`, "Output".

Line numbers move often in `land.rs`; find code by name.

## Files it may write

The phase's row in `plan.md`. The mutation census is generated: rebuild it with the command in `land.regenerate.run`,
never edit it by hand.

## Steps

1. **Write the failing tests first**, in `packages/supervision/rust/tests/land.rs`, and keep their output on the base
   code for the report. Each uses `topic` and `move_remote` to make both sides change the same line:
   - a file the command only reformats (for example a `sed` that squeezes spaces), each side adding different words:
     `land-conflict-aborted`, the detail names the file, `remote_tip` unchanged;
   - the same file conflicting together with a fully generated one: still refused;
   - a file where the command rewrites only a marked block and the conflict is in the prose outside it: refused;
   - a listed file whose `when` matches no landed path: refused;
   - a conflicting file whose target copy makes the command itself fail: `land-conflict-aborted` naming the file, where the
     base code answers `land-regenerate-failed`;
   - two sides that differ only in formatting: the land succeeds. This one is expected to pass on the base code too; it
     guards against refusing too much.
2. **Pass the conflicted listed paths from `branch_attempt` to `plan_outside_slot`**, each with the branch's bytes
   (`blob_at(source, path)`; `None` when the branch deleted the file). `base_files` keeps the target's bytes as now.
3. **Compare the two regenerations in `plan_outside_slot`**, in the branch that regenerates. Leave out any path the door
   wrote itself in this attempt (`door_files`, such as the backlog index). If paths remain:
   - when the regeneration does not run, refuse at once;
   - otherwise call `regenerate` as today and keep its answer; then write the branch's bytes into the candidate
     worktree, or delete the file for `None`, and call `regenerate` again. It returns every listed file that differs from
     the candidate commit and restores the worktree, so equal answers mean equal final bytes;
   - answers differ: refuse. Apply nothing to the candidate before this point.
4. **Word the refusal.** Code `land-conflict-aborted`. The detail starts with the conflicted paths whose final bytes
   differ (all of them when only another file differs), then says: merge the target into the branch, keep both sides'
   edits, regenerate, land again. If either run fails as a command while such paths remain, refuse with the same code,
   name the conflicted paths and carry that failure's text and log: a tree holding the target's copy of a conflicted file
   may not compile. Without such a conflict a failed run stays `land-regenerate-failed`.
5. **Check the reuse path.** `Outside::Carried` does not regenerate. It is reached only when the branch tip is the same
   and the trunk moved outside `when` and the listed files, so the earlier attempt's comparison still holds. Confirm this
   in `reusable` and state it in the comment there. If it does not hold, compare again instead.
6. **Correct the advice.** In `domains/coding/AGENTS.md` step 1: take the target's copy and regenerate only for a file
   the command writes whole; merge by hand a conflict in hand-written content, which includes every Rust file and the
   text outside a generated block. In `implement-item.md`: never hand-edit generated content; Rust files are in the list
   only because the command formats them.
7. **Update the spec and the changelog.** Change the "Lead to land" text, add one dated line to the decision list that
   extends PS-4 and says why, and write the `- Fixed:` fragment.
8. **Record the cost.** Time `regenerate` once in the worktree and put the figure in the phase report.

## Verify

- `cargo test -p fgos-supervision`
- `node scripts/test-affected.mjs run --base <branch point>`
- `cargo fmt --all --check`

Pass: all green, and step 1's refusal tests were seen to fail on the base code.

## Rollback

Revert the phase's commit. No stored data changes.
