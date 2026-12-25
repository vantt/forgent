---
id: p-feeimsknln
title: "fgosd: what the long-lived process of a machine is, and what it controls"
status: done
statusC: done
area: fgos-gateway
workType: task
source:
  - discussion:ds-dewrrfsb7k
created: 2026-12-24
createdBy: agent:claude-xkmn@fg-server2
---

# Why

ds-64l3h22msc mixes the gateway and cross-machine traffic with the per-machine long-lived process. One of its decisions says the OS service manager supervises the children, not a process of fgOS; on 2026-12-22 the owner described fgosd as the process that controls the event bus, gateway, watcher and scheduler. The two do not agree, and the gateway cluster cannot be planned on top of that.

# Done when

A discussion of its own is settled on whether fgosd is a real supervisor process, what it supervises, how it starts the scheduler and watcher, and how it behaves on each OS, and its plan is done.

# Notes

Split agreed by the owner on 2026-12-24. Reopen there these decisions of ds-64l3h22msc: one machine daemon that supervises its child processes; the children are gateway, bus and connector; the OS service manager supervises the children instead; the OS keep-alive recipe for each child; one door that writes every OS timer and service unit; the names `fgosd` and `fgos daemon start|stop|status`. (Its decision of one OS timer per job is superseded by ds-5o4n4rmclt: one pulse unit per project runs the scheduler.) The gateway discussion keeps REST and MCP, bus, connector, pairing and once-per-project actions. Absorbs the question of p-kseqejvrjg. Owner priority: P1.
