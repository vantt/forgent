---
id: p-qagw7ipkyh
title: "fleet-coordination: ask another of the owner's machines to change its configuration"
status: proposed
area: fleet-coordination
workType: task
created: 2027-01-02
createdBy: agent:claude-nq7s@fg-server2
---

# Why

While building fleet-coordination the owner saw the need to ask for a configuration update on another machine. The approved design says configuration and permissions never change over the bus.

# Done when

A request naming the keys and wanted values reaches the other machine, a person or a role allowed there decides, and the outcome can be read back; the request itself writes nothing.

# Notes

Needs a discussion first, because it touches a trust boundary. The switch that turns remote commands on, permissions and grants must never be changeable from another machine.
