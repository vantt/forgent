---
id: p-qq62uoftku
title: A live supervisor that sits idle with queued work is nudged or replaced
status: done
statusC: done
area: session-host
workType: task
created: 2026-12-27
createdBy: agent:claude-onxd@fg-server2
---

# Why

On 2026-12-27 the supervisor session stayed idle from 21:54 the previous day for more than 12 hours with 17 queue rows, one of them supervisor-stuck. supervisor wake only starts a supervisor when none is live, so a lead's coordination-help request was never answered.

# Done when

Queued work older than a bounded age with a live idle supervisor gets that supervisor woken or replaced, without a person.

# Notes

Related goal p-emxdvcabfq. Friction signature live-idle-supervisor-is-never-nudged.
