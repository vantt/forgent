# Keep the seat and name the reason

Capability: `code:implement`. Acceptance criteria 2, 3 and the seat binding part of 7 in [plan.md](plan.md).

## Inputs

- `plan.md`, sections Cause and Approach (points 1 and 2).
- `docs/platform/seat-binding/spec.md` 5.4 and section 15.
- `packages/seat-binding/rust/src/rank.rs`: `Cand::matches`, the `walk.continuity` filter, the later "no usable account left" refusal.

## Files it may write

The footprint of phase 1 in `plan.md`.

## Steps

1. Reproduce: golden cases with a kept `claude-cli-bwrap` while the launch view's default is the herdr invocation, and the reverse. See both fail.
2. Compare `keep.invocation`, in the filter and in the "already failed" check under continuity, only when the candidate is pinned. Correct the comment on `Walk.continuity`.
3. Golden cases that stay refused: another model, pool, effort, a pinned invocation that differs, a failed candidate offered with the other invocation.
4. Build the detail from the candidates as they stood before the filter, and set `config` where a line decides it. In the later refusal give
   the inner reason; add a case for exhausted accounts and one for another cause. Update the text in `bind.v1.json`.
5. Update the spec point and add one line with the cause in section 15.

## Verify

```bash
cargo test -p fgos-seat-binding -p fgos-execution --no-run
cargo test -p fgos-seat-binding &  a=$!
cargo test -p fgos-execution golden_bind &  b=$!
wait "$a" && wait "$b"
fgos coding test run --base <branch point>
```

Pass: all green, and the cases of step 1 were red before the fix.

## Rollback

Revert the phase's commits.
