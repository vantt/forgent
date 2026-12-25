---
id: ds-mcynuqd6k2
title: "Discovery: Decide whether the five reserved words (event, state, store, signal, run) become a live naming rule"
status: open
source:
  - p-retotwhoq4
created: 2026-12-25
case: wf-run-1798158467043-1e1906a3
---

# Discovery: Decide whether the five reserved words (event, state, store, signal, run) become a live naming rule

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The rule exists only in the archived carriage. No live spec or check for it was found, and it cannot simply be revived as written because live component names already use some of the words. No decision found retires or keeps it.

**Open: the missing point**

> Owner direction: retire the ban on using event, state, store, signal and run to name other things, or keep it (possibly narrowed). If kept: which spec owns it, where the glossary of the five meanings lives, and which check enforces it, including how existing names are treated. Suggested starting point for shaping, not decided here: retire the blanket naming ban and keep any still-useful meanings as definitions in their owning specs, since a ban as written collides with existing names. CAS-D26 (6) already sends the data/physics content to platform-foundations, next to L1 and L3, but does not say whether the naming ban goes with it.

**Evidence**

> docs/platform/system-architecture/history/architecture-map-carriage.md:232 - the five words are declared reserved, each with one meaning (table at lines 235-241), and must not name anything else
> docs/platform/system-architecture/history/architecture-map-carriage.md:457 - rule 9.2 forbids naming modules, variables or other concepts with the five words
> docs/platform/system-architecture/history/architecture-map-carriage.md:11 - the carriage is 'Canonical for: Nothing'
> docs/platform/system-architecture/history/architecture-map-carriage.md:459 - the neighbouring map-enforcement rule covers import direction and component rows (lines 459-468), not the reserved words
> plans/261219-2306-component-authority-small-fixes/reports/phase-04-live-facts.md - row 2: no live spec holds the rule; a search of test/, scripts/, .githooks and platform-foundations.md for 'reserved word' / 'từ dành' found nothing
> docs/platform/architecture-map.md:36 - the live map still lists a data/physics view of store, event, state, signal, run, without meanings or a naming rule
> docs/platform/event-store/spec.md:49 - the event versus signal distinction is now live, so only part of the meaning table has an owner
> packages/ - component directories event-store, work-state, run-result and run-supervisor already use the words in names
> plans/discussions/ds-zfqskcns7j-component-authority-scope-and-levels/DISCUSSION.md:140 - CAS-D26 (6) moves the data/physics content to platform-foundations; (7) retires only the six authority roles

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Decide whether the five reserved words (event, state, store, signal, run) become a live naming rule
> 
> 
> # Why
> 
> Phase 04 of plan 261219-2306 moved the architecture map to history. Its rule 2 reserved five words for one meaning each, but the meaning table lives nowhere live and no check enforces the rule. A naming law needs owner direction on owner, glossary home and enforcement.
> 
> # Done when
> 
> Owner either retires the rule or names its owning spec, the glossary of the five meanings and the check that enforces it; the outcome is written in that spec.
> 
> # Notes
> 
> Source: plans/261219-2306-component-authority-small-fixes/reports/phase-04-live-facts.md row 2. Carriage: docs/platform/system-architecture/history/architecture-map-carriage.md rule 9.2.

**Open point**

> Owner direction: retire the ban on using event, state, store, signal and run to name other things, or keep it (possibly narrowed). If kept: which spec owns it, where the glossary of the five meanings lives, and which check enforces it, including how existing names are treated. Suggested starting point for shaping, not decided here: retire the blanket naming ban and keep any still-useful meanings as definitions in their owning specs, since a ban as written collides with existing names. CAS-D26 (6) already sends the data/physics content to platform-foundations, next to L1 and L3, but does not say whether the naming ban goes with it.

Source: p-retotwhoq4
