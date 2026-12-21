---
id: p-6qbzyyvf2m
title: Finish the leftovers of macOS node-suite plan phase 5 (gap row, census, closing report, macOS CI)
status: proposed
priority: P2
area: platform/macos
workType: task
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-12-19
createdBy: supervisor:fgos-mgqy@fg-server2
---

# Why

Plan 261217-2011-macos-node-suite-portable is recorded done and its phases 1-4 reached main through sync merge ad6fed14d1, not through a land, so its phase 5 never ran. Its lead listed four leftovers (help event 2367c4e3609b4702).

# Done when

(1) the event-store gap in test/helpers/macos-gaps.mjs names open row p-zsy3fmbcpd instead of done row p-udfc3pk6f2; (2) the git-one-door census is proven fresh after merge ad6fed14d1; (3) the plan's reports/closing.md and integration evidence are written; (4) acceptance criteria 2 and 7 of that plan are read on macOS CI.

# Notes

The lead's sandbox could not run git-one-door-scan (EROFS on .fgos/runtime/git-addon). Its open workflow case wf-run-1797700232283-71e10ea7 still needs closing from an unconfined session; owner question q-dxlzk4yvbk covers that.
