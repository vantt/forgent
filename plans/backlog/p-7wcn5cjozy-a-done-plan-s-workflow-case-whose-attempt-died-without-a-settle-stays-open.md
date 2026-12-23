---
id: p-7wcn5cjozy
title: A done plan's workflow case whose attempt died without a settle stays open
status: proposed
area: workflow
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-vm7v@fg-server2
---

# Why

The keeper closes the cases of done plans, but it refuses a case with an attempt that never settled and names it reservation-live on every run, so a dead attempt keeps the case open until someone acts.

# Done when

A case of a done plan whose attempt is proven dead is closed without a person, and a case whose attempt is still live stays open; a test proves both.

# Notes

Refusal: apps/fgos/src/wiring/supervision/tidy.rs and apps/fgos/src/wiring/workflow.rs. The closing report says fgos workflow close by hand closes such a case. Related: p-7pgk2ppji2. Closing report: plans/261223-0703-heads-ask-less-and-the-machine-tidies/reports/lead-261223-2054-heads-ask-less-closing.md.
