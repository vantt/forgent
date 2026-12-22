---
id: p-azkm4l6neu
title: Run test/config/committed-config-render.test.mjs through npm test after the wake-measure window, for the config doc-line change of plan 261222-1215
status: proposed
area: config
workType: task
notBefore: 2026-12-23T04:00:00Z
waitingOn: owner:secretary
created: 2026-12-22
createdBy: agent:claude-wzg5@fg-server
---

# Why

That plan changed three config doc lines and left two out of .fgos/config.yaml; the proof was the tree-host fgos config check, not the repo test itself, because node --test alone has no native addon (a release ships none; npm test stages a dev host and addon). The build is heavy and the owner asked to run it after the 24-hour wake-measure window so it does not skew the tick counts.

# Done when

npm test -- test/config/committed-config-render.test.mjs, run in a worktree of origin/main with its own CARGO_TARGET_DIR, passes (or its failure is named and fixed); the result is recorded in plans/261222-1215-config-doc-lines-say-the-keeper-acts/reports/.

# Notes

Not before 2026-12-23T04:00Z (window closes 03:25Z, row p-br2dm27rgg). Owner order 2026-12-22.
