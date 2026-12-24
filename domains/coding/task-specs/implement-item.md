# task-spec: implement-item

domain: coding | stage: executing | role: implementer | requires-skill: fgos-coding-implement

## Input
- The plan (`plans/<dir>/`) and its phase file, already validated (`READY`/`READY WITH CONSTRAINTS`).
- The decisions of the discussion the plan names as source.
- A clean worktree on the item's branch, the plan's claim held (`fgos backlog claim plan:<dir>`).

## Output
- Code (and test) changes matching the plan's own file list, one commit
  (or a small coherent sequence) on the item's branch.
- Never hand-edit generated content written by `verify.regenerate.run`;
  run the chain from `.fgos/config.yaml` to regenerate it. Merge any
  conflict in hand-written content by hand, including every source file
  the command only formats, Rust included.
- The item's own `verify` command running green.
- Where an acceptance criterion is a reproduction of a failure, it is run before the change and after it, and both
  results are shown.

## Gates
- Soft: `executing → planning` (re-plan) — re-crossable, but the reason
  must be recorded (D5).
- Hard: `fgos land` into main (CTR005; merge consent is the human gate's) — one-way; rework after this
  point is a new item, never a reopen.

## Verify-template
- The item's own `verify` field, a real runnable command: the item's own
  tests plus the project's affected-test command (`fgos coding test run`,
  which reads the project's `verify.tests`); a project without a runner there names its
  narrow test files — never a placeholder at hand-back time. The whole suite
  is a declared gate at release, not a unit's verify.

## Collaboration

| Trigger | Call | To | Reason | Bóng về mang |
|---|---|---|---|---|
| A named library/API/pattern surfaces mid-implementation that cannot be resolved from context in hand | consult (sync) | researcher | consult | finding |
| An independent scoped subtask exists whose footprint does not touch the file(s) currently being edited | assist (sync) | helper | assist | work product + diff |
| `verify` is green and the branch is ready to land | review (async) | reviewer | review | verdict + findings |
| The discussion is silent on a product decision the work needs, and the question passes material/grounded/answerable | advise (async) | advisor | advise | answer, written back to the discussion |
| No trigger matches | — continue implementing — | | | |

**Verify-green is the ONLY trigger for `review`.** A HIGH-risk change
whose `verify` comes back red skips the review entirely — the item stays
with the implementer to keep fixing (tsk-2t9c D16 — found by independent
review of D14: an earlier version of this row's "or touches a HIGH-risk
area" disjunct was never actually built; risk level plays no role in
whether `review` fires).
