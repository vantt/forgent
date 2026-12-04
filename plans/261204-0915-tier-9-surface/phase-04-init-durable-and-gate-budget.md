# Phase 4: Init writes root.json durably; its gate test has a named budget

Parked: code:implement binds deepseek-flash on this machine, which made no edit in 35 min on any wave-1 unit (gemini route has no herdr and no account; lane pool full at 9 units); lifts: q-ndntnkx57f

Capability: `code:implement`. Wave 1. Rows: `p-riuh7xxdga`; `p-x2ta6ba5aj` (code part; its 20-CI-run proof is the
debt-ok criterion 5 and the row stays open).

## Inputs

- `plan.md` Outcome 4, criteria 4 and 5.
- `packages/distribution/rust/src/init.rs` near 1586 (`std::fs::write` of `root.json`) and the durable write of
  `activation.json` just below; near 2938-2955 (`GATE_BOUND_MS` 3000 / 1000 on Linux and its assert).
- `packages/component-authority/model/doors/fsync-a-file-or-directory-from-rust.yaml` (the door and its allowed
  callers).

## Files it may write

`packages/distribution/rust/src/init.rs`, `packages/component-authority/model/doors/fsync-a-file-or-directory-from-rust.yaml`,
its report.

## Steps

1. Write `root.json` through the durable-file door like `activation.json`; make the door row admit no other plain
   writer in `init.rs` (whatever check the door row drives must fail on a new one).
2. Rewrite the gate-time test to assert the gate's behaviour (it refuses or passes for the right reason) without a
   tight wall-clock bound, or derive the bound from the real requirement with margin and name its source in the test.
   No retry loop.

## Verify

`cargo test -p fgos-distribution init` and `node --test test/architecture.test.mjs` (door rows). Pass condition:
criterion 4.

## Rollback

Revert the phase's merge commit.
