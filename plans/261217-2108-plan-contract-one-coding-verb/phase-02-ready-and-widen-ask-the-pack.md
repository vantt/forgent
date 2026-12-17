# Ready and widen ask the pack

## Inputs

- `apps/fgos/src/pack_exec.rs` (`capture`, its one caller in `wiring/knowledge_views.rs` line 239). Today `capture`
  sets stdin to null and turns any non-zero exit into `Err`, dropping stdout.
- `apps/fgos/src/wiring/backlog_host.rs`, `serve_call`: the one path of every `backlog set`, the fast lane included
  (`DoorRecord::set_status` in `wiring/supervision.rs`, called from `run_fast_lane`). The plan arm calls
  `door.set_artifact` inside `with_door`, which takes the write lock; the check goes before `with_door`.
- `widen_refusal(main, before: &Plan, after: &Plan)` in `wiring/backlog_checkpoint.rs` and its two callers: the
  checkpoint's `render` (the widened text `current` it judges) and `run_widen` in `wiring/supervision.rs`
  (`candidate_text`). It reads `verify.regenerate.files` itself today; that read moves to the pack.
- The same file's `checkpoint_load` (claim fields read from the tip into `claim_tip` for a plan the store holds no
  claim on, `c6619a355a`) is not touched by this phase; its test in `apps/fgos/tests/backlog_checkpoint.rs` must stay
  green.
- `apps/fgos/tests/pack_route.rs`: a scene with a release that ships a stub pack.
- `plan.md`, "The contract the phases share".

## Files

As listed for phase 2 in the plan.

## Steps

1. Let `capture` take optional stdin and return the exit status with stdout, so a caller can read the report of a check
   that answered "no". Move the `knowledge_views.rs` caller in the same commit; keep `None` for a pack not shipped.
2. In `serve_call`, before the door and its write lock open: for `set` with `--status ready` on a plan address with no
   `#`, run `coding plan check <main checkout>/plans/<dir> --as ready`. On failure answer `plan-contract-failed` with up
   to five error messages and the count of the rest, and write nothing. A pack that fails to answer refuses with its own
   message. A pack not shipped passes and adds `planCheck: "not-shipped"` to the answer.
3. Add the refusal code to `packages/work-item/contracts/backlog-door.v1.json`.
4. Add the candidate text of `plan.md` as a parameter of `widen_refusal`; both callers already hold it. For a fast
   plan (`after.is_fast()`), ask `coding plan check <dir> --only fast-lane --input -` and answer
   `WidenRefusal::FastLaneNotSmall` (code `fast-lane-not-small`, kept) with its first message. Drop the function's own
   read of `verify.regenerate.files`.
5. Delete `fast_lane_not_small`, `PathKind`, the `FastLane` struct, the `Vocabulary.fast_lane` field and its parsing
   from `portfolio.rs`, `path_kind` from `backlog_checkpoint.rs`, and the unit test in
   `packages/supervision/rust/tests/portfolio.rs` (the cases from its `use ...::{fast_lane_not_small, PathKind}`). The commit names
   `domains/coding/rust/tests/plan_check.rs` as the new owner of the rule.
6. Move the `Scene` of `pack_route.rs` that builds a release with a pack into a new `apps/fgos/tests/pack_release.rs`,
   with a stub whose answer the test sets, and load it from `apps/fgos/tests/all.rs` (`pack_route` keeps using it).
   Put the ready cases there (refused and no event; passed; phase address not asked; pack not shipped). The fast-lane
   widen test in `supervision_verbs.rs` (its own test target) now proves the wiring only.

## Verify

`cargo test -p fgos --test all pack_route pack_release`,
`cargo test -p fgos --test supervision_verbs supervisor_widen_on_a_fast_plan`, `cargo test -p fgos --test backlog_checkpoint`,
`cargo test -p fgos-supervision`; then `fgos coding test run --base <commit before this phase>` with no new red.

## Rollback

Revert the phase commit; the rule returns to `portfolio.rs`.
