# Platform Intent Preservation Ledger

```txt
Document type: Intent preservation ledger
Audience: Human reviewer, architect, maintainer, agent
Purpose: Preserve full platform intent across simplified implementation slices
Design status: Draft
Canonical: Proposed preservation surface; requires explicit acceptance
Owner: Platform documentation
Last reviewed: 2026-09-25
Related:
- docs/platform/vision.md
- docs/platform/platform-foundations.md
- docs/platform/component-boundary.md
- docs/platform/governance.md
Implementation: Partial
Provenance: Promoted from documentation-system discussion and existing area ledgers
Writer type: Original writer attribution not recorded; retained source provenance
Canonical for: The stated document scope; source implementation limits remain explicit
Use this when: Preserve full platform intent across simplified implementation slices
Do not use this for: Authority beyond the declared scope or implementation truth without the cited verification
Supersedes: The mapped source location; source provenance is retained
Superseded by: None recorded
```

## 1. Purpose

This ledger preserves platform intent that is bigger than the current
implementation slice.

fgOS often starts from a full intended shape, then ships smaller pieces first.
Those smaller pieces are allowed and often necessary. They must not become the
new accidental vision merely because a later agent reads only the simplified
implementation.

Use this ledger to keep the original direction visible until it is implemented,
explicitly superseded, or explicitly rejected.

## 2. Status Vocabulary

| Status | Meaning |
|---|---|
| `implemented` | The intent is implemented and has evidence. |
| `partial` | Some implementation exists, but the full intent is not satisfied. |
| `deferred-preserved` | Not implemented in the current slice, but still intended; current work must not preclude it. |
| `accepted-not-implemented` | Accepted design direction with no current implementation proof. |
| `superseded` | Replaced by an explicit accepted decision. |
| `rejected` | Explicitly abandoned by human decision with rationale. |
| `unknown` | Needs fresh scan or review before use. |

Silence, omission from a phase, or implementation inconvenience does not change
intent status.

## 3. Required Entry Shape

| Field | Meaning |
|---|---|
| `ID` | Stable platform-scoped id, `PF-I###`. |
| `Original intent` | The full intent that must not be lost. |
| `Source` | Vision, decision, discussion, or older source document. |
| `Status` | One status from §2. |
| `Current slice` | What exists or is currently planned. |
| `Must not preclude` | Constraint on simplified implementation. |
| `Revisit trigger` | When to reopen the full intent. |
| `Proof / evidence` | Links to implementation, verification, or decision evidence. |

## 4. Platform-Level Preserved Intents

| ID | Original intent | Source | Status | Current slice | Must not preclude | Revisit trigger | Proof / evidence |
|---|---|---|---|---|---|---|---|
| PF-I001 | fgOS supports development of other projects and business-base workflows, not only dogfooding itself. | `AGENTS.md` D-ADR0035 | partial | Current repo dogfoods fgOS heavily while global fgOS is also used by other projects. | Do not optimize documentation or runtime shape only for self-development convenience. | Any area design chooses a cheaper path for fgOS itself that slows projects using fgOS. | `docs/platform/platform-foundations.md#d-adr0035-xác-lập-ranh-giới-sứ-mệnh-fgos-phục-vụ-project-khácbusiness-workflow-không-tự-phát-triển-chính-nó-mặc-định` decision history |
| PF-I002 | Humans remain present for judgment, review, and architectural approval while agents handle repeatable work. | `docs/platform/vision.md`; `docs/platform/governance.md#documentation-governance` | partial | Documentation governance and discussion scratchpads support human review. | Do not make generated docs, hidden state, or agent-only conventions the only source of design truth. | Any workflow cannot be reviewed by a human without chat history. | Current portals, discussion records, and approval gates |
| PF-I003 | Small implementation slices must preserve the larger intended architecture. | Documentation-system discussion and area intent ledgers | partial | This ledger and area ledgers track deferred-preserved intent. | Do not treat a simplified slice as the final design unless a decision explicitly says so. | Any rewrite or implementation plan narrows an accepted vision. | This ledger plus area ledgers |
| PF-I004 | The documentation system is a human-readable decision surface, not only an agent memory store. | `docs/platform/governance.md`; full-horizon proposal | partial | `docs/platform/documentation/operations/portals/docs-portal.md`, `reading-map.md`, governance, related links, and heading rules exist. | Do not accept docs that are complete for agents but hard for humans to navigate and approve. | Any migration creates canonical docs without readable portal, related links, status, and proof. | Existing portal/read-map structure |
| PF-I005 | Maintained platform authority converges under one topology rooted at `docs/platform/**`; legacy platform roots do not remain permanent competing authority. | `proposals/documentation-system-unification.md` H1 | implemented | Legacy platform roots are gone: `docs/specs/**` and `docs/architect/**` hold no maintained files; platform authority lives under `docs/platform/**`, routed by `docs/reading-map.md`. Convention refuses new files in retired roots and unplaced `docs/**` paths. | Candidate transformation may be area-by-area, but no new area may silently flip authority or instruct readers to guess between roots. | Reopen if a competing platform root or a second authority route reappears. | Cutover `97dd62aa7`; post-cutover maintenance `97cc4b432`; `plans/260925-documentation-authority-unification/plan.md`
| PF-I006 | The Knowledge and Documentation Engine is a durable, multi-profile authority for document, claim, decision, provenance, lifecycle, graph, and read-model truth. | Full-horizon proposal H2; [documentation spec section 4](documentation/spec.md#4-build-order) (build order and step status); historical registry discussion | deferred-preserved | `tsk-28x` provides topic/doc lifecycle, aliases, projections, and writer gates for a narrower Diataxis slice. | Do not replace the event-sourced foundation with a parallel registry or bind migration identity only to paths/Diataxis. | Platform authority cutover completes, or maintenance friction justifies earlier profile generalization without blocking cutover. | `src/state/knowledge-registry.mjs` (deleted in c59e306753); `plans/260825-1841-knowledge-registry/` |
| PF-I007 | The Agent Context Engine remains a separate derived component that compiles effective instructions, decisions, ownership, and budgeted task-scoped reading plans. | Full-horizon proposal H3 | deferred-preserved | Instruction composition/projection and decision index are partial seeds; no context packet compiler exists. | Retain area, authority, source, relationship, decision-lineage, and digest seams; generated context never becomes canonical. | Canonical platform corpus and minimum graph/decision reduction can support deterministic selection. | `core/instructions/**`; `docs/decisions/index.md` |
| PF-I008 | Documentation production history separates immutable origin, append-only contributions, generation, verification, freshness, and canonical authority. | Full-horizon proposal §4; OKF v0.2 distillation | deferred-preserved | Existing frontmatter and registry capture parts of provenance. | Never infer canonicality from agent/human authorship or `verified` alone; stable source ids survive reorder and migration. | Multi-profile registry schema or contribution intake is designed. | the okf lessons under `docs/distillery/lessons/`; current registry events/schema |
| PF-I009 | Executable proof may bind sanctioned computations/checks, typed parameters, receipts, and deterministic attesters without agents improvising proof definitions. | Full-horizon proposal; OKF v0.2 distillation | deferred-preserved | No general documentation-proof runtime exists; verification is path/test/evidence-link based. | Preserve evidence references; do not invent a premature receipt ABI, attester ABI, or sandbox. | A recurring claim needs rerunnable mechanical proof and justifies a runtime contract. | the okf lessons under `docs/distillery/lessons/`; existing verification artifacts |
| PF-I010 | User/end-user knowledge and platform authority are distinct profiles inside one governed system, not physically or semantically conflated. | Full-horizon proposal H1/H2 boundary | deferred-preserved | `docs/knowledge/**` is registry-backed while user legacy roots and split platform authority remain. | Platform cutover classifies user relationships without folding user material into specs/architecture; program completion requires explicit user topology. | Platform cutover stabilizes and H2 profile topology opens. | `docs/knowledge/**`; the knowledge registry (`fgos knowledge status`); historical H1 migration plan |
| PF-I011 | A multi-profile document-type manifest and a platform-docs registry profile with durable document identity. | Full-horizon proposal §4.2, §4.3 | deferred-preserved | The migration constitution is a small JSON file that covers only placement, cardinality, metadata, conflict, gates. | Do not fork a second registry or bind identity only to paths; the constitution must stay importable as the manifest's seed. | The Knowledge and Documentation Engine plan is authorized after the verified cutover. | `plans/260925-documentation-authority-unification/minimum-constitution.json` §9 |
| PF-I012 | Per-type document lifecycle states and transitions (reserved, provisional, active, superseded, retired). | Full-horizon proposal §4.2; knowledge registry model | deferred-preserved | No document lifecycle is modeled; the cutover uses claim dispositions. | Do not introduce a competing lifecycle vocabulary. | The platform-docs registry profile is designed. | `plans/260925-documentation-authority-unification/minimum-constitution.json` §9 |
| PF-I013 | Required typed relationships per document type, with graph validation. | `docs/platform/governance.md` §11; plan §4 | deferred-preserved | Relation types are defined in the vocabulary; only duplicate-content relations are emitted. | Keep relation types additive and typed. | Typed documentation graph work starts. | `plans/260925-documentation-authority-unification/minimum-constitution.json` §9 |
| PF-I014 | Required sections per document type and templates selected by the constitution. | Full-horizon proposal §4.2, §4.4 | deferred-preserved | Templates under `docs/platform/documentation/history/templates/` exist but are unrouted by the switchboard. | Do not hard-code section lists into checks. | The documentation authoring skill and its single authoring door are built. | `plans/260925-documentation-authority-unification/minimum-constitution.json` §9 |
| PF-I015 | Four independent classification axes (documentType, purpose, audience, authorityKind) with plural vocabularies. | Full-horizon proposal §3.3 | deferred-preserved | One `Document type` text and one authority kind per claim. | Keep documentType singular and the other axes extensible. | The engine manifest is written. | `plans/260925-documentation-authority-unification/minimum-constitution.json` §9 |
| PF-I016 | `authorityPolicy`: evidence, review and approval gates per document type and claim kind. | Full-horizon proposal §4.2 | deferred-preserved | Gates are promotion and retirement checks only. | Do not let authorship decide canonicality. | Contribution events are introduced. | `plans/260925-documentation-authority-unification/minimum-constitution.json` §9 |
| PF-I017 | Claim and clause level decision supersession. | Plan §4 | deferred-preserved | Decisions are claims with `decisionRefs`; supersession is document or claim level. | Preserve decision identifiers and supersession relations. | Decision records move into the engine registry. | `plans/260925-documentation-authority-unification/minimum-constitution.json` §9 |
| PF-I018 | Semantic and doctor checks per document type. | Full-horizon proposal §4.2 | deferred-preserved | The validator checks vocabulary and constitution consistency only. | Keep checks data-driven from the constitution. | The engine validator is built. | `plans/260925-documentation-authority-unification/minimum-constitution.json` §9 |
| PF-I019 | Machine-checked generator and freshness rules for every derived artifact. | Full-horizon proposal §4.2; plan §3 item 8 | deferred-preserved | Generated files are classified and must name source and generator; freshness is not mechanically checked for all. | Generated output never outranks its source. | The post-cutover maintenance minimum viable product is scoped. | `plans/260925-documentation-authority-unification/minimum-constitution.json` §9 |
| PF-I020 | Every document type observed in the inventory gets a kind, and every unrouted file (`docs/platform/documentation/history/templates/**`, `docs/user/README.md`, two registry JSON files) gets an owner. | Constitution `unmappedObservedDocumentTypes` and inventory file class `unclassified` | implemented | Convention placement rules route the formerly unrouted files (`docs/platform/documentation/history/templates/**`, `docs/user/README.md`, the registry JSON files) and `scripts/doc-health.mjs` runs in the test suite; the cross-area review that was the revisit trigger has passed. | Do not silently drop or invent a kind for them. | Reopen if a new document type appears that no Convention placement rule names. | `97dd62aa7`; `packages/convention/contracts/convention.rules.v1.json`; `plans/260925-documentation-authority-unification/minimum-constitution.json` §9
| PF-I021 | Objective credibility signals instead of stored subjective scores, a small interchange conformance floor beneath profile governance, and generated progressive-disclosure indexes. | Plan §12.3 (OKF v0.2 lessons) | deferred-preserved | No credibility model, interchange floor or generated index exists; the migration ledger carries stable source ids and evidence links only. | Do not store subjective scores, and do not fork a second interchange shape from the claim ledger rows. | The engine event model is designed (signals), the engine manifest is written (floor), the maintenance minimum viable product is scoped (indexes). | `plans/260925-documentation-authority-unification/minimum-constitution.json` §9 |
| PF-I022 | A unit whose controller died resumes without a person typing `--resume`: the platform detects the dead controller and exactly one taker continues the unit from its settled attempts. | Owner decision 2026-10-16 (design r6 §16); `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md#business-rules` RUL104; `docs/platform/run-supervisor/spec.md` section 9.1 | deferred-preserved | A unit with a dead controller reads `awaiting-resume`; only an explicit `fgos run --resume <unit>` goes on, through adopt, and the agent never runs twice. | Keep the `unit-control` ledger of the unit (holder proven dead) as the dead-controller evidence and its one-acquirer rule as the single-taker primitive; add no second place that decides who continues a unit. | Dead-controller detection and the single-taker guarantee are both proven on the real lock and supervisor, and the owner asks for unattended continuation. | `packages/run-supervisor/contracts/unit-state.v1.json` (`deferred.automaticResume`) |
| PF-I023 | The cwd stays leased from the end of an attempt until the runner has committed the unit's `writes`, so no other dispatch takes the worktree in that gap. | Kongming N7; design r6 §11 (deferred); owner 2026-10-18 moved it to the Git component (custody lease, `plans/261018-0914-git-component-fgos-git/phase-04-custody-lease-and-successor-admission.md`) | deferred-preserved | The run supervisor holds the cwd lease only while the attempt runs; the gap before the runner commit has no lease (as before the supervisor). | Do not add a second lease owner in the runner; the Git custody lease is the intended holder, and `commitUnitWork` is where it must be taken, resume path included. | The Git custody lease lands, or a dispatch is seen taking a worktree between an attempt's end and its commit. | `docs/platform/run-supervisor/spec.md` section 9.1; D-ADR0057 section 6 |
| PF-I024 | Three documentation checks that the post-cutover maintenance slice did not build, handed to the documentation operating system lane (DOCOS): (1) one write door for new documents (`fgos doc new` and `fgos doc classify` over a profile registry), (2) a claim-level owner check (no two documents are canonical for the same claim), (3) checks that a skill or command named in a canonical document exists. | Documentation maintenance facts report, gaps G2-G3 and the cut list; board row DOCOS | deferred-preserved | Convention classify (path, kind, reserved flags) and `fgos doc check` (links, anchors, governance header, dead backticked paths; the script `doc-health.mjs` it replaced was deleted on 2026-12-29) own path and body health. No new `fgos doc` verb exists. Measured 2026-11-04: `Canonical for` held 18 distinct values across the documents that carry it, and one string was shared by 60 documents, so it cannot key an owner check; 12 `fgos <verb>` names in canonical docs were not in the Node command registry, but they were native verbs or historical wording, and no dead verb was proven; `fgos-*` names collide with crate names and error codes (`fgos-process`, `fgos-write-rejected`), so a pattern check is ambiguous. | Do not add a second checker or a second write door beside Convention and doc-health (L10). Do not key an owner check on the boilerplate `Canonical for` text. A skill or command check needs a name registry to resolve against, not a regex. | DOCOS starts its write door or claims engine, or a documentation drift appears that classify, doc-health and the doctor rows cannot see. | `plans/reports/scout-261104-1016-doc-maintenance-facts.md` sections 1.2, 2 and 3 |

The remaining constitution deferrals are covered by existing entries: origin and contribution events by PF-I008, the Agent Context Engine by PF-I007, the executable proof ABI by PF-I009, and consolidation of user-facing knowledge locations by PF-I010.

## 5. Area Ledgers

| Area | Ledger | Notes |
|---|---|---|
| Agent coordination | [agent-coordination/history/retired-engine/intent-preservation-ledger.md](agent-coordination/history/retired-engine/intent-preservation-ledger.md#literal-snapshot) | Retired-engine historical ledger, preserved after 2180b4e72; not current runtime authority. Legacy source remains inventory input until authority cutover. |
| Host invocation | [host-invocation-routing/intent-preservation-ledger.md](host-invocation-routing/intent-preservation-ledger.md) | Existing target ledger; preserve source lineage from the legacy standardization plan. |
| Packaging-distribution | planned | Should be added if future implementation slices narrow the accepted packaging vision. |
| Documentation system | [proposals/documentation-system-unification.md](proposals/documentation-system-unification.md) | Full-horizon proposal; historical H1 migration plan is `plans/260925-documentation-authority-unification/plan.md`. |

## 6. Related Files

| Relationship | File |
|---|---|
| platform vision | [vision.md](vision.md) |
| platform laws | [platform-foundations.md](platform-foundations.md) |
| component boundary map | [component-boundary.md](component-boundary.md) |
| documentation governance | [governance.md](governance.md) |
