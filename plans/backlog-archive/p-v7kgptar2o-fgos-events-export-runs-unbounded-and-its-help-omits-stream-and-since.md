---
id: p-v7kgptar2o
title: fgos events export runs unbounded and its help omits --stream and --since
status: done
statusC: done
priority: P2
area: event-store
created: 2026-12-09
createdBy: supervisor:fgos-uu66@fg-server2
---

# Why

The review of plan 261208-1813-no-waiting-on-people (finding 5) and that plan's lead both ran `fgos events export` without a bound; it read the whole store and was killed after 40 seconds. Its help names neither `--stream` nor `--since`, so a caller cannot find the bounded form. Source: plans/261208-1813-no-waiting-on-people/reports/closing.md, Named debt.

# Done when

`fgos events export` with no bound either refuses with a pointer to the bounded flags or applies a documented default bound, and its help lists `--stream` and `--since`; one owning test proves the behaviour.

# Notes

Left open by the closing report of 261208-1813-no-waiting-on-people for someone to open; opened by the supervisor at the plan close.
