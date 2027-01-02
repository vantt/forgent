---
id: p-qqwerhdjxh
title: "Trunk red: the message-bus CI workflow still tests crate fgos-message-bus-link, which was renamed fgos-machine-link"
status: proposed
area: message-bus
workType: task
created: 2026-12-29
createdBy: supervisor:fgos-5kjt@fg-server
---

# Why

Commit 9fbef66764 split the link between machines out of message-bus into packages/machine-link (crate fgos-machine-link). .github/workflows/message-bus.yml:56 still runs `cargo test --locked -p fgos-message-bus-link`, a package that no longer exists in the workspace, so the workflow is red on main and on every branch, and a real message-bus regression would be hidden behind it.

# Done when

The message-bus workflow tests the crate by its current name, no tracked workflow names fgos-message-bus-link, and the workflow is green on main or any remaining red is named with its own cause.

# Notes

Found by head:shaper-ds-manamp7ukt on 2026-12-29 while reviewing another branch; its own `fgos backlog add` answered verb-timeout twice under load average 46, so the supervisor opened this row (event 6c6690c383a46553). The stale name was confirmed at HEAD 7ba91c6edb; the CI run itself was read by the shaper, not by the supervisor.
