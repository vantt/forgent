# Phase 02: Value projection and the owner lens in work-item

Capability: `code:implement`. Criteria 1 (owning test), 2, 3, 4 (reasons). Decisions: VO-D1 (vector, compared by
bucket, no weighted sum, nothing stored by hand, rank applied at sort), VO-D2 (one function in `work-item/query`),
VO-D3 (lens shape), VO-D6 (reasons), VO-D7 and VO-D15 (incremental fold, one `apply`, three streams), VO-D8 (goal-less
tail), VO-D13 (facet), VO-D14 (waiting by bucket); planner decisions (a), (b), (c) in `plan.md`.

## Inputs

- `DISCUSSION.md` §6 (the lens order and the mermaid figure), §3 points 11, 17, 18, 23-26.
- `packages/supervision/rust/src/pull_order.rs` (the chain to move: P0 closure, flow-blockers, goal-less slot, goals,
  `order_fights_graph`, `p0_over_flow_blockers`) and its proof `packages/supervision/rust/tests/pull_order.rs`.
- `packages/work-item/rust/src/query/{ready.rs,unblock.rs,goals.rs,order.rs,mod.rs}`, `src/model/view.rs` (`apply`).
- Phase 01's facts on the item.

## Footprint

`packages/work-item/rust/src/query/**`, `packages/work-item/rust/tests/query/**`,
`packages/work-item/rust/benches/query.rs`, `packages/work-item/rust/src/lib.rs`.

## Steps

1. In `query/value.rs`, define `Signal` (an owner question or a friction record: id, open or settled, the item ids it
   touches, already resolved by the caller through `source`) and `ValueInput` = a work-item event with its sequence, or
   a signal. Work-item knows no other crate (design principle 2).
2. `ValueProjection` holds the `View`, a reverse `dependsOn` index, the open signals per item, and one `Vector` per
   open non-goal item: goal and rank inputs, mission, tier, Done-when facet, unblocks (count of open items that wait on
   it, through the reverse index), waiting (open owner questions, unsettled friction: two numbers, compared in that
   order), effort, risk, `created`, id. The vector holds intrinsic values only: no rank, no threshold (VO-D7 a).
3. One `apply(&mut self, input)`: a work-item event goes through `View::apply`, then marks dirty exactly the items it
   touches (VO-D7 b): the item itself for its own facts; for a link change, walk the reverse `dependsOn` edges from the
   change and recompute until a value does not change or a root is reached (the door refuses cycles, so this ends); a
   signal marks the items it names. `fold(inputs)` is `default()` plus `apply` for each; there is no second "compute
   all" path.
4. `owner_lens(&projection, facts, filter) -> Vec<Ordered>` with `facts` = flow targets and incident items (data from
   the caller, as `PullFacts` today) and `filter` = the reader's filter (ceiling reaches a stage; `todo` with
   dependencies met and `notBefore` passed; area, component, domain, stage). Buckets: P0 with its open closure first;
   flow-blockers by `top_unblock` rank; one goal-less slot = head of the goal-less tail by vector (planner decision a);
   active goals by `goalRank`; the goal-less tail. Inside a goal and in the tail: mission (`project` = `workflow` before
   `self`), tier, Done-when facet (more open rows in the facet first) then unblocks, waiting (questions, then friction),
   effort then risk (decision b), `created`, id. Keep `order_fights_graph` and `p0_over_flow_blockers` on the result.
5. Threshold (decision c): per call, a judged criterion carried by fewer than 80% of the items being ordered is
   treated as a tie and its reason reads `<code> off (<n>%)`.
6. `Reason { code, detail }` per item, with the codes of criterion 4; `Ordered::line()` prints them on one line
   (VO-D6, example in §6). `agent_lens(&projection, facts, filter, criteria: &[Code])` sorts by the given criterion
   order over the same vectors; the owner lens is the named default. Both read only.
7. Tests: move every case of `packages/supervision/rust/tests/pull_order.rs` into
   `packages/work-item/rust/tests/query/value_order.rs`, each assertion kept (the cases on plan admission and
   preparation stay in supervision for phase 03); add one case per new bucket and the threshold case; add
   `value_projection.rs` with the property test, written as a seeded loop over a small hand-rolled generator (the
   workspace has no `proptest`; add no dependency), over generated sequences of creates, link adds and retractions, fact sets,
   questions opened and closed, friction recorded and settled: after each input, the incremental projection equals
   `fold` from zero). Extend `benches/query.rs` with the owner lens at 1000 rows and record the number in the commit.

## Verify

`cargo test -p fgos-work-item query::` (the crate has one aggregate target, `tests/all.rs`; register the two new files
in `tests/query/main.rs`) and `cargo bench -p fgos-work-item --bench query` (a plain `fn main` bench), then
`fgos coding test run --base <branch point>`. Pass: green; the bench runs; no `what_if` call inside `value.rs`.

## Rollback

Revert the phase commit; nothing reads the new module until phase 03.
