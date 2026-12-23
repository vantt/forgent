---
id: p-k3wbwxevmc
title: "Trunk red: stop.rs is not rustfmt-clean, so the release format check fails"
status: done
statusC: done
area: session-host
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-ceqq@fg-server
---

# Why

Commit 97dfe3ad0a (2026-12-23 08:15) left the signal_record_group call in apps/fgos/src/wiring/head_session/stop.rs (end_cli, line 127) unformatted on main. rustfmt --edition 2021 --check on the origin/main file reports one diff there. The lead of plan 261222-1138 reports that cargo fmt --all --check is one of the release recipe's checks, so the 10:25 release, which phase 6 of that plan waits for, would fail on it.

# Done when

On main, cargo fmt --all --check exits 0, with only the formatting of apps/fgos/src/wiring/head_session/stop.rs changed and no behaviour change.

# Notes

Coordination event afa323d7c882103b. The same event reports a stale hash for head_session/vectors.rs in packages/git/contracts/mutation-census.v1.json; branch 261222-1138-value-facts-intake-discover/plan regenerates it, so it is not part of this row.
