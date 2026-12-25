---
area: distillery
updated: 2026-12-25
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
- docs/platform/event-store/spec.md
Supersedes: The mapped source location at atomic cutover
Superseded by: None
```

> Retained source: `docs/specs/distillery.md` at `947dc310396071a4d530216d5c06d05993d63bf5`; source assertions retain their recorded limits.

## Purpose

Distillery is forgent's reference-learning area (`docs/distillery/`). The
platform carries no part of it and no longer ships the skill that runs it: the
`distill` skill is served by skillstation (skill id `distill-repo`) and used by
every project the same way. The area's data is project content: `distill.yaml`
(goal, domains, sources) and `lessons/<domain>.yaml`, written and validated by
the skill's own script. This page stays only as the area's pointer and its
decision history.

## Lịch sử quyết định

- 2026-12-15 — porting state goes back to the distill skill (owner, chat;
  plan `plans/261124-1026-harden-next-round` phase 5c, option D). The
  transition table and the record move into the skill's scripts
  (the skill's porting.mjs (deleted 2026-12-25)); the record is an append-only JSONL file in the
  learning area, and `porting-log.md`'s Status column is rendered from it. The
  platform deletes (e12649b6f1) `src/state/porting.mjs`, `src/state/porting-store.mjs` (last at `340c209289`), the
  `forgent/state/porting-store` package export, the `porting` event-store
  consumer and its contract `porting-event-streams.v1.json`. Events already in
  the `project:porting` stream stay readable through `fgos events export` and
  are taken over once by the skill's migrate-porting-events.mjs (deleted 2026-12-25). Why: the
  platform has no append door a skill script could use, and a porting-specific
  door would make fgOS carry one skill's domain (mission boundary). Outside
  projects that imported `forgent/state/porting-store` (forgent-workshop) must
  switch to the skill script.

- 2026-12-25 — the distill skill leaves forgent for skillstation (owner, chat).
  forgent's copy (core/skills/distill (deleted), version 0.1) and the fgOS-side
  couplings are deleted: the `distill` task-spec, its entry in the
  placeholder agent's skills, and the skill's tests. The learning area is
  converted to the 0.3 layout (`distill.yaml` plus `lessons/<domain>.yaml`; 724
  lessons, 16 sources). The porting append-only record is not carried over: a
  lesson's decision lives on the lesson and Git is its history, so the
  one-time takeover of `project:porting` events by
  `migrate-porting-events.mjs` ends with that script, and the Event Store's
  legacy porting reads and the `porting-events` lock row are retired with it
  (see the event-store spec's decision history). Why: the skill serves every
  project, not fgOS alone (mission boundary, D-ADR0035 (fgOS serves other projects and business workflows, it does not develop itself by default)), and one skill with
  one data layout replaces two that had drifted apart.
