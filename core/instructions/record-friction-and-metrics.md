---
id: record-friction-and-metrics
kind: procedure
owner: core
scope: repo
mode: append
specificity: 10
title: Record Friction and Metrics
description: Every agent records an obstacle as friction and a named measure through the Observe doors, so a later session has the detail to fix the cause
lifecycle: live
valid_from: 2026-12-10
related:
  - "[[owner-communication]]"
  - "[[writes-to-main]]"
---

# Record Friction and Metrics

Every agent records what slowed it down, whatever its kind: a head, a worker, a plain session. The records are the only
evidence a later session has for fixing the cause, and a problem nobody wrote down is met again by the next agent. The
recording is a side channel: it never stops, delays or changes your work, and a failed recording is not your problem.

**Friction.** When you needed a workaround, a rule or doc was wrong or conflicted, a tool or capability was missing, a verb
was refused, you waited or retried, or the owner's reaction showed a message of yours fell short, record it once, at the
moment it happens:

1. `fgos friction classes`, and reuse a signature that fits.
2. `fgos friction record --subject <kind>:<id> --kind <bug|instability|missing|awkward|doc> --layer <layer>
   --error-class <signature> --disposition <advisory|blocked|parked|halted> --producer <your role>
   --ref <kind>:<id> --detail-stdin`. `--subject` is required: the thing the obstacle is about (for example
   `plan:<dir>`, `run:<id>`, `session:<id>`); `--ref` names the plan, phase, run or backlog row you serve and repeats.
   The host names any value it refuses.
3. Put in `--detail` what a stranger needs: what you were doing, the exact command and the refusal code or error line,
   what you did instead, and what would have saved the time. Redact secrets, names and the owner's own words: a
   project may track friction records in git. Private text goes through `--private-detail` (see the fragment below).

A worker that cannot run the command lists the same facts under `frictions` in its result claim (at most five). If
neither works, write them in your own report so they are not lost. Never retry in a loop and never record the same
obstacle twice. The full rules: `core/skills/_shared/friction-capture.md`.

**Metrics.** When your task or skill names a measure (a scope check, a plan defect, a coordination step), write it
through the one door, `fgos metrics record --json -`, with the kind and subject the skill gives. Do not invent a kind: an
undeclared kind answers `unmeasured`, which is a fact about the declaration, not a failure of yours.

**Read before you start.** `fgos friction rank --limit 10` shows the obstacles already seen most; if one is yours, add
your detail to its signature instead of coining a new one.
