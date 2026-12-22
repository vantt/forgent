---
id: p-jvflme4ote
title: "Windows: give the private config files an explicit access list instead of the inherited one"
status: proposed
priority: P3
area: config
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

Config runs on Windows since plan 261220-1626 phase 1, but Windows has no mode bits: the no-follow door reports the private mode (0600 files, 0700 directories) and sets none, so ~/.fgos/config.yaml, private/accounts.yaml and private/gateway-token are protected only by the access list their directory inherits from the user profile (the user, administrators and the system). Spec docs/platform/config/spec.md section 15 and gate G4 name this; nothing enforces or checks the rule the way mode 0600 does on Unix.

# Done when

A file or directory the Config door creates under ~/.fgos/private on Windows carries an explicit access list naming the owner only (plus the system), the door re-reads it and reports a wider one as the same finding a wide mode is on Unix (config-global-permissions), a fix narrows it, and the spec's G4 row drops the residual.

# Notes

Durable File's Windows door is packages/durable-file/rust/src/beneath_windows.rs (mode and set_mode are the places to implement it with SetSecurityInfo or an inherited-protected DACL). The doctor row is config-global-permissions (packages/config/rust/src/doctor.rs, machine.rs sweep). Related: plan 261220-1626-windows-ci-green phase 1 report.
