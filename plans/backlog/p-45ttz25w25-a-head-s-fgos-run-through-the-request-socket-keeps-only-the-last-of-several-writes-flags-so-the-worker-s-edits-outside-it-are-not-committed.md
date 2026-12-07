---
id: p-45ttz25w25
title: A head's `fgos run` through the request socket keeps only the last of several `--writes` flags, so the worker's edits outside it are not committed
status: done
priority: P1
area: run-supervisor
created: 2026-12-05
createdBy: supervisor:fgos-5vfl@fg-server2
---

# Why

On 2026-12-05 the lead of plan 261204-2320 ran phase 8 from its confined seat with two `--writes` flags (.github/workflows/ci.yml and the phase report). The ticket's forwarded argv kept only the last one, so the unit unit-run-1796457467261-fce4e37d committed nothing for ci.yml: the worker left 98 uncommitted lines and the lead had to run a follow-up unit. The host verb accepts repeated `--writes`; the socket forwarder narrows it silently. The same shape was fixed for `supervisor widen --path` (p-3w52u3aw72) and for dropped run flags (p-hrdctochba).

# Done when

A `fgos run ... --writes a --writes b` sent through the head request socket reaches the host run with both paths in the Unit's writes, or the forwarder refuses by name. One owning test sends two `--writes` through the socket and finds both in the bound Unit.

# Notes

Evidence: ticket for unit-run-1796457467261-fce4e37d (.fgos/assignments/unit-run-1796457467261-fce4e37d/), lead screen of head:lead-forgent-261204-2320-stabil-6d61a at 2026-12-05 14:58. Related: p-hrdctochba, p-3w52u3aw72.

Plan 261205-1653 (2026-12-07): landed in 22bc71cffe; apps/fgos/src/routing.rs tests forward repeated --writes, --paths and --test whole.
