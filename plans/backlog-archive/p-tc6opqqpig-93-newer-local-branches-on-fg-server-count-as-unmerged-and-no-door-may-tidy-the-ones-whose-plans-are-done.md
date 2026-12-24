---
id: p-tc6opqqpig
title: 93 newer local branches on fg-server count as unmerged and no door may tidy the ones whose plans are done
status: wontfix
statusC: dropped
area: git
workType: task
created: 2026-12-23
createdBy: shaper:fgos-iff7@fg-server2
---

# Why

On 2026-12-24 `git branch --no-merged main` on fg-server lists 134 local branches. 41 are the rest of the 2026-11-21 review (row p-ze62ygxmgw). The other 93 came after it, most of them phase branches of finished plans. 10 of the 93 hold no patch that main lacks (`git cherry`); the rest were probably rebased, squashed or replaced, which was not checked. The keeper deletes only a branch whose tip is an ancestor of main, so a branch landed by rebase or squash stays forever, and discussion ds-5o4n4rmclt D4 settles that unmerged branches are only reported. The pile grows and hides a branch that really holds unlanded work.

# Done when

Every unmerged local branch older than cleanup.ttlDays with no running plan, open discussion or claim has a verdict with evidence (on main, superseded, work to land, keep). Work to land has a row. The owner has approved deletion by group, and each deleted tip stays reachable from a pushed archive tag. The branches of running work are untouched.

# Notes

Counted on fg-server only; other machines have their own local branches. Method and table shape: plans/reports/review-261121-1011-unmerged-branch-verdicts.md. Related: p-6neal7kqei (cleanup findings that nobody may act on), p-iifb3fv5p3 (detector offers branches in use).
