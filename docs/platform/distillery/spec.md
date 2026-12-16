---
area: distillery
updated: 2026-12-15
sources: [distillery-state-consumer]
decisions: []
coverage: partial
---

# Distillery — Porting Lifecycle

```txt
Document type: Specification
Audience: Maintainer, implementer, agent
Purpose: Define the stated scope and preserve its source provenance and limits
Design status: Accepted at atomic cutover
Implementation: Carriage only; current implementation truth is not certified
Provenance: docs/specs/distillery.md at 947dc310396071a4d530216d5c06d05993d63bf5
Writer type: Agent draft writer
Canonical: Yes
Canonical for: The document scope stated above; source implementation limits remain explicit
Use this when: Reading or changing the stated scope and its contracts
Do not use this for: Standalone implemented-behavior proof or claims outside the stated scope
Last reviewed: No current review date recorded; retained source dates are historical
Related:
- core/skills/distill/references/porting-lifecycle.md
Supersedes: The mapped source location at atomic cutover
Superseded by: None
```

> Retained source: `docs/specs/distillery.md` at `947dc310396071a4d530216d5c06d05993d63bf5`; source assertions retain their recorded limits.

## Purpose

Distillery is forgent's reference-learning system, run by the distill skill
(`core/skills/distill/`). The platform carries no part of it: the porting
lifecycle, its rules and its record belong to the skill and are specified in
`core/skills/distill/references/porting-lifecycle.md`. This page stays only as
the area's pointer and its decision history.

## Lịch sử quyết định

- 2026-12-15 — porting state goes back to the distill skill (owner, chat;
  plan `plans/261124-1026-harden-next-round` phase 5c, option D). The
  transition table and the record move into the skill's scripts
  (`core/skills/distill/scripts/porting.mjs`); the record is an append-only JSONL file in the
  learning area, and `porting-log.md`'s Status column is rendered from it. The
  platform deletes (e12649b6f1) `src/state/porting.mjs`, `src/state/porting-store.mjs` (last at `340c209289`), the
  `forgent/state/porting-store` package export, the `porting` event-store
  consumer and its contract `porting-event-streams.v1.json`. Events already in
  the `project:porting` stream stay readable through `fgos events export` and
  are taken over once by `core/skills/distill/scripts/migrate-porting-events.mjs`. Why: the
  platform has no append door a skill script could use, and a porting-specific
  door would make fgOS carry one skill's domain (mission boundary). Outside
  projects that imported `forgent/state/porting-store` (forgent-workshop) must
  switch to the skill script.
