# Phase 4: idle nudges leave their result

Capability: `code:debug`.

## Inputs
- `nudge_idle_heads`, `running_heads`, `head_activity` in `apps/fgos/src/wiring/supervision.rs`; `idle_nudge_step` in `packages/supervision/rust/src/watcher.rs`
- `renudge` in `packages/mailbox/rust/store/src/verbs.rs`; cause 3 of `plan.md`

## Files
`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`, `docs/platform/supervision/spec.md`

## Steps
1. Failing test, with an idle pane and old mail (the existing nudge test starts from an open event, so this needs its own setup): a nudge that is refused leaves its reason beside `tries` and `last` for that head in the existing history file, and the event
   raised after the last try carries it.
2. Keep the result `renudge` returns, a refusal and an error included. Carry it forward when a tick rewrites the entry, and print one line per
   nudge (time, role, result) to the keeper job's output, because the entry is deleted once the mail is read.
3. Look for the miss: replay an idle head with old mail through each early exit (role holder not found, record busy, activity unknown,
   wake refused). For one that explains it, write the failing test and fix it.
4. If none reproduces, write what was tried in the closing report as named debt. Do not guess a fix.

## Verify
`cargo test -p fgos --test supervision_verbs`, `cargo test -p fgos-supervision` and `fgos coding test run --base mailbox-delivery-latency-and-loss/plan`.
Pass: green, and the test of step 1 was seen red first.

## Rollback
Revert the phase's commit. An older reader ignores the extra field in the history file; confirm this in step 1.
