---
id: p-wffrf4225r
title: Config-reading tests fail in a linked worktree because it carries no .fgos/config.yaml
status: done
statusC: done
priority: P3
area: coding
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-20
createdBy: agent:claude-oc4v@fg-server2
---

# Why

Linked worktrees never carry .fgos/, per D-ADR0020 (block .fgos/ from worker worktrees), yet some tests read the project config from the repository root they run in. In a worktree readProjectConfig answers {} for the absent file, so test/config/verify-regenerate-formats-rust.test.mjs dies with 'Cannot destructure property regenerate of config.verify', and the @fgos:doc config-render check fails too. fgos coding verify run in a fresh worktree therefore shows red that main does not (seen 2026-12-20 on a host-resolver fix). A lead's own verify and the closing gate carry the same false red.

# Done when

fgos coding verify in a fresh linked worktree shows no config-read failure that main does not show: the tests read the project config from the main checkout, or skip with a stated reason when it is absent.

# Notes

Found while landing the host-resolver fix. Related: the projection test that is red on main because .claude/settings.json is dirty is a different cause.
