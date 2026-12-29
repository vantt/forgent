# Documentation Governance

```txt
Document type: Governance
Audience: Human reviewer, architect, maintainer, agent
Purpose: Preserve the root documentation-governance contract with its source provenance
Design status: Accepted at atomic cutover
Implementation: Source implementation claims retained; no new implementation certification
Provenance: docs/doc-governance.md at d900d6151c58114cd9d0f8ef519f91daa8b4ded5
Writer type: Agent draft writer
Canonical: Yes
Canonical for: The stated document scope; source implementation limits remain explicit
Use this when: Creating, reviewing, moving, or promoting maintained documentation
Do not use this for: Current product behavior or implementation detail
Last reviewed: 2026-11-06
Related:
- docs/platform/governance.md#documentation-governance
- docs/reading-map.md
- docs/platform/README.md
Supersedes: The mapped source location at atomic cutover
Superseded by: None
```

This document is the governance contract for maintained fgOS documentation.
It defines how docs declare authority, where they belong, and how temporary
discussion becomes canonical knowledge.

## 1. Principles

Documentation must support human presence. A human should be able to enter the
docs, understand the current shape, review trade-offs, challenge decisions, and
approve or reject agent recommendations without chat history.

One claim should have one owner. Other documents may summarize and link to that
claim, but must not fork authority.

Agent authorship is provenance, not authority. Authority comes from document
type, status, owner, evidence, and approval.

Generated output never outranks its source.

Documentation is a reading graph, not only a set of files.

## 2. Placement Map

Target platform docs:

```txt
docs/
  reading-map.md

  platform/
    README.md
    governance.md
    vision.md
    intent-preservation-ledger.md
    platform-foundations.md
    architecture-map.md
    component-boundary.md
    contracts/
    decisions/
    verification/
    history/
    documentation/
      operations/
        portals/
          docs-portal.md
      history/
        templates/

    <area>/
      README.md
      vision.md
      intent-preservation-ledger.md
      spec.md
      subcomponents/
      architecture/
      contracts/
      decisions/
      verification/
      operations/
      proposals/
      history/

  tutorials/
  how-to/
  reference/
  explanation/
  user/
    README.md

  generated/
  knowledge/
  history/
  journals/
  distillery/
  ui-spec/
  storytelling-material/

  backlog.md
  enduser-docs-index.json
```

User docs live in the four Diataxis roots directly under `docs/`;
`docs/user/README.md` routes them, and moving them under `docs/user/` is a
separate future migration ([User Documentation](../user/README.md)).
`docs/journals/` holds old journals as history; new journals go to
`plans/journals/`. The storytelling-material folder under docs is the story box a story
harvester writes into.

The placement rules in
[`convention.rules.v1.json`](../../packages/convention/contracts/convention.rules.v1.json)
name every path above. Any other path under `docs/` falls to the `unplaced-docs`
rule, and the pre-commit convention check refuses it; a new root needs a rule
first.

There is no `system` folder and no `areas` layer under `docs/platform/`.
Platform-wide authority lives directly under `docs/platform/`; area-specific
documentation lives under `docs/platform/<area>/`.

After the approved authority flip, follow `docs/reading-map.md` to the
promoted current source. Retired documentation roots are
lookup/provenance only, never authority or write destinations. The switchboard
is migration evidence, not a second operative authority router.

External governed surfaces may remain outside `docs/`:

```txt
domains/
.agents/skills/
plugins/fgOS/skills/
plans/
```

They are still governed by this taxonomy.

## 3. Document Types

| Type | Authority | Purpose |
|---|---|---|
| Area portal | Canonical navigation | Enter one platform area and choose what to read next |
| Subcomponent portal | Canonical sub-area navigation | Enter one child component inside a larger area |
| Vision | Direction authority | State the full intended direction, mission fit, and non-scope |
| Intent preservation ledger | Intent traceability authority | Preserve big-picture design intent across simplified implementation slices |
| Spec | Canonical state authority | Current behavior, state, entities, operations, and gaps |
| Architecture | Canonical design authority | Why, shape, boundaries, responsibilities, trade-offs |
| Contract | Canonical normative authority | Exact obligations, schemas, state rules, handoff rules |
| Decision | Canonical decision provenance | What was decided, why, alternatives, supersession |
| Verification | Evidence authority | Proof for a claim, contract, behavior, or decision |
| Proposal | Non-canonical candidate | A design option before acceptance |
| Discussion scratchpad | Non-canonical shaping memory | Active human-agent exploration before promotion |
| Guide / runbook | Operational guidance | How to perform supported workflows |
| Generated doc / index | Derived projection | Machine-written view from declared sources |
| History | Archive/evidence | Retired context, old discussions, migration source |
| Knowledge | Retrospective learning | Lessons and reusable observations, not direct design authority |

## 4. Authority Matrix

| Artifact | May establish | Must not establish |
|---|---|---|
| Discussion scratchpad | Open questions, alternatives, evidence, provisional reasoning | Current behavior, binding rules, settled decisions |
| Vision | North-star direction, full intended shape, mission/non-scope | Current implementation detail or phase proof |
| Intent preservation ledger | Preserved intent, deferred capabilities, must-not-preclude constraints, revisit triggers | Current behavior, new design by itself, unbounded wishlist |
| Area portal | Area ownership, subcomponent map, read-first routing | Detailed subcomponent behavior or hidden authority changes |
| Subcomponent portal | Child component ownership, read-first routing, local boundary summary | Area-wide ownership or cross-area contracts without parent links |
| Spec | Current behavior, shared entities, observable flows | Long rationale or hidden design alternatives |
| Architecture | Boundaries, responsibility allocation, design rationale, trade-offs | Detailed present behavior as timeless truth |
| Contract | Exact obligations, invariants, inputs/outputs, compatibility | Optional guidance phrased as mandatory |
| Decision | Decision provenance and supersession | Silent rewriting of historical intent |
| Generated doc | Faithful projection of sources | New policy or interpretation |
| Guide/runbook | Supported procedure | Override of specs or contracts |
| History | Archived context | Current authority |

Conflict rules:

- Contracts outrank guides/runbooks.
- Current specs outrank stale architecture wording about present behavior.
- Newer approved decisions supersede older decisions.
- Generated output never outranks its source.
- A conflict is a documentation defect. Surface and reconcile it; do not let an
  agent silently choose a winner.

## 5. Metadata

Maintained docs should use a compact header. Use plain fields or front matter
consistently within a doc family.

Required baseline:

```txt
Document type:
Audience:
Purpose:
Design status:
Implementation:
Provenance:
Writer type:
Canonical for:
Use this when:
Do not use this for:
Last reviewed:
Related:
```

`scripts/doc-health.mjs` enforces the baseline: every platform doc that
`fgos convention classify` does not mark `metadataExempt` carries all fields in
this block, as a fenced `txt` block directly under the H1.

Metadata is an orientation block, not the only navigation surface. Because this
project keeps metadata inside fenced code blocks, `Related:` entries are plain
text and do not render as clickable links. Any maintained doc that lists related
paths in metadata must also expose those relationships as markdown links in the
body, either in a dedicated `Related Files` section or an existing read-first /
canonical-docs table.

Optional governance fields for higher-risk docs:

```txt
Owner:
Approvers:
Approved at:
Effective at:
Review due:
Supersedes:
Superseded by:
Evidence:
Change trigger:
```

Docs that contain normative design or behavior claims should also track
implementation alignment. Use a compact table in the doc itself or link to a
verification doc:

| Design claim | Implementation status | Evidence | Gap / next action |
|---|---|---|---|
| Short, testable claim | `implemented`, `partial`, `planned`, `superseded`, or `unknown` | Code/test/doc links | What remains or why no action is needed |

Use this whenever design can move ahead of implementation. It prevents accepted
architecture, current shipped behavior, and future target state from collapsing
into one undifferentiated document.

Generated docs additionally declare:

```txt
Source of truth:
Generator:
Generator version:
Generated at:
Freshness check:
Do not edit: true
```

## 6. Writer Types

| Writer type | Meaning |
|---|---|
| Human author | A person intentionally wrote or edited the doc |
| Human + agent coauthor | Human and agent shaped the doc together |
| Agent draft writer | Agent produced draft text for review |
| Runtime generator | A command writes a projection from source state |
| Build generator | A build/spec tool writes derived artifacts |
| Migration script | A controlled migration rewrites or moves docs |
| Execution worker | Worker/reviewer/panel writes evidence or reports |
| Mirror/projection writer | Setup/projection materializes runtime instruction copies |
| Registry/event writer | Event/state layer records facts later projected into docs |

## 7. Discussion Scratchpad Workflow

Use a discussion scratchpad for multi-round shaping.

Lifecycle:

```txt
Open -> Active -> Stabilizing -> Promoting -> Drained -> Delete/Archive
```

Rules:

- Mark it as non-canonical.
- Capture questions, hypotheses, evidence, proposals, tentative decisions, and
  promotion targets.
- Promote settled content into the right canonical document.
- Replace promoted content with a pointer or remove it from the scratchpad.
- Delete after draining by default.
- Archive only when the discussion itself has long-term diagnostic or rationale
  value.

Promotion targets:

- Current truth -> spec.
- Full intended direction -> vision.
- Settled intent that is deferred or simplified in implementation -> intent
  preservation ledger.
- Design rationale or boundary -> architecture.
- Mandatory precision -> contract.
- Choice and rationale -> decision.
- Proof -> verification.

## 8. Intent Preservation

Use an intent preservation ledger when an area has a full design direction that
will be implemented through smaller, simpler slices.

The ledger protects against a common failure mode: an agent later reads only the
simplified slice, mistakes it for the final intended shape, and extends the
system from that reduced form. The result is patchwork that drifts away from
the original vision.

Vision and intent ledger work together:

| Document | Role |
|---|---|
| Vision | States the full intended direction and why it matters. |
| Intent preservation ledger | Tracks which parts of that intent are implemented, deferred-preserved, superseded, rejected, or still unknown. |
| Spec | States what is currently true. |
| Architecture | Explains the accepted design shape and trade-offs. |
| Verification | Proves whether current implementation matches the claim. |

Ledger entries should include:

| Field | Meaning |
|---|---|
| `ID` | Stable area-scoped id, such as `AC-I004` or `HI-I002`. |
| `Original intent` | The full design intent that must not be lost. |
| `Source` | Vision, discussion, decision, or older source document. |
| `Status` | `implemented`, `partial`, `deferred-preserved`, `accepted-not-implemented`, `superseded`, `rejected`, or `unknown`. |
| `Current slice` | What the current simplified implementation actually covers. |
| `Must not preclude` | What future evolution must remain able to do. |
| `Revisit trigger` | Concrete condition that should reopen the intent. |
| `Proof / evidence` | Links to implementation, verification, or decision evidence. |

Rules:

- A simple implementation does not shrink the vision by itself.
- Omission from a phase does not mean rejection.
- Mark a preserved intent `superseded` or `rejected` only with explicit human
  decision and rationale.
- Every implementation plan that narrows a vision should include an intent
  traceability table and a must-not-preclude check.
- Keep the ledger close to vision: platform-wide at
  `docs/platform/intent-preservation-ledger.md`, area-specific at
  `docs/platform/<area>/intent-preservation-ledger.md`.

## 9. Subcomponent Structure

Use subcomponent structure when one area contains multiple child components with
their own ownership, contracts, verification, or implementation status.

An area can represent a whole platform component. A subcomponent is a child
inside that area. Subcomponents must make the area easier to understand; they
must not hide cross-area authority or create a second source of truth.

Default shape:

```txt
docs/platform/<area>/
  README.md
  vision.md
  intent-preservation-ledger.md
  spec.md
  subcomponents/
    README.md
    <subcomponent>/
      README.md
      spec.md
      architecture/
      contracts/
      verification/
      decisions/
      history/
```

Rules:

- Every large area README should include a `Subcomponent Map`, even when
  subcomponents do not yet have their own directories.
- Create a subcomponent directory only when the child has enough independent
  behavior, contracts, proof, or lifecycle to justify local navigation.
- Area-level `vision.md` and `intent-preservation-ledger.md` remain the parent
  direction. A subcomponent may have its own vision/ledger only when its intent
  is large enough to drift independently.
- Area-level `spec.md` summarizes current area behavior and links to
  subcomponent specs; it does not duplicate every subcomponent detail.
- Subcomponent docs must link back to the parent area README and to the relevant
  `docs/platform/component-boundary.md` entry when read from
  this governance doc; inside area docs use the correct relative path.
- Cross-area contracts stay at the owning area or platform contract surface;
  subcomponent contract docs can own local obligations but must link to the
  cross-area owner.
- If a subcomponent changes parent/child component boundaries, update
  `docs/platform/component-boundary.md`.

## 10. Writing Method

Each document must have exactly one H1 heading, and that H1 is the document
title. All document sections start at H2. Do not use H1 for numbered sections,
subsections, banners, or visual grouping.

Maintained canonical docs should use numbered section headings:

```txt
## 1. Current Summary
## 2. Scope
### 2.1. In Scope
### 2.2. Out Of Scope
```

Numbering makes sections easier to cite in reviews, discussions, decisions,
and migration notes. Keep numbers stable when possible; when a document is
heavily rewritten, clarity is more important than preserving old numbers.

Discussion scratchpads should also use numbered headings once they stabilize,
but raw discussion logs may remain chronological and unnumbered.

## 11. Linking Discipline

Use links to preserve the reading graph.

- Area README links to spec, architecture, contracts, verification, active
  proposals/discussions, and related areas.
- Area README links to its subcomponent map and child component portals.
- Subcomponent README links to parent area README, parent spec, local spec,
  local contracts, local verification, and relevant boundary entries.
- Spec links to area README, owned/consumed contracts, architecture,
  verification, and relevant platform laws.
- Architecture links to affected specs, contracts, decisions, and proof.
- Contract links to owner, consumers, implementation/source when applicable,
  tests/proof, and compatibility notes.
- Decision links to affected docs, evidence, and supersession.
- Verification links to the claim it proves and any known limitations.
- A backticked repo-root path in a current-state doc names a file that exists.
  When the file is gone, say so and pin the commit that removed it; doc-health
  fails on any other dead path (history, decision and verification docs record
  past state and are exempt).

Related-file rule:

- `Related:` in metadata is for quick scanning and machine-readable path hints.
- Renderable related-file links belong in the document body.
- Prefer relative markdown links so docs remain readable after checkout moves,
  rendered previews, and future path migrations.
- Use typed relationship labels such as `defines`, `constrains`,
  `evidenced by`, `supersedes`, `consumes`, or `source during migration`.
- If a related file is planned but not created yet, mark it explicitly as
  `planned` instead of leaving an unclickable or broken path.

Component-boundary discipline:

- Any doc change that creates, removes, renames, splits, merges, or reassigns a
  component must check `docs/platform/component-boundary.md`.
- Any design change that moves ownership of a state write, runtime authority,
  decision, cross-area contract, or parent/child component relationship must
  update `docs/platform/component-boundary.md` or its current detailed source.
- If the component boundary does not change, record `No component-boundary
  change` in the implementation alignment table, verification note, discussion
  summary, or PR note.
- Area docs should link to the relevant component-boundary entry whenever the
  area owns or consumes a cross-area boundary.

Prefer typed relationships where useful:

```txt
defines
constrains
implements
explains
evidenced_by
supersedes
consumes
```

## 12. Framework Use

fgOS uses a native documentation model.

- Diataxis applies to `docs/user/**`.
- Google developer style influences clarity, directness, and scan-friendly
  writing.
- OKF-like ideas influence typed metadata, indexes, and git-readable knowledge.

These influences do not replace fgOS authority and provenance rules.

## 13. Migration Rule

Do not bulk-move old docs before classifying them by type, authority, lifecycle,
provenance, and claim ownership. Content may be transformed and reviewed one
area at a time, but the authorized migration program must declare whether
promotion is per-area or repository-wide; transformation order alone never
changes authority.

Each area portal records its current canonical owners. The
[former switchboard](documentation/history/switchboard.md) records migration evidence and links,
not a second source of ownership.
One claim has one canonical owner and prose is never dual-authored (sections 5 and 8).
Partial or proposed material does not outrank the declared canonical owner, and readers must surface
conflicts rather than infer authority from path or date. Any redirect/stub must be
explicitly read-only and temporary. The repository-wide normalization and
alias-based retirement model is documented in
`docs/platform/proposals/documentation-system-unification.md` as the design record; that record does not independently change
current authority.

## 14. Related Files

| Relationship | File |
|---|---|
| documentation portal | [docs-portal.md](documentation/operations/portals/docs-portal.md) |
| reader routing | [reading-map.md](../reading-map.md) |
| migration evidence switchboard | [switchboard.md](documentation/history/switchboard.md) |
| migration authoring rules (history) | [migration-authoring-rules.md](documentation/history/migration-authoring-rules.md) |
| platform portal | [platform/README.md](README.md) |
| source design discussion | Historical source: `docs/architect/documentation-system-design.md` at `23fb220e309f82998a62ae4e62727bc405515035`; live holder: [documentation-system-design.md](documentation/architecture/documentation-system-design.md) |

## Source Metadata

Carriage note: the complete original source header is historical provenance; its accepted status describes that source.

```txt
Document type: Governance
Audience: Human reviewer, architect, maintainer, agent
Purpose: Define fgOS documentation types, authority, lifecycle, provenance, and placement
Design status: Accepted
Implementation: Partial
Provenance: Promoted from `docs/architect/documentation-system-design.md`
Writer type: Human + agent coauthor
Canonical for: fgOS documentation governance
Use this when: Creating, reviewing, moving, or promoting maintained documentation
Do not use this for: Current product behavior or implementation detail
Last reviewed: 2026-09-25
Related:
- `docs/reading-map.md`
- `docs/platform/documentation/history/switchboard.md`
- `docs/platform/documentation/history/migration-authoring-rules.md`
- `docs/platform/README.md`
- `docs/platform/documentation/architecture/documentation-system-design.md`
```

## Decision scope to holder table

Decision narratives live under `docs/platform/` in each owning area.
`docs/platform/<area>/decisions/`. RUL ids belong to the exact area/subcomponent
`spec.md` listed below. Scope remains free text, persisted unchanged; old scope
strings do not get renamed in historical decisions. The generated
`docs/decisions/index.md` remains at its retained path.

<!-- generated:component-authority:governance-holder-table -->
<!-- rendered from packages/component-authority/model/ by `fgos coding authority render`; edit the model, never this block -->

| Scope (id and ASCII aliases) | Read first | Narrative home |
| --- | --- | --- |
| agent-confinement<br>decision-kind:agent-confinement<br>confinement-authority<br>agent-isolation-sandboxing<br>bwrap-confinement-driver<br>agent guardrails | `docs/platform/agent-confinement/spec.md` | `docs/platform/agent-confinement/decisions/` |
| agent-context-engine<br>agent-rule-store<br>rule-store | `docs/platform/agent-context-engine/spec.md` | `docs/platform/agent-context-engine/spec.md` |
| agent-mailbox<br>peer-agent-mailbox<br>inter-agent-messaging | `docs/platform/agent-mailbox/spec.md` | `docs/platform/agent-mailbox/spec.md` |
| agent-protocol<br>per-cli-protocol-adapter<br>agent-cli-protocol | `docs/platform/agent-protocol/spec.md` | `docs/platform/agent-protocol/spec.md` |
| agent-start-context<br>start-context<br>start-text composer<br>agent context manager | `docs/platform/agent-start-context/spec.md` | `docs/platform/agent-start-context/spec.md` |
| canonical-json<br>rfc-8785-bytes<br>canonical-json-encoding | `docs/platform/component-boundary.md` | `docs/platform/component-boundary.md` |
| choice<br>choose<br>choice-model<br>system-one-choice | `docs/platform/choice/spec.md` | `docs/platform/choice/spec.md` |
| choice-clef<br>clef-adapter | `docs/platform/choice/spec.md` | `docs/platform/choice/spec.md` |
| choice-event-log<br>choice-decision-log | `docs/platform/choice/spec.md` | `docs/platform/choice/spec.md` |
| coding-domain<br>Coding Domain Component<br>agent planning module | `docs/platform/component-boundary.md` | `docs/platform/component-boundary.md` |
| coding-pack<br>fgos-coding<br>coding domain pack | `docs/platform/component-authority/spec.md` | `docs/platform/component-authority/spec.md` |
| component-authority<br>ownership-registry<br>authority-ledger<br>decision-kind:component-authority<br>architecture-map<br>architecture gate<br>layering check | `docs/platform/component-authority/spec.md` | `docs/platform/component-authority/spec.md` |
| component-authority-adapters<br>authority adapters | `docs/platform/component-authority/spec.md` | `docs/platform/component-authority/spec.md` |
| config<br>configuration-system<br>effective-config | `docs/platform/config/spec.md` | `docs/platform/config/spec.md` |
| containment-port<br>process-domain-port<br>attempt-containment-port | `docs/platform/process/spec.md` | `docs/platform/process/spec.md` |
| convention<br>path-convention<br>artifact-convention | `docs/platform/convention/spec.md` | `docs/platform/convention/spec.md` |
| doc-writer-door<br>write-door<br>documentation-write-door-skill<br>doc-write-procedure | `docs/platform/documentation/subcomponents/doc-writer-door/spec.md` | `docs/platform/documentation/subcomponents/doc-writer-door/spec.md` |
| document-identity<br>document-identity-axes<br>locate-before-write-search<br>doc locate<br>locate port<br>locate crate<br>learning-docs-registry<br>enduser-docs-authoring<br>decision-kind:enduser-docs-authoring<br>enduser-docs-author<br>enduser-docs-index<br>decision-kind:enduser-docs-index<br>enduser-docs-tag-index<br>Knowledge, Learning, And Documentation Registry<br>Learning, Knowledge, And Documentation Registry<br>agent memory system | `docs/platform/documentation/subcomponents/document-identity/spec.md` | `docs/platform/documentation/subcomponents/document-identity/spec.md` |
| documentation<br>platform-documentation-tree<br>maintained-docs-corpus | `docs/platform/documentation/spec.md` | `docs/platform/documentation/spec.md` |
| domain-components<br>Domain Components And Extension Layer | `docs/platform/component-boundary.md` | `docs/platform/component-boundary.md` |
| domain-registry-loader<br>Domain Registry And Definition Loader | `docs/platform/component-boundary.md` | `docs/platform/component-boundary.md` |
| durable-file<br>atomic file write<br>durable-atomic-file<br>atomic-write-door | `docs/platform/component-boundary.md` | `docs/platform/component-boundary.md` |
| execution-core<br>execution-engine-unit<br>unit-run-posture<br>fgos-run-door<br>Dispatch And Execution Engine<br>agent execution engine<br>dispatch-transport<br>Dispatch Transport & Confinement | `docs/platform/runner/spec.md` | `docs/platform/runner/spec.md` |
| executor-model<br>executor-registry-model<br>executor-derived-facts<br>agent tool registry | `docs/platform/runner/contracts/executor-model.md` | `docs/platform/runner/contracts/executor-model.md` |
| fgos-gateway<br>fgos Gateway<br>herdr-web-dashboard<br>ui-spec | `docs/platform/herdr-web-dashboard/spec.md` | `docs/platform/herdr-web-dashboard/spec.md` |
| fgosd<br>machine daemon | `docs/platform/fgosd/spec.md` | `docs/platform/fgosd/spec.md` |
| fleet-coordination<br>remote queries and commands | `docs/platform/fleet-coordination/spec.md` | `docs/platform/fleet-coordination/spec.md` |
| git<br>git-foundation<br>typed-git-operations | `docs/platform/git/spec.md` | `docs/platform/git/spec.md` |
| graph<br>directed-graph-facts<br>dependency-graph-cycles | `docs/platform/graph/spec.md` | `docs/platform/graph/spec.md` |
| group-thinking<br>Group-Thinking pack and skill<br>Group-Thinking Protocol Pack<br>fgos-group-thinking | `docs/platform/component-boundary.md` | `docs/platform/component-boundary.md` |
| herdr-transport<br>Herdr transport | `docs/platform/herdr-web-dashboard/spec.md` | `docs/platform/herdr-web-dashboard/spec.md` |
| holder-lock<br>holder-lock-authority<br>kernel-resource-locks | `docs/platform/holder-lock/spec.md` | `docs/platform/holder-lock/spec.md` |
| host-runtime<br>host runtime<br>host-invocation-routing | `docs/platform/host-invocation-routing/spec.md` | `docs/platform/host-invocation-routing/spec.md` |
| host-surface<br>Host And Surface Layer | `docs/platform/README.md` | `docs/platform/README.md` |
| human-gate<br>human gate door<br>gate-bypass level | `docs/platform/human-gate/spec.md` | `docs/platform/human-gate/spec.md` |
| identity<br>writer-identity<br>machine-identity-mint | `docs/platform/identity/spec.md` | `docs/platform/identity/spec.md` |
| land<br>land door<br>fgos land<br>trunk transaction | `docs/platform/land/spec.md` | `docs/platform/land/spec.md` |
| launch-gate<br>agent-launch-gate<br>gate-process-root | `docs/platform/run-supervisor/spec.md` | `docs/platform/run-supervisor/spec.md` |
| machine-link<br>machine link<br>machine bridge | `docs/platform/machine-link/spec.md` | `docs/platform/machine-link/spec.md` |
| message-bus | `docs/platform/message-bus/spec.md` | `docs/platform/message-bus/spec.md` |
| observe<br>decision-kind:observe<br>observability-telemetry<br>friction-repository<br>scorecard-metrics<br>agent feedback loop | `docs/platform/observe/spec.md` | `docs/platform/observe/decisions/` |
| packaging-distribution<br>decision-kind:packaging-distribution<br>distribution<br>setup-doctor-distribution<br>release-distribution<br>Setup, Doctor, And Distribution Health | `docs/platform/packaging-distribution/spec.md` | `docs/platform/packaging-distribution/decisions/` |
| platform-foundations<br>platform-foundations-laws<br>core-platform-laws | `docs/platform/platform-foundations.md` | `docs/platform/platform-foundations.md` |
| process<br>Process Facts & Control | `docs/platform/process/spec.md` | `docs/platform/process/spec.md` |
| project-direction<br>strategic themes<br>vision and mission<br>strategic-theme | `docs/platform/project-direction/spec.md` | `docs/platform/project-direction/spec.md` |
| questions<br>decision-kind:questions<br>owner-question-lifecycle<br>decision-question-store | `docs/platform/questions/spec.md` | `docs/platform/questions/spec.md` |
| resource-referee<br>unit-resource-referee<br>resource-claim-referee | `docs/platform/resource-referee/spec.md` | `docs/platform/resource-referee/spec.md` |
| run-result<br>Run Result Evaluator | `docs/platform/runner/spec.md` | `docs/platform/runner/spec.md` |
| run-supervisor<br>attempt-supervisor<br>supervisor-process | `docs/platform/run-supervisor/spec.md` | `docs/platform/run-supervisor/spec.md` |
| runner<br>decision-kind:runner<br>runner-orchestration-paths<br>execution-runner-top | `docs/platform/runner/spec.md` | `docs/platform/runner/decisions/` |
| scheduler<br>one pulse<br>job table<br>due entries | `docs/platform/scheduler/spec.md` | `docs/platform/scheduler/spec.md` |
| seat-binding<br>agent-seat-ranking<br>seat-tier-ladder<br>agent model interface | `docs/platform/seat-binding/spec.md` | `docs/platform/seat-binding/spec.md` |
| secrets<br>credentials-secrets-vault<br>secret-token-store | `docs/platform/secrets/spec.md` | `docs/platform/secrets/spec.md` |
| semantic-search<br>search space<br>search-space<br>search spaces<br>pkm<br>pkm link<br>semantic index | `docs/platform/semantic-search/spec.md` | `docs/platform/semantic-search/spec.md` |
| session-host<br>session-placement-host<br>session-front-start | `docs/platform/session-host/spec.md` | `docs/platform/session-host/spec.md` |
| session-rotation<br>session-rotation-mechanics<br>session-rotate-handoff | `docs/platform/session-host/spec.md` | `docs/platform/session-host/spec.md` |
| store<br>git-event-streams | `docs/platform/store/spec.md` | `docs/platform/store/spec.md` |
| store-core<br>store kernel | `docs/platform/store/spec.md` | `docs/platform/store/spec.md` |
| store-git<br>store git adapter | `docs/platform/store/spec.md` | `docs/platform/store/spec.md` |
| store-open<br>store opening | `docs/platform/store/spec.md` | `docs/platform/store/spec.md` |
| store-sqlite<br>store SQLite adapter | `docs/platform/store/spec.md` | `docs/platform/store/spec.md` |
| supervision<br>project-supervision<br>plan-lane-pool<br>agent orchestration layer | `docs/platform/supervision/spec.md` | `docs/platform/supervision/spec.md` |
| terminal-control<br>pane-allocation-control<br>multiplexer-driver | `docs/platform/terminal-control/spec.md` | `docs/platform/terminal-control/spec.md` |
| work-item<br>work-state<br>work item record<br>decision-kind:work-state | `docs/platform/work-state/spec.md` | `docs/platform/work-state/decisions/` |
| workflow<br>workflow-guide-ledger<br>admission-ledger-case<br>agent-coordination | `docs/platform/workflow/spec.md` | `docs/platform/workflow/spec.md` |
| write-scope<br>path-write-scope<br>scope-overlap-checker | `docs/platform/write-scope/spec.md` | `docs/platform/write-scope/spec.md` |
| yaml-document<br>lossless-yaml-doc<br>yaml-document-parser | `docs/platform/yaml-document/spec.md` | `docs/platform/yaml-document/spec.md` |
<!-- /generated:component-authority:governance-holder-table -->

For split runner rules use
`docs/platform/runner/subcomponents/h-6979005beaf7/spec.md#business-rules`;
for prior runner narratives use
`docs/platform/runner/decisions/h-36d872fbb0e5.md`. The area portal resolves
the narrower contract when a scope spans more than one holder. Narrative write homes are declared destinations, not claims that directories
already exist; create one on the first approved narrative write. This table
does not create a second store or promote candidate holders.
