---
id: p-stne6udwdg
title: The stage and upgrade commands of the local release steps point at a fixed release path even when the cache build directory is used
status: proposed
priority: P3
area: documentation
workType: task
created: 2026-12-20
createdBy: agent:claude-wzg5@fg-server
---

# Why

Step 3 of the local release steps runs the fgctl binary from the repository's default release folder, but this machine's disk policy builds into a cache folder named by the CARGO_TARGET_DIR variable, so the binary is not at that path and the command fails with no such file.

# Done when

Step 3 uses the CARGO_TARGET_DIR release folder when that variable is set (one clause), and nothing else in the page changes.

# Notes

One-hunk docs row; live proof of fast-lane-hardening criterion 7 (p-blfp65bwfp), fourth try.
