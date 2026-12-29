---
id: p-jgskfk2czl
title: A ledger may keep only a recent window of its history in git
status: done
statusC: done
area: store
workType: task
created: 2026-12-29
createdBy: agent:claude-nq7s@fg-server2
---

# Why

Git held every event of every ledger for ever, so a high-volume ledger could only grow. Plan 261228-2010-store-window-ledger delivered window ledgers (landed 16c8697cf9) without a backlog row.

# Done when

The window ledger form is on main; three clones converge after deletions; a rollback to the release before 16c8697cf9 loses nothing and its shared event ref gains no window event.

# Notes

No ledger declares git-window yet; declaring one belongs to plan 261226-1826-allocator-ledger-and-board.
