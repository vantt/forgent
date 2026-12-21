---
id: p-tnzd2tweod
title: fgos coding plan check cannot read a question state from inside a confined head, so no plan with an owner question can pass --as ready there
status: proposed
priority: P1
area: agent-confinement
workType: task
discoveredFrom: p-hfcsr32zyt
mergedInto: p-kit5nmwfch
goal: p-xhbbdcvpct
ceiling: execute
created: 2026-12-19
createdBy: planner:fgos-uibw@fg-server
---

# Why

domains/coding/rust/src/host.rs reads data.question from fgos questions show --json, but inside a confined head the forwarded answer is the bare object {"question":...} with no envelope. On 2026-12-20 plan check --as ready of plans/261220-0011-head-grants-and-confinement-gaps reported "questions show q-...: unknown state null" for five open questions; an answered question would read the same, so the plan could never go ready from a planner head.

# Done when

plan check reads a question state through the same reader inside and outside a head (one shape, or the reader accepts the forwarded shape by contract), with an owning test in domains/coding/rust for the forwarded shape; plan check --as ready from a confined planner names an open question as open and passes an answered one.

# Notes

Found while validating plan 261220-0011-head-grants-and-confinement-gaps; folded into its phase 01.
