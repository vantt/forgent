# Phase 1: rebase onto main refused by the seat's pre-commit hook

Lead report, 2026-12-19 23:05 (Asia/Saigon).

## What ran

- The supervisor mailed that disk was 21.7 GiB free and set phase 1 `ready`; the lead set it `running`.
- One `fix-verify-red` unit in case `wf-run-1797695023619-a4c24974`, `--sync main`, ticket `c-1466-1797696155282`,
  unit `unit-run-1797696157392-9433507f`. It failed after 6 s with `execution-failure:git-error` before the worker
  started: the sync commit (main's 159 commits brought into the branch) was refused by the pre-commit hook:
  "commit refused: the staged rule units could not be checked (no fgos host binary found). A rule unit is never
  committed unchecked: activate a release that carries the context-engine door". The unit summary marks it
  `infrastructure: false` even though no work of the plan was involved.
- The branch is unchanged: `dd8c2eb892` on `261218-2326-fast-p-zbv4rdykvd/plan`, 159 commits behind main, clean.
- The case frame now has 0 mutating dispatches left (3 dispatches, 2 deviations). The lead cannot widen the frame.

## What is left

Rebase onto main, regenerate, `fgos coding verify --base main`, `fgos land 261218-2326-fast-p-zbv4rdykvd/plan`, then
set the plan `done`. Review is done (see `lead-261219-2256-review-and-disk-park.md`); F1 takes default A, as the
supervisor mailed.

## Lifts

Supervisor: make the confined write seat's sync commit find a host binary (or run the hook through the activated
host), and give this case one more mutating dispatch (or open a new case in the same frame) so the sync can run again.
