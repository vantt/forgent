---
id: p-ylxxt3ehx3
title: A claim hinted to a machine counts a free lead slot there, not only that machine's presence being fresh
status: done
statusC: done
area: supervision
workType: task
ceiling: execute
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

Plan 261221-1051-host-aware-claims acceptance criterion 9 asks the hint to leave a claim to a preferred machine that is fresh and has a free lead slot. The delivered hint checks freshness only, because a machine's presence record carries no slot count. Owner answered A on 2026-12-21: keep freshness-only and record the slot half as named debt.

# Done when

The machine presence record carries its free lead-slot count, and a hinted claim is taken by another machine when the preferred machine is fresh but has no free slot; one owning test covers it; the live run of the two-machine proof (p-6xmkj55ktp) reads the effect.

# Notes

Effect today: a fresh but busy preferred machine keeps a hinted claim waiting while another machine is idle; nothing is lost, and the claim is taken after T seconds of silence. Option B was to publish the free lead-slot count in the signed presence record.
