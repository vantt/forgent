---
id: p-mi3rofswm7
title: "The Iron Law acknowledgement is a flag the caller types for itself: replace it by evidence the diff carries, or drop the refusal"
status: done
statusC: done
priority: P1
area: human-gate
workType: task
parent: p-nbgjswut6j
created: 2026-12-18
createdBy: agent:claude-c4po@fg-server
---

# Why

Owner statement 2026-12-18: the old Iron Law acknowledgement judged by keywords, asked all the time and meant nothing; bringing the same shape back moves the jam elsewhere. Read on main today: risk::iron_law(risk, level, acknowledged) in packages/human-gate/rust/src/risk.rs reads the caller's word first, then ironLaw.level (standard value ask). A diff touching a path of an ironLaw: true class (this repository: packages/execution/**, apps/fgos/src/main.rs, apps/fgos/src/wiring/backlog_door.rs, work-item transition and stage, workflow classify and catalog, distribution bin_cache) is refused with iron-law-unacknowledged unless fgos land is run with --acknowledge-iron-law, and the refusal text tells the agent to re-run with it (apps/fgos/src/wiring/human_gate.rs ~856). The keywords are gone (D-ADR0091 (the Iron Law no longer judges by keywords)) but the flag is still a bare assertion: nothing checks that a failing test preceded the change, so an agent passes it every time and the Iron Law protects nothing while still costing a refused land and a retry. The class is also the broadest in this repository (every execution crate), so most lands of that area meet it.

# Done when

The Iron Law either decides from facts the diff carries, deterministically, or no longer refuses. Candidates to weigh, not a decision: (a) the diff changes a test file that covers a touched path, or a recorded red-then-green proof exists for the plan phase; (b) a change that only moves code with its body unchanged and its test moved is covered; (c) the Iron Law becomes one case of the gate case table (p-i3g5mef3w7) with an effect and a weight, so it is not a second gate on the same class. A bare caller flag no longer clears it. The share of lands that meet the Iron Law and the share it refused are measured before and after, on the next 80 commits.

# Notes

Do not reintroduce a rubber stamp: whatever replaces the flag must be checkable by the machine. Measure first how often it fires and how often the evidence it names was really missing (the old figure was 83.6 percent false trigger, tsk-224 era, a different mechanism). Owner decision needed before ready (it is a trust-boundary change). Near: plan 261218-1049-merge-consent-plan-footprint treats the Iron Law as out of scope; read its non-goals; and 261218-0042-authority-violations-to-zero, whose land meets this refusal on the execution crates.
