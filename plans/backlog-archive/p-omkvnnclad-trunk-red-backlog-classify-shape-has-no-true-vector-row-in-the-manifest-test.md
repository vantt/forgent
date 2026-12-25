---
id: p-omkvnnclad
title: "Trunk red: backlog classify shape has no true vector row in the manifest test"
status: done
statusC: done
area: work-item
workType: task
created: 2026-12-21
createdBy: supervisor:fgos-5ebo@fg-server2
---

# Why

Release run c-2604208-1797863096418 failed checks-failed on test/cli/fgos-manifest.test.mjs 'every shape list has vector rows on its true and its false side': backlog mutates_store shape "classify" has no true row. The classify verb landed with one-value-order phase 07 (8ac8d89a6e) without a true-side vector row, so every release is held.

# Done when

The manifest test passes on main with a true-side vector row for the backlog classify shape, and fgos release run gets past its checks.

# Notes

Owner: plan 261220-2125-one-value-order (phase 07). Raised as coordination-help 2b6d201c902a9865 by head:supervisor-forgent. Log: .fgos/runtime/head-tickets/supervisor-forgent/c-2604208-1797863096418.log
