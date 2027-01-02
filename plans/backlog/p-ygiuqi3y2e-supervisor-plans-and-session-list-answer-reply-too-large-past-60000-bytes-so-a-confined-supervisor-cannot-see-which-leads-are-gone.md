---
id: p-ygiuqi3y2e
title: supervisor plans and session list answer reply-too-large past 60000 bytes, so a confined supervisor cannot see which leads are gone
status: proposed
area: supervisor
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-qqw3@fg-server2
---

# Why

On 2026-12-23 on fg-server2 a supervisor wake got reply-too-large from `fgos supervisor plans` (60400 bytes) and `fgos session list` (60420 bytes). The skill requires both on every wake to find a running plan whose lead is gone. The view only grows, so every later confined wake is blind the same way.

# Done when

From inside a confined supervisor, both verbs answer with the project at its present size and at twice that size, and no plan or session is dropped silently: a shortened answer says how many are left out and how to read them.

# Notes

Same limit as done row p-zhytdzq7x6, which fixed only `supervisor queue` (it answers a `more` count). Workaround used: list status: running plans from the trunk, then `fgos backlog show` and `fgos identity resolve` for each.

Seen again 2026-12-29 on fg-server2: `fgos supervisor plans --json` answered 75684 bytes to a supervisor wake; the coach measured `fgos session list --json` at 81879 the same night (plans/reports/coach-261229-0023-portfolio-read-refused-and-owner-ids-unexplained.md Problem 1, 80 unsettled friction records). Plan this together with p-3zmm5jihmg, the same limit on the same view.

Seen again 2027-01-02 on fg-server: `fgos supervisor plans --json` and the plain form were both refused to a supervisor wake at 81598 bytes (75684 on 2026-12-29). `fgos session list` still answered. Workaround used: the non-open rows of `fgos supervisor board`, then `fgos backlog show plan:<dir>` for each.
