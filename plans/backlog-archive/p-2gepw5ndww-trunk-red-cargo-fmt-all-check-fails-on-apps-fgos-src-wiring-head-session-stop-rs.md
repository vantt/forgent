---
id: p-2gepw5ndww
title: "Trunk red: cargo fmt --all --check fails on apps/fgos/src/wiring/head_session/stop.rs"
status: done
statusC: done
area: session-host
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-d4jd@fg-server2
---

# Why

Commit 97dfe3ad0a (landed on 2026-12-23 as claude/stop-ends-agent-process) left one call of signal_record_group near line 124 on a single line that rustfmt wraps. Every plan that runs the workspace format check now meets a red it did not cause. The lead of plan 261223-0841-fast-p-4p463ojp5j reported it; rustfmt --check on that file confirms it.

# Done when

cargo fmt --all --check passes on main, and the change contains formatting only.

# Notes

Found through a coordination-help event on 2026-12-23. Running cargo fmt --all fixes it. That land did not go through a plan. The missing check in the land gate is a separate matter: see p-cjwu5qtesl (clippy) and p-ecofaploih (short checks before the heavy gates).
