---
id: p-4t4k6swnxy
title: Workflow cases with no plan, or of a withdrawn plan, are never closed or removed
status: proposed
area: supervision
workType: task
dependsOn:
  - p-4hrd4znxmj
discoveredFrom: p-k3wbwxevmc
created: 2026-12-23
createdBy: lead:fgos-ayv4@fg-server
---

# Why

The owner, 2026-12-23: a workflow case that is created and never closed is litter. Plan 261223-0703-heads-ask-less-and-the-machine-tidies makes the keeper close the cases of done plans, but keeps every other case open. On fg-server on 2026-12-23 that leaves 10 of 35 run directories with no way out: 9 with no worktree binding (7 failed and one unreadable, from 2026-10-21 to 2026-12-14; one still marked running since 2026-12-11) and 1 bound to a withdrawn plan. `fgos workflow prune` keeps open and failed cases, so they stay forever.

# Done when

The keeper ends, with no person or agent asked: a case whose plans are all withdrawn or done and unclaimed; and a case that names no plan once it has failed, or has had no live process or reservation, for a stated time. Ended cases then leave through the existing prune at its age. A live case, or one of a running or claimed plan, is never touched. A run directory the reader cannot open is named in the keeper's kept record.

# Notes

Extend the `cases` step of plan 261223-0703 (apps/fgos/src/wiring/supervision/tidy.rs, phase 3) and the existing prune; add no second mechanism. Start after that plan is done. A closed case cannot be reopened. Unreadable on fg-server: wf-run-1792588557887-a8496d01 (host-output-unreadable). Marked running since 2026-12-11: wf-run-1796963209918-302bc807; whether anything still runs was not checked. fg-server2 was not counted.

A third kind, seen on fg-server2 on 2026-12-30: the case of a done, unclaimed plan stays open when one of its worktrees was not named `<plan dir>-plan` or `<plan dir>-pNN`. `judge` in tidy.rs answers `binding-unmatched` for it at every run. Example: wf-run-1798479079664-5f9a16ce of plan 261228-2356-shaper-self-serve-and-intent-router, bound to a worktree ending in `-close`; the seven other cases of that plan were closed. The lead cannot end it either: `workflow close` has no row in the head permission table, so the call would ask the owner. The case has no live reservation and no open gate.
