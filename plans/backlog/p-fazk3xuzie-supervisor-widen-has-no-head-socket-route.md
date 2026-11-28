---
id: p-fazk3xuzie
title: "`fgos supervisor widen` answers allow for a lead but has no head-socket route, so from a confined lead it fails lock-acquire-unavailable and the supervisor must run it (supervision, priority P2; source: head:supervisor-forgent from plan 261128-2236 closing report, 2026-11-29)"
status: proposed
priority: P2
area: supervision
created: 2026-11-29
---

# Why

The permission table answers `allow` when a lead widens its own plan with `fgos supervisor widen`. But `apps/fgos/src/routing.rs` has no request-socket route for that verb, so a confined lead runs it in place. There it fails `lock-acquire-unavailable` on the read-only merge slot. In plan 261128-2236 (phase 2 and phase 4) the lead had to ask, through q-cphnhgx2sf and a help event, and the supervisor ran the widen instead. Every confined lead that needs a widen waits for a supervisor wake.

# Done when

`fgos supervisor widen`, called by a confined lead on its own plan, goes through the head request socket and lands the widen. A test covers widen from a confined lead.

# Notes

Evidence: `plans/261128-2236-watcher-tick-reads-queue-once/reports/lead-261129-0224-watcher-tick-closing.md`, section "Notes for the platform".
