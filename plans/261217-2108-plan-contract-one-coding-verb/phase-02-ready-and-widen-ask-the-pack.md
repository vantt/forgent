# Ready and widen ask the pack

## Inputs

- `apps/fgos/src/pack_exec.rs` (`capture`, its one caller in `wiring/knowledge_views.rs`).
- `apps/fgos/src/wiring/backlog_host.rs`, `serve_call`: the one path of every `backlog set`, the fast lane included
  (`DoorRecord::set_status` in `wiring/supervision.rs`).
- `widen_refusal` in `wiring/backlog_checkpoint.rs` and its two callers (the checkpoint render; `run_widen` in
  `wiring/supervision.rs`).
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
4. Give `widen_refusal` the candidate text of `plan.md`, which both callers already hold. For a fast plan, ask
   `coding plan check <dir> --only fast-lane --input -` and answer `fast-lane-not-small` with its first message.
5. Delete `fast_lane_not_small`, `PathKind`, the `FastLane` struct and its parsing from `portfolio.rs`, `path_kind` from
   `backlog_checkpoint.rs`, and the unit test in `packages/supervision/rust/tests/portfolio.rs`. The commit names
   `domains/coding/rust/tests/plan_check.rs` as the new owner of the rule.
6. Move the scene of `pack_route.rs` that builds a release with a pack into `apps/fgos/tests/pack_release.rs`, with a
   stub whose answer the test sets. Use it for the ready cases (refused and no event; passed; phase address not asked;
   pack not shipped), and for the fast-lane widen test, which now proves the wiring only.

## Verify

`cargo test -p fgos --test all pack_route`, `cargo test -p fgos --test all supervisor_widen_on_a_fast_plan`,
`cargo test -p fgos-supervision`; then `fgos coding test run --base <commit before this phase>` with no new red.

## Rollback

Revert the phase commit; the rule returns to `portfolio.rs`.
