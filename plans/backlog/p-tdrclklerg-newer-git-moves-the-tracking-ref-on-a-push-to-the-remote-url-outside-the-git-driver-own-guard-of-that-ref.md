---
id: p-tdrclklerg
title: Newer git moves the tracking ref on a push to the remote URL, outside the git driver own guard of that ref
status: proposed
area: git
workType: task
created: 2026-12-26
createdBy: agent:claude-z3j3@fg-server2
---

# Why

git 2.56.1 updates refs/remotes on such a push and git 2.53 does not. Code that handles tracking refs with its own compare and swap may assume the older behaviour.

# Done when

Every place that relies on a tracking ref lagging or being written only by the driver is checked against git 2.56, and fixed or cleared.

# Notes

The land tests pass on both versions after one test stopped assuming the lag. The other places have not been checked.
