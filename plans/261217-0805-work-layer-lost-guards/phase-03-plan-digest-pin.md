# Phase 3: pin a validate verdict to the plan.md digest

## Inputs
- `plan.md`, Outcome 3.
- Prior art: `git show 471aa547aa^:src/runner/operation-choice.mjs` lines 103-128.
- Reused: RUL-WF-13 milestone staleness (`packages/workflow/rust/src/digests.rs`, `projection.rs`
  `read_case_projection`), `port.rs` `proposed_achievements`.

## Footprint
See the phase table in `plan.md`, row 3.

## Steps
1. At settle, a milestone produced by a `gate-verdict` activity whose Unit names a plan with a `plan.md` gets that file
   as its subject: the achieved entry carries `subjectFiles` and the file digest (read in the reservation's worktree,
   else the main checkout).
2. The projection keeps `subjectFiles` on the milestone; `read_case_projection` computes the current digest of every
   milestone with `subjectFiles`, so an edited plan reads `stale` and admission refuses its dependants
   (`entry-milestone-stale`).
3. Workflow spec: RUL-WF-44 and the decision-history entry.

## Verify
`cargo test -p fgos-workflow --test admission plan_md`, `cargo test -p fgos-workflow`, then
`node scripts/test-affected.mjs run --base origin/main`.

## Rollback
`git revert` the phase commit.
