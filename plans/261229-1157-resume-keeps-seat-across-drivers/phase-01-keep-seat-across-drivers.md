# Keep the seat, name the reason, keep the answer

Capability: `code:implement`. Acceptance criteria 2 to 6 of [plan.md](plan.md).

## Inputs

- `plan.md`, sections Cause and Approach.
- `docs/platform/seat-binding/spec.md` 5.4 and its decision history (section 15).
- `packages/seat-binding/rust/src/rank.rs`: the `walk.continuity` filter and the later "no usable account left" refusal.
- `packages/execution/engine/src/unit_run/run.rs`: `answer_wrong_briefs`, `run_unit_body`, `run_started`, `seat_state`,
  `bind_seat`, `bind_with`, `loop_start`; and `rotation.rs` `kept_binding_of` (read only).
- `packages/execution/engine/tests/unit_run.rs`: `a_wrong_brief_stops_the_unit_and_only_an_answered_resume_goes_on`.

## Files it may write

The footprint of phase 1 in `plan.md`.

## Steps

1. Reproduce first. In `seat-binding.golden.v1.json` add: a kept seat with `claude-cli-bwrap` while the launch view's default is
   the herdr invocation, and the reverse. Both must be seen to fail with `seat-continuity-unavailable`.
2. In the filter, compare `keep.invocation` only when the candidate has a pin. Correct the comment on `Walk.continuity` in `model.rs`.
3. Add golden cases that stay refused: another model, pool, effort, and a pinned invocation that differs.
4. Build the refusal detail from the candidates as they stood before the filter: the first field that differs, the kept value, what is
   offered. Set `config` where a line decides it. Assert the detail where the golden harness can, and update the expected text in `bind.v1.json`.
5. Extend the wrong-brief engine test: first drive without herdr, the seat blocks in round 2, resume with `herdrPresent: true` and an
   answer; the seat goes on. If the fixture host's bind is a stub, route this one test through the real bind, never a test-only branch in source.
6. For a resume that records a new answer, bind the seats in `rebind_keys` before the first `persist`. On a refusal return a coded
   error with the seat's reason, detail and `fgos run --resume <id> --reason "<answer>"`, and leave the case as
   `wrong-brief-unanswered` does (no settle, no admission release). A resume with no new answer behaves as today.
7. Test step 6: `unit.json` keeps `answer: null`, the port saw no further settle, and a second resume with the cause gone passes.
8. Update spec 5.4 point 6 with one line in section 15 giving the cause, and write the changelog fragment (`- Fixed:`).

## Verify

```bash
cargo test -p fgos-seat-binding -p fgos-execution -p fgos-execution-engine --no-run
cargo test -p fgos-seat-binding &  a=$!
cargo test -p fgos-execution golden_bind &  b=$!
cargo test -p fgos-execution-engine unit_run &  c=$!
wait "$a" && wait "$b" && wait "$c"
fgos coding test run --base <branch point>
```

Pass: all green, with the cases of step 1 seen red before the fix. The first command builds the three
test binaries once, so the narrow runs go side by side. A reviewer answers: which caller of the continuity walk was missed, and which new test stays green with the fix removed.

## Rollback

Revert the phase's commits. No stored data changes.
