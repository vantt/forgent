# task-spec: implement-item

domain: coding | stage: executing | role: implementer | requires-skill: fgos-coding-implement

## Input
- `plan.md`, already validated (`READY`/`READY WITH CONSTRAINTS`).
- `CONTEXT.md`'s locked D-IDs.
- A clean worktree on `fgw/<id>`, claim held.

## Output
- Code (and test) changes matching the plan's own file list, one commit
  (or a small coherent sequence) on `fgw/<id>`.
- Never hand-edit generated content (files or blocks written by `land.regenerate.run`); run the `land.regenerate.run` chain from `.fgos/config.yaml` to regenerate it. Rust files (`apps/**/*.rs`, `packages/**/*.rs`, `test/**/*.rs`) are in `land.regenerate.files` only because the command formats them; merge any conflict in hand-written content (Rust included) by hand.
- The item's own `verify` command running green.

## Gates
- Soft: `executing → planning` (re-plan) — re-crossable, but the reason
  must be recorded (D5).
- Hard: `approve`/`merge` into main (CTR005) — one-way; rework after this
  point is a new item, never a reopen.

## Verify-template
- The item's own `verify` field, a real runnable command: the item's own
  tests plus the project's affected-test command (in the fgOS repository
  `node scripts/test-affected.mjs run`); a project without one names its
  narrow test files — never a placeholder at return time. The whole suite
  is a declared gate at release, not a unit's verify.

## Collaboration

| Trigger | Call | To | Reason | Bóng về mang |
|---|---|---|---|---|
| A named library/API/pattern surfaces mid-implementation that cannot be resolved from context in hand | consult (sync) | researcher | consult | finding |
| An independent scoped subtask exists whose footprint does not touch the file(s) currently being edited | assist (sync) | helper | assist | work product + diff |
| `verify` is green (`fgos return` moved the item to `awaiting-approval`) | review (async) | reviewer | review | verdict + findings |
| A product decision outside the locked D-IDs is needed, and the question passes material/grounded/answerable | advise (async) | advisor | advise | answer, recorded as a decision |
| No trigger matches | — continue implementing — | | | |

**Verify-green is the ONLY trigger for `review`.** A HIGH-risk change
whose `verify` comes back red skips the handoff entirely — the item stays
with the implementer to keep fixing (tsk-2t9c D16 — found by independent
review of D14: an earlier version of this row's "or touches a HIGH-risk
area" disjunct was never actually built; risk level plays no role in
whether `review` fires).
