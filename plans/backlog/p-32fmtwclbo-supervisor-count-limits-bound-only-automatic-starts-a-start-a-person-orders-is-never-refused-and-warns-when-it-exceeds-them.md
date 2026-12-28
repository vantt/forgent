---
id: p-32fmtwclbo
title: supervisor count limits bound only automatic starts; a start a person orders is never refused and warns when it exceeds them
status: proposed
area: supervision
workType: task
created: 2026-12-28
createdBy: secretary:fgos-joj2@fg-server2
---

# Why

Owner direction 2026-12-28: numbers such as supervisor.maxLeads, supervisor.maxDiscoveries and supervisor.fastLaneLeads are limits on what the machinery starts by itself. A start a person orders must not be limited by them; exceeding a limit must produce a warning instead.

# Done when

1. Every door that reads one of these limits is listed, each marked automatic or person-ordered. 2. A person-ordered start over a limit runs and prints a warning naming the config key, its value and the current count. 3. An automatic start still holds at the limit, with its existing hold code. 4. One test per behaviour; the config @fgos:doc text of each key says it bounds automatic starts only.

# Notes

Assumptions to confirm: an owner order carried out by the secretary counts as person-ordered; resource safety floors (disk, capacity pool) are not covered and keep refusing. Seen in source, not exercised: the maxDiscoveries, lead and planner caps at apps/fgos/src/wiring/supervision.rs near line 5097 sit in the keeper path; whether a hand-typed session start or the admission doors also cap or warn is unchecked. Related but separate: a confined head cannot forward workflow start --item (friction rnd:d7b7a7ad77b5ae7e54dfc24248d69d26).
