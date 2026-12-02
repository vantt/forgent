---
id: p-lbjm77jek7
title: "Session-host: take the head launch steps and the grant table apart"
status: proposed
priority: P3
area: session-host
created: 2026-12-02
createdBy: lead:fgos-3mwn@fg-server2
---

# Why

head-grants.mjs is imported by lower code yet reads files, and head-start, head-list, head-request and head-stop launch sessions from a component ranked below the launcher ring, so session-host needs held values and ring exceptions (q-rvwbfgqkyh A).

# Done when

head-grants.mjs needs no held hexagon value and the four head-*.mjs files need no ring launcher exception in components.yaml.

# Notes

Listed under session-host in the layerings plan's measure-layerings-after report.
