---
id: p-67eeysqi6h
title: The project scout-block hook stops agents from running a host build (cargo build, target/debug/fgos) and only the owner can change its ignore list
status: proposed
priority: P2
area: unplaced
workType: task
goal: p-xhbbdcvpct
ceiling: execute
created: 2026-12-11
createdBy: agent:claude-v5dw@fg-server2
---

# Why

The project hook .claude/hooks/scout-block.cjs blocks any shell command containing words like build or target, for example cargo build -p fgos and target/debug/fgos. Only the owner can change .claude/.ckignore, so agents that must run a host build are stopped and cannot proceed without the owner.

# Done when

fgOS-run agent sessions can run cargo build and cargo test, or the hook allows them.

# Notes

Related open row p-ftn2uvbz6i (the same hook refusing the word target). Found 2026-12-11.
