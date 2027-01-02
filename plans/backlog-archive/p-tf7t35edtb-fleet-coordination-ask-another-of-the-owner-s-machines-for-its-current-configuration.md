---
id: p-tf7t35edtb
title: "fleet-coordination: ask another of the owner's machines for its current configuration"
status: done
statusC: done
area: fleet-coordination
workType: task
created: 2027-01-02
createdBy: agent:claude-nq7s@fg-server2
---

# Why

While building fleet-coordination the owner saw that telling what release a machine runs is not enough: one also needs to read how that machine is configured. The approved query list has no such operation.

# Done when

A listed query answers the machine's effective configuration for an allow-listed set of keys, with no secret and no path, and an unreadable value is unknown.

# Notes

Read only. Widens the closed query list approved with plan 261229-1210-fleet-coordination, so it needs the owner's approval of the list change. The owner of each key declares what may be shown.
