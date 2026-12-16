---
id: p-drdv6kh4m4
title: Close the finished source rows with backlog set once the release carrying the plan-closed condition is activated
status: wontfix
statusC: dropped
priority: P1
area: supervision
workType: task
discoveredFrom: p-5lz7q2w5ub
created: 2026-12-15
createdBy: lead:fgos-edfl@fg-server2
---

# Why

Plan 261215-2006-plan-close-brings-source-rows-to-done landed as d30d6d36de. Its criterion 9 can be proven only on an activated release: the release active at its close has no way from backlog to done, so the finished rows still read backlog.

# Done when

On an activated release that contains d30d6d36de, fgos backlog show reads done for p-35tyozig4z, p-ul4fzg7m7f, p-w5meuxhkgy and then p-5lz7q2w5ub.

# Notes

Owner: supervisor. The exact call per row is in plans/261215-2006-plan-close-brings-source-rows-to-done/reports/rows-under-done-plans.md, section Close after activation.
