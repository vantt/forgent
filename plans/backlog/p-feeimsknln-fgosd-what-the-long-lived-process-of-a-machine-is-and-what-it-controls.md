---
id: p-feeimsknln
title: "fgosd: what the long-lived process of a machine is, and what it controls"
status: proposed
area: fgos-gateway
workType: task
source:
  - discussion:ds-dewrrfsb7k
created: 2026-12-24
createdBy: agent:claude-xkmn@fg-server2
---

# Why

ds-64l3h22msc mixes the gateway and cross-machine traffic with the per-machine long-lived process. Its D17 says the OS service manager supervises the children, not a process of fgOS; on 2026-12-22 the owner described fgosd as the process that controls the event bus, gateway, watcher and scheduler. The two do not agree, and the gateway cluster cannot be planned on top of that.

# Done when

A discussion of its own is settled on whether fgosd is a real supervisor process, what it supervises, how it starts the scheduler and watcher, and how it behaves on each OS, and its plan is done.

# Notes

Split agreed by the owner on 2026-12-24. Reopen there: D7, D10, D17, D18, D8, D9 of ds-64l3h22msc (D11 is superseded by ds-5o4n4rmclt D7). The gateway discussion keeps REST and MCP, bus, connector, pairing and once-per-project actions. Absorbs the question of p-kseqejvrjg. Owner priority: P1.
