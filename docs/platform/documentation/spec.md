# Documentation Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent, documentation agent
Purpose: Map the Knowledge and Documentation Engine (horizon H2): which subcomponent owns which part of writing, locating, admitting and checking maintained documentation, how a write flows through them, and in which order they are built
Design status: Draft. On 2026-11-12 the owner split the area into subcomponents; this spec became the map and its detailed sections moved to the subcomponent specs. Not signed.
Implementation: doc-checks is built (2026-11-22, see its section 12); build step 1, locate through pkm, is built (landed 2026-11-24, see document identity section 14); build step 2, the core write door with exact mentions in locate, is built (see write-door section 12 and document identity section 14); the other new subcomponents follow their own specs; the registry, Convention placement rules, `fgos doc check` (which replaced the script doc-health on 2026-12-29) and the decision index they extend are implemented
Canonical: No (becomes canonical when signed)
Provenance: First committed 2026-11-06 by the DOCOS lead from the H2 scout report plans/reports/scout-261106-1430-docos-h2-knowledge-documentation-engine-facts.md and the proposal docs/platform/proposals/documentation-system-unification.md; reduced to a map on 2026-11-12
Writer type: Agent draft writer
Canonical for: Nothing yet; once signed, the documentation area's subcomponent map, the end-to-end write flow, the build order and the area-wide rules
Use this when: Finding which documentation subcomponent owns a question, or reviewing the order H2 is built in
Do not use this for: The detail of any subcomponent; follow the map. Until signed, governance.md, the Convention spec and the knowledge-registry contract hold the current rules
Last reviewed: 2026-11-24
Related:
- docs/platform/proposals/documentation-system-unification.md
- docs/platform/documentation/subcomponents/document-identity/spec.md
- docs/platform/documentation/subcomponents/doc-checks/spec.md
- docs/platform/documentation/subcomponents/admission/spec.md
- docs/platform/documentation/subcomponents/doc-writer-door/spec.md
- docs/platform/governance.md
- docs/platform/convention/spec.md
- docs/platform/work-state/contracts/knowledge-registry.md
- docs/platform/intent-preservation-ledger.md
- plans/reports/council-261106-2216-docos-h2-document-identity-architecture-panel-outcome.md
```

Read with: [proposal](../proposals/documentation-system-unification.md) (objectives A1–A6 and B1–B6, sections 0.2, 0.3, 9.2 and 10), [governance](../governance.md), [Convention spec](../convention/spec.md), [knowledge-registry contract](../work-state/contracts/knowledge-registry.md), [intent ledger](../intent-preservation-ledger.md), [panel outcome](../../../plans/reports/council-261106-2216-docos-h2-document-identity-architecture-panel-outcome.md).

## 1. Current Summary

H1 is closed: platform documentation lives under `docs/platform/`, Convention blocks wrong placements, and the documentation check (then the script doc-health, now `fgos doc check`) checks links, the metadata header and dead backticked paths.

H2, the Knowledge and Documentation Engine, makes documentation grow by improving what exists instead of by copies. It is not one big component. It is four subcomponents, each with its own spec, plus one planned, built on the doors that already run (the knowledge registry, Convention, `fgos doc check`, `state.decisions`). This spec is their map: who owns what, how a write passes through them, and the build order.

## 2. The Subcomponents

| Subcomponent | Owns | Spec | Status |
|---|---|---|---|
| Document identity | the four stops, claim units, the axes in three tiers, locate before write through pkm with OHS, self-improvement | [document-identity](subcomponents/document-identity/spec.md) | signed 2026-11-12 |
| doc-checks | the one check command, its body rules, the commit gate, where registry lints run | [doc-checks](subcomponents/doc-checks/spec.md) | signed 2026-11-12 |
| Admission | which effects open or move authority, the independent reviewer, the frame, the owner's batch, the admission record | [admission](subcomponents/admission/spec.md) | signed 2026-11-12 |
| Write door | the documentation skill, its steps and dispositions, the pointer line, live templates, the retrospective writer's default | [doc-writer-door](subcomponents/doc-writer-door/spec.md) | signed 2026-11-12 |
| Reading surfaces | generated surfaces from one source: decision index, docs index, the user-document index, the distilled agent surface (A6) | not written yet | planned |

Owned outside this area and consumed here:

| Concern | Owner |
|---|---|
| Paths, kinds, cardinality | [Convention](../convention/spec.md) |
| User-document slots, lifecycle, lineage | [knowledge-registry contract](../work-state/contracts/knowledge-registry.md) (moves here in a later slice) |
| Decisions | `state.decisions` and the decision index |
| Bounded agent briefs (H3) | [Agent Context Engine](../agent-context-engine/spec.md), built: it holds and checks every fgOS rule and compiles the effective set, and [Agent Start Context](../agent-start-context/spec.md) selects from it. It reads this area's outputs and never defines their truth |

## 3. How A Write Flows

```txt
request ──► write door ──► locate (document identity) ──► the writer reads the candidates ──► ticket
                              │
            ┌────────────┬────┴────────────┬──────────────────┐
          grow         move              ask           create / no-place
            │            │                │                   │
        grow section  move one section  ask the person   admission request ──► reviewer (in frame) ─► admit / refuse
            │         (link left behind)                      │                     │
            │            │                                    │               escalate ─► owner batch
            ▼            ▼                                    ▼
        check command (doc-checks) ◄──────────────── create from template
            │
        commit: the hook calls the check; a new file or section no ticket names is refused
            │
        regenerate surfaces (reading surfaces) ──► report

observer (document identity) ──► proposals ──► admission ──► moves, merges, new sub-areas, register values
```

A writer never changes structure to get past a refusal. The one structure change a writer makes is moving one section within an area, leaving a link in the old place (since 2026-12-29); moving a whole file, moving into another area, and every other structure change come from the observer or a request, through admission.

## 4. Build Order

Each step is one phase that ships something checkable on its own. Revised on 2026-11-22: locate goes first, because the retrospective writer can add evidence to the unit that already carries its claim only after finding that unit, and every later writer (admission, write door) uses the same door; doing the writer first would need a grep finder (50% right decisions against pkm's 73%) to be replaced afterwards.

The `Plan / status` column is the one place H2's progress is read: a step is done when its plan is done. No entry document repeats the steps.

| # | Step | Plan / status |
|---|---|---|
| 1 | **Locate through pkm**: link `pkm-core` (search, `WriteGuard` for read-only, unit-level `in_force` with `amended_by`; the pin is held by [semantic search](../semantic-search/spec.md#10-the-pin-rule-and-licence-copies), shared with the [context engine](../agent-context-engine/spec.md)) into the `fgos` host behind a locate port, with ONNX Runtime linked statically so a release ships no runtime library of its own, run pkm's index worker as a detached process and fetch its model through `fgos doctor --fix`, the `fgos doc locate` door (translation, top 10, log) and a repair verb for the index (since 2026-12-15 `fgos search-space status\|stop\|reset`, when locate moved onto the search space `doc-locate` of [semantic search](../semantic-search/spec.md), which now holds the pkm pin), doctor rows for the index and the model, and the recall regression set as a repeatable measurement (`fgos doc locate --eval`) | [plans/261122-2217-docos-pkm-locate-door/plan.md](../../../plans/261122-2217-docos-pkm-locate-door/plan.md) — done. Built at `v0.7.0` and landed on main in `efb1f5af3` on 2026-11-24; what was built and the measured recall are in [document identity](subcomponents/document-identity/spec.md) sections 8.2, 14 and 15 |
| 2 | **A core write door, with the retrospective writer as its first caller** (stop 1 of document identity; item `p-ixrbglli5o`): a general write door in the core finds the unit through `fgos doc locate` and adds the evidence to the unit that already carries the claim; the retrospective writer is the first caller of that door, and an always-loaded pointer line points agents at it. Creating a new file files an admission request, which waits for admission's decision. The cleanup gate accepts the evidence or the admission handoff. Cuts the main source of new documents (owner, 2026-11-24) | [plans/261127-1003-h2-step2-core-write-door/plan.md](../../../plans/261127-1003-h2-step2-core-write-door/plan.md) ([phase 6 measurement](../../../plans/261127-1003-h2-step2-core-write-door/reports/phase-06-report.md), 2026-12-30) — built (the door, the writer's slip and the lead's grant); the door is on since 2026-12-29: the pre-commit hook calls `fgos doc check --staged` and refuses a new file or section no ticket names; the measurement of its effect is open (two weeks from 2027-01-02, when the hook began to mark its records; `p-mqy2dnw5br`) |
| 3 | **doc-checks**: path input, the verb and rule-claim rules, staged reads and the pre-commit gate (item `p-cd2ejz7wa5`); the 6 documents with invalid YAML frontmatter (already quoted in `51f39d252`) | no plan yet |
| 4 | **Admission**: effect checks at the doors, the reviewer run, the frame and its weekly ceiling, refusal texts | no plan yet |
| 5 | **Write door, rest of it**: the skill and live templates on the core door that step 2 builds (the pointer line ships with step 2) | no plan yet |
| 6 | **Observer**: pkm's structural proposals into fgOS work items; merging the 479 story documents into claim units over time | no plan yet |
| 7 | **Reading surfaces**: its spec first, then the surfaces | no plan yet |

## 5. Objectives Map

The proposal's objectives, and the subcomponent that meets each:

| Objective | Met by |
|---|---|
| A1 One truth, one owner | document identity (locate), doc-checks (rule-claim rule), admission |
| A2 No stale guidance | reading surfaces; lifecycle from the registry |
| A3 Right content in few tokens | the [Agent Context Engine](../agent-context-engine/spec.md) and [Agent Start Context](../agent-start-context/spec.md), outside this area |
| A4 One door, no duplicates | write door, with locate and admission |
| A5 Traceable, never guessed | write door (ask when ambiguous), reading surfaces (pointers to source) |
| A6 Two surfaces from one source | reading surfaces; rule 3 below |
| B1 Reuse what exists | every subcomponent extends an existing door; the one new store is document identity's search view, a rebuildable cache under L3, accepted by the owner on 2026-11-12 |
| B2 One-way dependency | the flow in section 3 has no cycle |
| B4 Better, not bigger | each subcomponent spec names what it reuses and what it adds |
| B5 Installable and provable | the search view registers in setup and doctor; each spec names its owning proofs |
| B6 Every project and CLI | document identity's three tiers (core, domain profile, project instance) |

## 6. Area-Wide Rules

1. **Extend, never alongside.** Path and kind stay in Convention, body rules in `fgos doc check`, user identity in the registry, decisions in `state.decisions` (L10).
2. **Owner by content, not by topic.** The owner of a piece of content is found by what it asserts and the question it answers; the audience decides only the surface.
3. **One source, two surfaces.** Agents and people read different surfaces of the same source; both are generated from it or link to it, and neither is maintained by hand beside it (A6).
4. **Promise only what is checked.** Each subcomponent states what it proves and declares what it does not.

### 6.1. Answers to the proposal's open questions

1. **Scope of "rules".** A rule is anything with a stable id and one holder: L1–L10, D-ADR numbers, RUL ids, and the ids of the rule units under `core/instructions`. Rules belong to the [Agent Context Engine](../agent-context-engine/spec.md), which holds and checks them, owns owners, `when:` keys and the compiled effective set; documentation links to a rule and never restates it. An operating practice without an id is not a checkable claim; it gets an id when it needs checking.
2. **Priority when objectives pull apart.** The product order in `AGENTS.md` applies first. Inside the documentation objectives: truth first (A1, A5, A2), then reach (A4, B6), then economy (A3, A6). B1 and B4 are not traded off; they bound every option.

### 6.2. One source, against the earlier two-registry decision

D-tsk28x-8 (2026-08-25) set one engine with two tiers, a human tier that accepts repetition and a machine tier that stays compact, each with its own registry. Objective A6 (owner, 2026-10-21) is later and narrower: one canonical source, both surfaces generated from it. This area follows A6. The clause "two registries" of D-tsk28x-8 is superseded; when this spec is signed, that supersession is recorded as a decision with `--relation supersedes`.

## 7. Known Area-Wide Gaps

- The end-user index (`packages/documentation/rust/src/knowledge/enduser_index.rs`) emits user-document entries without lifecycle, so a reader of the index cannot tell provisional from active. Owner: reading surfaces.
- scripts/knowledge-classifier.mjs (`sanitizeRole`; removed on 2026-11-14 with the frontmatter helper, its only consumer was the finished knowledge migration) mapped to `recipe`, `concept`, `walkthrough` and `guide`, outside the admitted roles; its new-write callers are mapped onto `question` values or retired in the write-door phase.
- The cause of 479 topics for 479 documents is not proven. The bootstrap script registering documents directly active is a confirmed source; the per-item retrospective writer is a suspected one.
- Cross-project reach (B6) for platform-profile rules waits for the Convention project overlay (Convention Q13); document identity's tiers serve other projects for user documents.

## 8. Deferred, Preserved (non-preclusion, proposal 0.3)

| Capability | Now | Must not preclude | Revisit when |
|---|---|---|---|
| Cross-project documentation rules (B6) | user profile works in any project through the shipped registry verbs; platform rules apply in the fgOS repo | a project-owned rule file merged by rule id and a shipped check verb reading it | Convention Q13 is decided |
| Durable per-claim identity (deferred by the owner, 2026-11-06) | sections carry coordinates; rule claims keyed by (holder, id) | claim ids added later without rewriting documents | a duplicate meaning slips past locate and is found in use |
| `platform-docs` registry profile, typed graph | path identity from Convention | a graph derived, never stored (tsk-1lv ruling) | a check needs identity beyond sections and rule ids |
| Skill-name check | none | one listing of skill names across core and domains | a dead skill reference is found that review missed |
| Agent Context Engine (H3, PF-I007) | done elsewhere: the [Agent Context Engine](../agent-context-engine/spec.md) holds every fgOS rule and compiles the effective set, and [Agent Start Context](../agent-start-context/spec.md) selects from it; the documents of this area stay the claim holders | — | — |
| The pkm pin, shared with the context engine | one tag for `packages/documentation/rust` and `packages/agent-context-engine/rust`, held by [semantic search section 10](../semantic-search/spec.md#10-the-pin-rule-and-licence-copies) | keep it one pin: a raise moves both crates in one change and reruns both regression sets | either crate needs a tag the other cannot take |
| Embeddings | moved out of deferred on 2026-11-24: build step 1 searches through pkm's hybrid search (BM25 plus `multilingual-e5-small` embeddings), document identity section 8.2 | — | — |
| Migration tooling retirement (proposal 9.2 step 5) | done in `159971615` | — | — |

## 9. Related Files

| Relationship | File |
|---|---|
| design proposal | [documentation-system-unification.md](../proposals/documentation-system-unification.md) |
| design rationale | [documentation-system-design.md](architecture/documentation-system-design.md) |
| subcomponents | [document identity](subcomponents/document-identity/spec.md), [doc-checks](subcomponents/doc-checks/spec.md), [admission](subcomponents/admission/spec.md), [write door](subcomponents/doc-writer-door/spec.md) |
| governance | [governance.md](../governance.md) |
| placement rules | [Convention spec](../convention/spec.md) |
| registry contract | [knowledge-registry.md](../work-state/contracts/knowledge-registry.md) |
| deferrals | [intent-preservation-ledger.md](../intent-preservation-ledger.md) |
| facts | [scout report](../../../plans/reports/scout-261106-1430-docos-h2-knowledge-documentation-engine-facts.md) |

## 10. Decision History Summary

- 2026-11-06: draft. Slice 1 is the write door, built by extending the existing doors. Platform documents keep path identity. Rule claims are keyed by (holder, id). Unsigned.
- 2026-11-06, owner review: an owner is found by what content asserts and the kind of question it answers, never by topic; the audience decides only the surface. Following A6, the "two registries" clause of D-tsk28x-8 is superseded (to be recorded on signing).
- 2026-11-06, architecture panel and owner decisions: "no match, then create" is withdrawn; a writer must be admitted to open or move authority, and a missed lookup never grants create. Six roles admitted for new writes. Durable claim identity deferred. Items opened: `p-cd2ejz7wa5` (honest commit gate), `p-ixrbglli5o` (retrospective writer grows by default, after its completion path).
- 2026-11-07, lead: topic admission by an approved owner answer per topic. The owner objected the same day: asking him for every new topic is wrong.
- 2026-11-12, owner: a dedicated spec for document identity (axes, locate, search view in Rust, three tiers, self-improvement); the area is split into subcomponents (document identity, doc-checks, admission, write door, later reading surfaces) and this spec becomes their map; admission moves to an independent reviewer inside an approved frame; the build order of section 4.
- 2026-11-12, owner: the four subcomponent specs are signed; the build order puts the retrospective writer's claim-and-evidence change first; pkm is split into its own repository `vantt/pkm`.
- 2026-11-22, owner: the build order is revised to put locate through pkm first and the retrospective writer second (the writer finds the unit through locate, so a grep finder is never built and then replaced); ONNX Runtime is linked statically, so a release ships no runtime library.
- 2026-11-22, coordinator, while planning step 1: the pkm pin moves from `v0.5.0` to `v0.7.0` (tag commit `d488fe09`) before any fgOS code linked pkm, so the move cost no migration; step 1 uses none of the tag's breaking changes (document identity, section 17).
- 2026-11-24: step 1 is built and landed on main (`efb1f5af3`) on pkm `v0.7.0`. Its recall gate passes on the pinned 2026-11-12 corpus (document identity, section 15).
- 2026-11-24, owner: step 2 builds a general write door in the core, not a writer-specific path; the retrospective writer is its first caller, an always-loaded pointer line points agents at the door, and creating a new file files an admission request that waits for admission's decision.
- 2026-11-27, planning step 2 (source: [plans/261127-1003-h2-step2-core-write-door/plan.md](../../../plans/261127-1003-h2-step2-core-write-door/plan.md)): the core door is a shared procedure on the existing verbs, not a new verb; the writer's decision is recorded on the registry events it already writes, and a claim whose carrier sits outside the registry is recorded as a decision naming that carrier; the pointer line is a context-engine rule unit rather than an instruction-registry block; and rules belong to the context engine while this area keeps claims in documents (6.1).
- 2026-12-29, implementation (core write door plan, phase 14): the write door is on. The pre-commit hook calls `fgos doc check --staged`, the script doc-health is deleted, a writer may move one section within an area, and the area's pkm pin is named only in semantic search.
