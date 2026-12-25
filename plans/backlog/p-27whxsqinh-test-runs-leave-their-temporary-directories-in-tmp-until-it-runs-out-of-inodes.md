---
id: p-27whxsqinh
title: Test runs leave their temporary directories in /tmp until it runs out of inodes
status: proposed
area: verification
workType: task
created: 2026-12-24
createdBy: agent:claude-z3j3@fg-server2
---

# Why

On 2026-12-24 /tmp reached 100 percent of its inodes: about 34500 fgos-* test directories older than three hours.

# Done when

A finished or killed test run leaves no temporary directory behind, or one mechanism removes the old ones by itself.

# Notes

Removed by hand by the owner.
