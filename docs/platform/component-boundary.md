# Component Boundary

```txt
Document type: Platform architecture anchor
Audience: Human reviewer, architect, maintainer, design-shaping agent
Purpose: Track the whole-system component and authority boundary map
Design status: Draft
Canonical: Yes, after review
Owner: Platform documentation
Last reviewed: 2026-10-21
Related:
- Historical source: `docs/architect/component-boundary/README.md` at `2636ba229a054750a370bf5c2e9b83f27492bf3d`
- docs/platform/component-boundary.md#fgos-component-boundary-advisory
- docs/platform/component-authority/spec.md
- docs/platform/README.md
Implementation: Partial
Provenance: Source corpus `docs/architect/component-boundary` at `947dc310396071a4d530216d5c06d05993d63bf5`; the imported sections below name their individual source files.
Writer type: Original writer attribution not recorded; retained source provenance
Canonical for: The stated document scope; source implementation limits remain explicit
Use this when: Track the whole-system component and authority boundary map
Do not use this for: Authority beyond the declared scope or implementation truth without the cited verification
Supersedes: The mapped source location; source provenance is retained
Superseded by: None recorded
```

## 1. Purpose

This document is the platform-wide anchor for component boundaries.

It answers:

- which major components exist;
- which parent/child responsibilities belong together;
- which component owns a decision or state write;
- which areas depend on each other through explicit contracts;
- when a design changes the whole-system boundary map.

## 2. Current Source During Migration

The current detailed source remains:

| Source | Role |
| --- | --- |
| `docs/platform/component-boundary.md` | Reading portal for the existing component-boundary architecture package. |
| [#fgos-component-boundary-advisory](#fgos-component-boundary-advisory) | Advisory map of components, bounded contexts, and authority boundaries. |
| [component-authority/spec.md](component-authority/spec.md) | Accepted component-authority structural model (ownership, doors, contracts). |

Until this anchor is fully promoted, use those sources for detail and update this file as the stable entry point.

## 3. Update Rule

Any design discussion or documentation rewrite must check this boundary map when it changes:

- a platform component;
- a parent/child component relationship;
- ownership of a state write, decision, runtime authority, or contract;
- a cross-area dependency;
- the boundary between platform core, platform support, the Domain component group, host surface, or extension/plugin components.

If the boundary changes, update this document or the current detailed source listed above. If it does not change, record `No component-boundary change` in the implementation alignment, verification note, discussion summary, or PR note.

## 4. Current High-Level Components

This section is generated from the structural model at `packages/component-authority/model/`: one row per component and subcomponent, with what it owns, what it must not own, how many door rows name it, and where to read more. Do not edit the block by hand; edit the model (the YAML files) and run `fgos coding authority render`. The long-form role narrative of each component lives in the area spec the row points at.

Two words keep a fixed meaning here. A module is a packaging unit: a crate, a package or a directory. A component is an ownership unit: it owns what its row says and answers for it. Every module belongs to exactly one component, which `paths` in the model records and a test checks; the model has no module rows. "Layer" is never used alone: say which layering is meant (`hexagon`, `stack`, `orchestration-ring` or `domain-scope`), which `architecture-map.md` defines.

<!-- generated:component-authority:component-boundary -->
Ownership rows, one per component and subcomponent, sorted by id. <!-- rendered from packages/component-authority/model/ by `fgos coding authority render`; edit the model, never this block -->

| Component | Parent | Hexagon | Stack | Orchestration ring | Status | Owns | Must not own | Doors | Owner doc | Source links |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `agent-confinement` | — | infra | T5-execution | none | live | agent confinement enforcement; bwrap isolation driver; private home hiding | unit execution loop; work lifecycle | 1 | `docs/platform/agent-confinement/spec.md` | `docs/platform/agent-confinement/`, `packages/execution/engine/src/confinement/` |
| `agent-context-engine` | — | infra | T3-event | none | live | rule unit schema and states; when: key registry; composition of rules and the effective set with its digest; write-time checks of a rule | selection of rules for a start; writing host files and the projection ledger | 1 | `docs/platform/agent-context-engine/spec.md` | `packages/agent-context-engine/`, `docs/platform/agent-context-engine/` |
| `agent-mailbox` | — | domain | T4-agent-runtime | none | live | agent mailbox delivery and head registration | writer identity; process liveness | 1 | `docs/platform/agent-mailbox/spec.md` | `packages/mailbox/`, `docs/platform/agent-mailbox/` |
| `agent-protocol` | — | infra | T3-event | none | live | agent CLI output parsing and protocol status mapping | terminal control; executor launch | 0 | `docs/platform/agent-protocol/spec.md` | `packages/agent-protocol/`, `docs/platform/agent-protocol/` |
| `agent-start-context` | — | infra | T3-event | none | live | selection of rules for a start; start facts and their live values; payload and contributor placement; per-delivery byte budget; the per-start record | rule storage and the when: key registry; spawning a session or delivering text to it; writing host files and the projection ledger | 1 | `docs/platform/agent-start-context/spec.md` | `packages/agent-start-context/`, `docs/platform/agent-start-context/` |
| `canonical-json` | — | kernel | T0-native | none | live | RFC 8785 canonical JSON serialization | json parsing outside canonical form | 1 | `docs/platform/component-boundary.md` | `packages/canonical-json/` |
| `coding-domain` | `domain-components` | use-case | T7-domain | none | live | coding domain policies, worktree isolation doctrine, merge/catchup, code verification doctrine; the pre-land verification a code branch passes before `fgos land` (domains/coding/AGENTS.md) and the verify config namespace (core/config-standard/verify.yaml, core/config-schema/verify.schema.yaml); product/design, cook, bugfix, and small-change policies; repo scope, footprint, worktree/branch/isolation; merge/catchup, technical approval; coding evidence adapters | generic Work lifecycle; generic Agent Coordination runtime; direct executor launch; final confidence outside Run Result Evaluator | 0 | `docs/platform/component-boundary.md` | `domains/coding/` |
| `coding-pack` | `coding-domain` | entry | T7-domain | none | live | the pack manifest domains/coding/pack.yaml: verbs, sub-verbs, flags, permission rows and the config key of the generated files (generatedFiles); the fgos-coding binary: argument checks against the manifest, project root, and the call into each verb; test selection, verification and evidence: `fgos coding test` (the dependency map, the change's reach, the runs) and `fgos coding verify` (the project's declared checks and the evidence keyed by tree); the plan contract check: `fgos coding plan check` and every rule of the plan contract, the fast-lane smallness rule included (domains/coding/rust/src/plan/) | routing a verb to a pack (owned by host-surface: apps/fgos/src/pack_exec.rs); the component authority model and its rules (owned by component-authority) | 0 | `docs/platform/component-authority/spec.md` | `domains/coding/pack.yaml`, `domains/coding/rust/`, `domains/coding/rust/src/authority/mod.rs`, `domains/coding/rust/src/authority/verb.rs` |
| `component-authority` | — | domain | T7-domain | none | live | who owns what: components, subcomponents, doors, contract index, file-to-component mappings; single structural model at packages/component-authority/model/; locate and declare doors for structural registration; the `fgos coding authority` verb of the coding pack: locate, model, declare, render and check | contract contents (owned by providing components); runtime agent confinement (owned by Agent Confinement Authority); business rules and RULs (owned by individual area specs); L1-L10 platform laws and design principles (owned by platform foundations); decision records and historical narratives (owned by individual area specs) | 0 | `docs/platform/component-authority/spec.md` | `domains/coding/rust/src/authority/`, `domains/coding/rust/tests/authority_check_edges.rs`, `domains/coding/rust/tests/authority_check_rules.rs`, `domains/coding/rust/tests/authority_check_score.rs`, `domains/coding/rust/tests/authority_check_verb.rs`, `domains/coding/rust/tests/authority_model_checks.rs`, `domains/coding/rust/tests/authority_verb.rs`, `packages/component-authority/`, `docs/platform/component-authority/` |
| `component-authority-adapters` | `component-authority` | infra | T7-domain | none | live | the ports' implementations the authority verb wires: checkout, backlog rows, model directory, score store, host approvals | the model and its rules (owned by component-authority) | 0 | `docs/platform/component-authority/spec.md` | `domains/coding/rust/src/authority/git.rs`, `domains/coding/rust/src/authority/model_dir.rs`, `domains/coding/rust/src/authority/rows.rs`, `domains/coding/rust/src/authority/score.rs`, `domains/coding/rust/src/host.rs` |
| `config` | — | infra | T1-identity | none | live | configuration files, schemas, and effective config snapshot | secrets storage; lock implementations; yaml parsing | 4 | `docs/platform/config/spec.md` | `packages/config/rust/`, `packages/config/` |
| `containment-port` | `process` | infra | T0-native | none | live | containment port contract and process domain guarantees | attempt envelope; run supervisor process | 2 | `docs/platform/process/spec.md` | `packages/process/contracts/`, `packages/process/rust/src/containment/` |
| `convention` | — | domain | T1-identity | none | live | artifact placement rules; path conventions and slugs; convention check | filesystem operations; state store writes | 1 | `docs/platform/convention/spec.md` | `packages/convention/rust/`, `packages/convention/` |
| `document-identity` | `documentation` | domain | T8-delivery | none | live | document axis model, locate before write, and claim units; locate port (packages/documentation/rust); its search runs through semantic-search, space doc-locate; fgos doc locate sub-verb (wiring apps/fgos/src/wiring/doc_locate.rs); Observe kind fgos.doc.locate (packages/documentation/rust/observe-kinds.json); knowledge registry and resolution; retrospective learning and doc indexing; retrospective knowledge capture; doc slot/topic registry, projections, traces; end-user docs index; learning outputs | convention placement; doc checks; the search engine link, index databases, index lifecycle and the embedding model (semantic-search is the search door) | 0 | `docs/platform/documentation/subcomponents/document-identity/spec.md` | `docs/platform/documentation/subcomponents/document-identity/`, `packages/documentation/` |
| `documentation` | — | domain | T8-delivery | none | designed | documentation architecture and maintained corpus | runtime state mutation; code execution | 0 | `docs/platform/documentation/spec.md` | `docs/platform/documentation/` |
| `domain-components` | — | use-case | T7-domain | none | live | domain-specific workflows, skills, task specs, and doctrine | generic runner primitives; state store kernel | 0 | `docs/platform/component-boundary.md` | `domains/` |
| `domain-registry-loader` | — | infra | T7-domain | none | live | runtime definition registry, domain and workflow loader, workflow definition validation; workflow/stage/operation declarations, task-spec/skill references, roles; workflow definition validation/projection | runtime session state; Work lifecycle writes; dispatch target choice; evidence confidence; setup/distribution config authority | 1 | `docs/platform/component-boundary.md` | `scripts/build-domain-registry.mjs`, `scripts/lib/domain-dirs.mjs` |
| `durable-file` | — | infra | T0-native | none | live | atomic and durable file write primitives, fsync | file contents; lock acquisition | 1 | `docs/platform/component-boundary.md` | `packages/durable-file/` |
| `event-store` | — | infra | T3-event | none | live | event sealing, refs/fgos/* publication; event streams and causal ordering | event schema definitions; business projection logic | 2 | `docs/platform/event-store/spec.md` | `packages/event-store/rust/`, `packages/event-store/`, `docs/platform/event-store/` |
| `execution-core` | — | infra | T5-execution | dispatcher | live | unit run execution loop; run admission and settlement; posture enforcement; Run creation; in-process Run mechanism; dispatch planning and launch; executor adapter invocation; confinement request assembly; Assignment-to-DispatchPlan resolution; governance/egress; launch, timeout, cancellation, retry attempt metadata | seat ranking; work lifecycle; git merge; Semantic operation choice; evidence confidence; coding merge/approval | 18 | `docs/platform/runner/spec.md` | `packages/execution/engine/`, `packages/execution/rust/`, `packages/execution/` |
| `executor-model` | `execution-core` | infra | T5-execution | dispatcher | live | executor model and derived facts; executor doctor judgments | seat ranking; dispatch launch | 2 | `docs/platform/runner/contracts/executor-model.md` | `docs/platform/runner/contracts/`, `packages/execution/rust/src/executor_model.rs` |
| `fgos-gateway` | — | entry | T9-surface | surface | live | REST API, MCP gateway, embedded web dashboard bundle | transport internals; in-process runner | 1 | `docs/platform/herdr-web-dashboard/spec.md` | `apps/fgos-gateway/` |
| `git` | — | infra | T2-workspace | none | live | git repository operations; worktree allocation and removal; refs management and publication; main-checkout mass-delete verdict | work lifecycle semantics; event stream interpretation | 8 | `docs/platform/git/spec.md` | `packages/git/rust/`, `packages/git/`, `scripts/git-one-door-scan.mjs`, `scripts/lib/git-spawn-match.mjs` |
| `graph` | — | kernel | T0-native | none | live | directed graph analysis, cycle detection, topological sorting | domain-specific graph models | 0 | `docs/platform/graph/spec.md` | `packages/graph/` |
| `group-thinking` | — | use-case | T7-domain | none | live | group-thinking protocol definitions, public request and replay adapters; versioned data-first protocol pack definitions; fgos-group-thinking skill; selects an explicit registered protocol, builds a public request, launches/resumes through coordination surfaces, renders public replay/evidence | session state mutation; terminal authority; visibility legality; aggregation validity; dispatch; Work lifecycle; hidden protocol semantics in prompts/adapters; Group-thinking runtime logic; hidden actor/topology changes; context grants; aggregate validation; specialist authorization; Work/git mutation | 0 | `docs/platform/component-boundary.md` | `core/skills/fgos-group-thinking/` |
| `herdr-transport` | — | infra | T1-identity | none | live | the dashboard reader over fgos JSON verbs: the owner-question source port, its row type, the fgos command builder and dashboard settings, used by herdr-dashboard and apps/fgos-gateway | assignment lifecycle decisions | 0 | `docs/platform/herdr-web-dashboard/spec.md` | `packages/herdr-fgos-common/rust/` |
| `holder-lock` | — | infra | T1-identity | none | live | kernel locks and lock scopes; main checkout mutex; lock registry | writer identity; state store transaction semantics | 12 | `docs/platform/holder-lock/spec.md` | `packages/holder-lock/rust/`, `packages/holder-lock/` |
| `host-runtime` | — | kernel | T0-native | none | live | host command routing and its hand-edited route and manifest contracts; host exit codes; operation provider routing | the verbs themselves; runtime lifecycle truth | 4 | `docs/platform/host-invocation-routing/spec.md` | `packages/host-runtime/` |
| `host-surface` | — | entry | T9-surface | surface | live | CLI/API/plugin/gateway/Herdr/webhook/chat entrypoints; auth, envelopes, visibility; process control, operator diagnostics; cli command dispatch; top-level verb routing; cli IO and exit codes | Work truth; CoordinationSession truth; dispatch governance; evidence confidence; engine lifecycle truth; state store writes; lock acquisition outside doors | 26 | `docs/platform/README.md` | `apps/fgos/`, `apps/fgctl/` |
| `human-gate` | — | domain | T3-event | none | live | gate decision and gate grant; enforcement at guarded steps; whether a recorded answer grants a gate; granting a subject with no ask | the question record; work item status; recording an answer | 0 | `docs/platform/human-gate/spec.md` | `packages/human-gate/`, `docs/platform/human-gate/` |
| `identity` | — | infra | T1-identity | none | live | writer identity minting and verification; machine and project id minting; launcher env scrub | lock authority; claim authority | 2 | `docs/platform/identity/spec.md` | `packages/identity/rust/`, `packages/identity/` |
| `land` | — | use-case | T8-delivery | launcher | live | the land door: commits an accepted change to the trunk through the git and lock ports; the base-overlap refusal; the land attempt record (`fgos.land.attempt`) | work item records and their renders (owned by work-item); plan, backlog and discussion files; verification: tests, gates, regenerate, plan contract (owned by the producing domain, coding-domain for code); git mutation primitives and the merge-slot lock (owned by git and holder-lock); when to land and the reaction to a refusal (owned by supervision) | 1 | `docs/platform/land/spec.md` | `packages/land/`, `docs/platform/land/` |
| `launch-gate` | `run-supervisor` | infra | T4-agent-runtime | none | live | agent process gate, env scrub application, and hard ceiling enforcement | supervisor adoption; seat assignment | 3 | `docs/platform/run-supervisor/spec.md` | `packages/run-supervisor/rust/src/gate/`, `packages/run-supervisor/rust/src/gate.rs`, `packages/run-supervisor/rust/src/go_pipe.rs`, `packages/run-supervisor/rust/src/go_channel.rs` |
| `observe` | — | infra | T3-event | none | live | friction repository and metrics collection; case lifecycle journals and telemetry; Measurement and scorecard calculation across substrate entities (run, session, executor, case, work); case lifecycle and snapshot journals, written as record kinds through RecordDoor under .fgos/observe/records/; independent friction repository (.fgos/observe/friction/); writer shards; store locks (.fgos/observe/.lock); snapshots; declaring ObservationSource / LegacyFrictionSource traits | work item status mutation; work item status/stage mutation; dispatch governance; RunResult confidence truth; Agent Coordination session lifecycle; direct dispatch governance | 3 | `docs/platform/observe/spec.md` | `packages/observe/rust/`, `packages/observe/`, `docs/platform/observe/` |
| `packaging-distribution` | — | infra | T9-surface | surface | live | packaging, release artifacts, and distribution; doctor readiness registry and check execution; setup and global/project config precedence; config defaults, config merge; install/upgrade/distribution health; required binaries/services/directories; doctor checks/fixes registry | runtime lifecycle truth; state store writes; domain workflow execution; Domain behavior; lifecycle mutation; dispatch or evidence truth | 17 | `docs/platform/packaging-distribution/spec.md` | `packages/distribution/`, `install.sh`, `scripts/install.ps1`, `scripts/fgos-shell-integration.sh`, `docs/platform/packaging-distribution/` |
| `platform-foundations` | — | kernel | T0-native | none | designed | pure foundation utilities; common path and text helpers | domain-specific logic; lifecycle writes; direct process control | 0 | `docs/platform/platform-foundations.md` | — |
| `process` | — | infra | T0-native | none | live | process liveness judgement; process signalling and process domain facts | attempt supervision; run lifecycle; terminal control | 6 | `docs/platform/process/spec.md` | `packages/process/rust/` |
| `questions` | — | domain | T3-event | none | live | owner question shape and states; questions verbs and receipt hook; every answer to a question, a gate's ask included | workflow gates; wake-up of idle asker; whether an answer grants a gate | 0 | `docs/platform/questions/spec.md` | `packages/questions/`, `docs/platform/questions/` |
| `resource-referee` | — | kernel | T0-native | none | live | resource referee evaluation and claim arbitration | resource locking; filesystem state | 0 | `docs/platform/resource-referee/spec.md` | `packages/resource-referee/` |
| `run-result` | — | infra | T5-execution | none | live | Worker result parsing; evidence collection coordination; artifact freshness/provenance checks; confidence decision; RunResult normalization; failure classification for one Assignment Run; run outcome derivation; evidence policy evaluation; result normalization | Executor launch; provider choice; Work lifecycle; session completion policy; domain-specific evidence collection ownership | 0 | `docs/platform/runner/spec.md` | `packages/run-result/`, `packages/execution/rust/src/run_result/` |
| `run-supervisor` | — | infra | T4-agent-runtime | none | live | attempt supervision and receipts; adopt door and cleanup; attempt timeout enforcement; head request socket (a confined head's route to host verbs, head_request.rs); run directory listing (assignment_layout.rs) | terminal pane control; provider selection; work evaluation | 7 | `docs/platform/run-supervisor/spec.md` | `packages/run-supervisor/rust/`, `packages/run-supervisor/`, `docs/platform/run-supervisor/` |
| `runner` | — | use-case | T8-delivery | launcher | live | runner paths and repo locks; agent definitions and rigor rules; cross-flow routing; park/halt behavior; invoking lifecycle verbs and dispatch surfaces | work lifecycle; state store truth | 0 | `docs/platform/runner/spec.md` | `docs/platform/runner/` |
| `seat-binding` | — | infra | T5-execution | dispatcher | live | seat ranking and tier ladder; account assignment policy; executor binding; executor/provider/model/tier/mechanism selection; exactly two routing identities (capability, executor-id); purpose/--for is capability compatibility syntax; job is not a routing identity (ADR-004 (reserved unused job routing identity)) | execution launch; transport; confinement; seat list; Semantic operation choice; Work lifecycle; evidence confidence; coding merge/approval | 0 | `docs/platform/seat-binding/spec.md` | `packages/seat-binding/rust/`, `packages/seat-binding/` |
| `secrets` | — | infra | T1-identity | none | live | secrets storage and credential retrieval | config file parsing | 0 | `docs/platform/secrets/spec.md` | `packages/secrets/` |
| `semantic-search` | — | kernel | T0-native | none | live | pkm linking: the only crate whose manifest names a pkm-* dependency, and the one pkm pin (packages/semantic-search/rust); search space declarations (packages/semantic-search/spaces.v1.json): id, owner, question, door, corpus, threshold, worker and worker idle time of every space; index databases, derived from the space id under .fgos/runtime/search-spaces/<id>/; rebuildable views, never source state; index lifecycle of every space: status, stop, reset and run (fgos search-space), and the worker entry a space runs in; the embedding model check and fetch, the machine model folder, and the semanticSearch config namespace (semanticSearch.modelSource); pkm's licence copies (packages/semantic-search/third-party/pkm) | what a consumer's door ranks or filters; process spawning; a query over several spaces or a merged score across spaces | 1 | `docs/platform/semantic-search/spec.md` | `packages/semantic-search/` |
| `session-host` | — | infra | T3-event | none | live | agent session placement port; direct and terminal adapters; lineage folder of a head | pane allocation record; containment or receipts; identity minting | 1 | `docs/platform/session-host/spec.md` | `packages/session-host/`, `docs/platform/session-host/` |
| `session-rotation` | — | infra | T2-workspace | none | live | session rotation mechanics; session handoff contract | work lifecycle writes; identity minting | 0 | `docs/platform/session-host/spec.md` | `packages/session-host/rust/src/rotation/` |
| `supervision` | — | use-case | T8-delivery | orchestrator | live | project supervisor orchestration; plan admission and the pending footprint widen records; portfolio status and plan lane pool; when a plan lands and the reaction to a land refusal | work item state writes; git mutation primitives and the merge-slot lock (owned by git and holder-lock); the land door (owned by land) | 0 | `docs/platform/supervision/spec.md` | `packages/supervision/`, `core/watcher/`, `core/skills/fgos-supervisor/`, `core/config-standard/supervisor.yaml`, `core/config-standard/watcher.yaml` |
| `terminal-control` | — | infra | T2-workspace | none | live | terminal pane allocation and lifecycle; multiplexer driver port | run supervision; containment; agent protocol | 1 | `docs/platform/terminal-control/spec.md` | `packages/terminal-control/rust/`, `packages/terminal-control/` |
| `work-item` | — | domain | T8-delivery | launcher | live | work item identity, status, and stage; structured item facts as Event Store events; the `fgos backlog` door and the item view and its queries; related refs, context refs, document refs; human gates on an item; plan and discussion claim facts and the `fgos backlog claim` verb; the checkpoint: reverse load, render and landing of its own files (`fgos backlog checkpoint`); the read-only Work observation source over the project stream's Work events | Work's frozen runner claim and return; Work lifecycle verbs; unit execution; assignment membership; git merge and worktree mutation; Agent runtime; executor choice; evidence confidence; coding merge/worktree/technical approval | 0 | `docs/platform/work-state/spec.md` | `packages/work-state/`, `packages/work-item/`, `docs/platform/work-state/`, `scripts/check-decision-citation-drift.mjs` |
| `workflow` | — | infra | T6-workflow | driver | live | workflow guide and case ledger; admission port implementation; reservations and route events | git mutation; work status; locks; unit execution | 4 | `docs/platform/workflow/spec.md` | `packages/workflow/`, `docs/platform/workflow/` |
| `write-door` | `documentation` | domain | T8-delivery | none | designed | documentation write procedure and template enforcement | document identity axes; admission policy | 0 | `docs/platform/documentation/subcomponents/write-door/spec.md` | `docs/platform/documentation/subcomponents/write-door/` |
| `write-scope` | — | kernel | T0-native | none | live | write scope parsing, overlap detection, and set-level collisions | git commit enforcement; filesystem access | 1 | `docs/platform/write-scope/spec.md` | `packages/write-scope/` |
| `yaml-document` | — | kernel | T0-native | none | live | lossless YAML document parsing and modification | config schema validation | 2 | `docs/platform/yaml-document/spec.md` | `packages/yaml-doc/` |
<!-- /generated:component-authority:component-boundary -->

## 5. How To Change

1. Read this anchor and the current detailed component-boundary source.
2. Identify whether the change is component packaging, bounded context, authority boundary, or physical layout.
3. Update the owning area docs.
4. Update this anchor or the detailed source when the whole-system map changes.
5. Link evidence or record `No component-boundary change`.

## 6. Related Files

| Relationship | File |
| --- | --- |
| platform portal | [README.md](README.md) |
| detailed component-boundary source | [#fgos-component-boundary-advisory](#fgos-component-boundary-advisory) |
| component-authority spec | [component-authority/spec.md](component-authority/spec.md) |
| packaging-distribution area | [packaging-distribution/README.md](packaging-distribution/README.md) |
| observe component | [observe/spec.md](observe/spec.md) |
| supervision component (planned) | [supervision/spec.md](supervision/spec.md) |
| process facts & control component | [process/spec.md](process/spec.md) |
| holder-lock component | [holder-lock/spec.md](holder-lock/spec.md) |
| git component | [git/spec.md](git/spec.md) |
| yaml document component | [yaml-document/spec.md](yaml-document/spec.md) |
| config component | [config/spec.md](config/spec.md) |
| run supervisor, launch gate and containment port | [run-supervisor/spec.md](run-supervisor/spec.md) |
| workflow guide, case and admission | [workflow/spec.md](workflow/spec.md) |
| agent protocol | [agent-protocol/spec.md](agent-protocol/spec.md) |
| agent mailbox | [agent-mailbox/spec.md](agent-mailbox/spec.md) |
| write-scope component | [write-scope/spec.md](write-scope/spec.md) |
| graph component | [graph/spec.md](graph/spec.md) |
| resource-referee component | [resource-referee/spec.md](resource-referee/spec.md) |

## component-boundary-advisory source carriage

Carriage from `docs/architect/component-boundary/component-boundary-advisory.md` at `69dd3ee7fd84bc5e93fe9c75d63622d4f5aa8539`; heading depth and live routes adapted to this holder. Full source text follows, with heading levels and physical link destinations adjusted only. Source metadata is provenance; this section makes no new implementation or authority claim.

### fgOS Component Boundary Advisory

Document type: Proposal
Design status: Discussion / Visionary advisory
Implementation: N/A
Last reviewed: 2026-09-01
Canonical for: nothing; architectural advisory only
Related: [Architecture Map](architecture-map.md), [System Overview](system-overview/spec.md), [Platform Foundations](platform-foundations.md), [Domainization Architecture](domainization/architecture/domainization.md), [Agent Coordination Foundation Vision](agent-coordination/vision.md), [Concept Relationships](agent-coordination/vocabulary/concept-relationships.md), [Dispatch Control Plane](agent-coordination/architecture/dispatch-control-plane.md), [Protocol Model](agent-coordination/architecture/protocol-model.md), [CoordinationSession Contract](agent-coordination/history/retired-engine/contracts/coordination-session.md), [FlowDefinition Contract](agent-coordination/history/retired-engine/contracts/flow-definition.md)

#### 1. Purpose

> **Ghi chú chuyển tiếp (2026-10-02):** Bảng phân chia component sau track Request-to-Run (P1–P5) đã thay thế "Agent Coordination Engine" bằng **Workflow Runner** (`src/workflow/**`) và **Collaboration Patterns / Execution Core** (`src/runner/execution/**`). Nguồn chuẩn hiện hành là `docs/platform/component-boundary.md`.

This note records an architecture advisory view of fgOS as a whole under
single-responsibility and hexagonal-architecture criteria. It is intentionally
not an implementation plan and does not approve new contracts. Its goal is to
make the candidate component, bounded-context, and authority boundaries easier
to discuss before any one area grows into a system-shaped module by accident.

The scope is the whole forgentX system: Work Lifecycle, Agent
Coordination, Dispatch And Execution, Run Result Evaluation, Domain Components,
Host And Surface, setup/doctor/distribution, gateway/Herdr,
knowledge/learning, and Node/Rust implementation boundaries.

Read this document as a refactoring compass, not as a rebuild mandate. It
describes the direction for moving existing behavior toward clearer
component, bounded-context, and authority ownership as implementation slices
create a natural opening. It should help reviewers decide whether a slice is
placing behavior behind the right boundary. It should not be used to require a
large repackage, rename, or module split before the runtime has proven the
need.

The central recommendation is:

```txt
Keep each platform engine small.
Separate component packaging, bounded contexts, and authority boundaries.
Make dispatch, cognition/protocols, domain harnesses, execution adapters, and
evidence evaluation replaceable through explicit ports.
```

#### 2. Architectural Reading

The accepted documents already point in the right direction:

- Work is optional integration, not coordination identity.
- Workflow or CollaborationPattern is optional structure, not a universal entry
  requirement.
- Every executable request still lowers to a validated semantic contract.
- Assignment, DispatchPlan, Run, RunResult, and Evidence form the shared
  governed execution path.
- Domain and organization augmentation must enrich or reject plans without
  forking the execution core.
- Foundation seams should be generalized only after unlike consumers prove the
  common need.

The risk is not that the concepts are missing. The risk is that several
adjacent concepts can drift into one large runner-shaped module unless their
ownership is made explicit:

```txt
coordinator / planner / protocol / domain harness / assignment builder /
dispatch / executor adapter / run runtime / evidence evaluator / work driver
```

These names describe different responsibilities. If they share one implicit
control path, changes such as a Rust dispatcher, new protocol families,
Herdr/headless parity, provider diversity, or Work-attached mutation will be
harder to introduce safely.

#### 3. Recommended Responsibility Chain

> Historical/deferred advisory: the Team Cognition → Protocol part of the chain
> below is superseded as a current-runtime description by CollaborationPattern
> and Workflow. No Team Cognition producer or contract id is claimed. The
> surviving Assignment/Dispatch/Runtime/Evidence/Work boundaries retain their
> respective owners; see [current execution owners](agent-coordination/spec.md#current-summary).

The clean boundary chain is:

```txt
Team cognition decides what roles, tasks, and relations are useful.
Protocol and policy validate whether the proposed action is legal and bounded.
Assignment builder freezes exactly what is being requested.
Dispatch decides who/how may execute it.
Runtime records what attempt happened.
Evidence evaluation decides what can be trusted.
Work driver decides what lifecycle action is allowed.
```

No step should reach backward and secretly own the prior step's authority. No
step should reach forward and silently decide the next step's truth.

#### 4. Boundary Vocabulary

This advisory uses three different boundary concepts. They are related, but
they should not be collapsed into one idea.

| Concept | Question it answers | Use it for | Do not use it for |
|---|---|---|---|
| High-level component | Which major part owns a job, and how are the major parts kept from becoming too fragmented? A component is an ownership unit; the module (crate, package or directory) that packages it belongs to exactly one component. | Implementation ownership, replacement strategy. | Deciding source of truth by itself. |
| Bounded context | Which model, vocabulary, and reason-to-change belong together? | Domain language, internal model boundaries, validation ownership, extension design. | Every small authority rule or helper function. |
| Authority boundary | Who is allowed to decide or write a specific piece of truth? | "Only X may", "must not bypass", state ownership, contract enforcement, false-success prevention. | Packaging every rule as a separate module. |

Practical reading rule:

```txt
Use components to decide packaging.
Use bounded contexts to decide model and vocabulary.
Use authority boundaries to decide who can write truth or make a decision.
```

Example:

```txt
Dispatch And Execution Engine    = high-level component
Dispatch                         = bounded context inside that component
"Only dispatch creates DispatchPlan" = authority boundary
```

Another example:

```txt
Run Result Evaluator                         = high-level component
Run Result Evaluation                        = bounded context
"Only Run Result Evaluator computes confidence" = authority boundary
```

An authority boundary may cross a module boundary. A module may call another
module to apply a decision, but it must not privately re-derive or overwrite
that module's authority.

#### 5. High-Level Component Authority Register

The lower-level boundaries below should not be mapped one-to-one into
top-level modules, services, or packages. That would make the implementation
too fragmented. They are a mix of bounded contexts and authority boundaries,
and should be grouped into a smaller set of practical components.

A component boundary can link to several documents because ownership is split
between product spec, architecture contract, and implementation reality. The
table below is the management view for the whole system.

| Component | Role | Internal boundaries | Owning / reference documents |
|---|---|---|---|
| Work Lifecycle Engine | fgOS component that owns domain-agnostic Work-unit management: item identity, status, stage, claim/return, related info, context, documents, questions, and Work verbs. It may use Agent Coordination for selected operations, but Agent Coordination never owns this lifecycle. | Work item state machine, domain-agnostic stage/status, claim/return ownership, related refs, context/document refs, human gates. | [Work-State Spec](work-state/spec.md), [Work Item Lifecycle Vision](vision.md), [System Overview](system-overview/spec.md) |
| Collaboration Patterns & Workflow Runner | Domain-neutral collaboration runtime (replaces retired Agent Coordination Engine per P4). Owns Workflow step DAG scheduling and small collaboration pattern loops (`solo`, `reviewed`, `panel`). | Workflow runner, Unit DAG scheduling, CollaborationPattern presets (`consult`, `research-fan-out`, `rfc`). | [Runner Spec](runner/spec.md), [Platform Component Boundary](component-boundary.md) |
| Dispatch And Execution Engine | Governed execution of one approved Assignment. It chooses the allowed executor/provider/model/tier/mechanism and supervises the Run. | dispatch policy resolver, executor registry, governance/egress, DispatchPlan, Run creation, launch/timeout/cancel/retry, executor adapters. | [Runner Spec](runner/spec.md), [Dispatch Control Plane](agent-coordination/architecture/dispatch-control-plane.md), [Assignment/Run/RunResult Contract](agent-coordination/contracts/assignment-run-runresult.md) |
| Run Result Evaluator | Truth boundary for one Assignment Run. It turns the Assignment contract, Run settlement, worker claim, artifacts, and evidence into a RunResult confidence decision. | worker result parser, evidence collectors, freshness checks, artifact refs/store, confidence evaluator, RunResult normalizer. | [Evidence And Results](agent-coordination/architecture/evidence-and-results.md), [Assignment/Run/RunResult Contract](agent-coordination/contracts/assignment-run-runresult.md), [Runner Spec](runner/spec.md) |
| Domain Components And Extension Layer | Domain packages and smaller extension packages that use the engines while owning domain-specific behavior. A domain package may be large enough to have its own core and sub-workflows. | Coding Domain Component, Marketing Domain Component, Workflow definitions, TaskSpecs, Skills, domain harnesses, org policy/persona/tier preferences, evidence policy adapters. | [Domainization Architecture](domainization/architecture/domainization.md), [System Overview](system-overview/spec.md), [Work Item Lifecycle Vision](vision.md), `domains/<domain>/AGENTS.md`, `domains/<domain>/manifest.yaml`, `domains/<domain>/workflows/` |
| Host And Surface Layer | Inbound/outbound surfaces and operator visibility. It translates CLI/API/plugin/dashboard/webhook/chat/Herdr interactions into calls against the engines, without becoming lifecycle or evidence truth. | CLI/API/plugin adapters, Herdr/dashboard visibility, host adapters, surface auth, command/API envelopes. | [fgOS Plugin Spec](claude-plugin/spec.md), [Herdr Web Dashboard Spec](herdr-web-dashboard/spec.md), [Visibility And Herdr](agent-coordination/architecture/visibility-and-herdr.md), [IO Contract](work-state/contracts/cli-io-contract.md) |
| Setup, Doctor, And Distribution Health | Platform support component that owns install shape, config defaults, health checks, repair posture, and global/project precedence. | setup config merge, doctor check registry, distribution packaging, shell integration, dependency/default discoverability. | [Distribution Spec](packaging-distribution/spec.md), [Distribution Vision](packaging-distribution/history/distribution-vision.md), [Reading Map setup entries](../reading-map.md#5-detailed-product-and-source-map) |
| Knowledge, Learning, And Documentation Registry | Lifecycle-adjacent learning component that owns retrospective knowledge, doc/topic registry, end-user document indexing, trace, and evolve signals. | knowledge registry, doc registry, Diataxis index, item trace, friction/outcome learning, evolve candidates. | [Enduser Docs Authoring Contract](work-state/contracts/knowledge-registry.md#spec-soạn--nuôi-tài-liệu-người-dùng-cuối-enduser-docs-authoring), [Enduser Docs Index Contract](work-state/contracts/knowledge-registry.md#spec-chỉ-mục-đọc-theo-tag-tài-liệu-người-dùng-cuối-enduser-docs-index), [System Overview](system-overview/spec.md) |

The collaboration shape should stay:

```txt
Host / Surface
  -> Work Lifecycle Engine
       owns Work lifecycle and may ask Agent Coordination to perform a legal
       operation
  -> Agent Coordination Engine
       can also run standalone without Work

Agent Coordination Engine
  -> Team Cognition Engine
       proposes cognitive strategy, roles, tasks, topology, and synthesis plan
  -> Dispatch And Execution Engine
       resolves and launches governed execution
  -> Run Result Evaluator
       normalizes RunResult, evidence, and confidence
  -> Work Lifecycle Engine
       returns evidence/recommendations only; Work verbs decide lifecycle

Domain Components And Extension Layer supplies domain workflow definitions,
protocol packages, domain harnesses, evidence policy adapters, and organization
policy through controlled ports.
```

Under this view, `Work Lifecycle Engine` is not an Agent Coordination submodule.
It is a sibling fgOS component that can consume Agent Coordination as an
execution/collaboration capability. It should stay domain-agnostic: marketing,
operations, coding, or another domain can use Work items to manage units of
work without inheriting coding-specific Git, worktree, merge, or technical
approval behavior.

The split is: the Work engine owns domain-agnostic work-unit lifecycle and
human gates; a domain extension owns domain-specific approval semantics,
resource isolation, branch/worktree behavior, and merge mechanics when that
domain needs them.

A Coding Domain Component is a high-level domain package, not a small
extension. Its job is to own coding-specific product and technical behavior
while consuming platform engines for generic lifecycle and collaboration.

Inside it, `Coding Domain Core`, `Coding Feature Workflow`, and `Bugfix
Workflow` are separate subcomponents. The core owns repository mechanics and
technical policy. The workflows own different coding work shapes. The component
uses Work Lifecycle Engine to manage Work units and Agent Coordination Engine to
run agent collaboration.

`Team Cognition Engine` is a major internal module of Agent Coordination
Engine, not a protocol package. Protocol packages are recipes/configuration.
The engine is the runtime reasoning component that consumes an objective,
session state, optional protocol definition, and domain/org constraints, then
proposes the next bounded coordination action.

`Run Result Evaluator` is not a generic verification harness. Its scope is
specific: evaluate the result of one Run for one Assignment. Domain-specific
evidence adapters may provide proof inputs, but the evaluator owns the final
RunResult confidence decision.

#### 6. Existing Decisions That Must Be Preserved

This advisory should not re-open decisions that the repo has already made. The
important recovered constraints are:

1. `domain -> N workflow -> item` is already the intended hierarchy.
   `coding` has a default workflow, `feature`, and the domain model separates
   coding into `feature`, `bugfix`, and `lightweight` workflows.
   Workflow selection belongs to the domain registry through `workflowFor`
   keyed by item `kind`; it is not an Agent Coordination decision.
2. A domain owns stage vocabulary, step mapping, legal stage transitions,
   stage-to-skill mapping, legal operations, `worktreeBacked`, status labels,
   park reasons, and classification vocabulary. A domain does not own the
   global status FSM.
3. The coding feature workflow declares `planning.validate-plan` as a legal
   operation: role `reviewer`, reason `review`, task-spec
   `validate-plan`, skill `fgos-coding-validating`, with policy hints
   `minTier: standard`, `preferPersona: code-reviewer`, and
   `preferExecutor: claude`.
4. `validate-plan` is the second half of planning, not a separate stage. The
   shape-plan skill writes the plan; validation proves it against reality; the
   lifecycle driver owns the eventual `planning -> executing` engine verb.
5. Skills do not own stage transitions. They produce artifacts, verdicts, and
   recommendations. Engine verbs validate and apply lifecycle movement.
6. Human gates are real authority boundaries. The machine must make the best
   grounded decision it can first, but a genuine human gate is not self-answered
   by a skill or worker.
7. Task-spec, skill, knowledge, and context are four different layers:
   task-spec is the executable contract; skill is executor know-how; knowledge
   is domain expertise; context is instance-specific material and references.
8. Collaboration triggers belong in task-specs per call edge and workflow/stage:
   when to call, why, to whom, and what return shape is expected. The doctrine
   is: prose teaches, the soul decides, guard blocks.
9. RoleGraph should stay small: implementer, researcher, reviewer, helper, and
   advisor. New specialties should normally be expressed as task-spec/skill
   combinations, not new core roles.

The practical correction for this document is: do not ask humans to classify a
case that is already classified by the domain registry, workflow declaration,
task-spec, or skill doctrine. The advisor must inspect those sources first,
then ask only when the existing system has a real gap or a human-only choice.

For example, the question "a coding feature work item at planning needs plan
validation; which component owns that?" should be answered from the repo:

```txt
Coding Feature Workflow
  declares planning.validate-plan as a legal reviewer operation

Work Lifecycle Driver / Domain Workflow Interpreter
  selects that legal operation when plan.md exists and validation is due

Assignment Builder
  freezes planning.validate-plan into an Assignment with taskSpec, role,
  skill, policy, expected outputs, and provenance

Dispatch And Execution Engine
  resolves executor/provider/model/mechanism and runs the reviewer Assignment

Run Result Evaluator
  interprets the reviewer run result and confidence for this Assignment

Work Lifecycle Engine
  applies planning -> executing only through the engine verb when validation
  produced sufficient evidence
```

This case does not require a new component or a human architecture decision. It
requires preserving the already-declared authority chain.

#### 7. Contract Authority Matrix

The existing contracts should be read as shared system contracts with explicit
component ownership. A document may describe a chain across components, but the
authority for each decision should still belong to one component.

In this advisory, a contract is not a component. A contract is the public
interface, schema, or invariant owned by the component that controls the
behavior. Other components interact through that contract and must not
re-derive it privately.

| Existing contract or rule | Primary owner | Important consumers | Ownership note |
|---|---|---|---|
| [Workflow Stage Operation Contract](agent-coordination/contracts/workflow-stage-operation.md) | Domain Components And Extension Layer, as consumed by Work Lifecycle Engine | Agent Coordination Engine, Assignment Builder | Owns declared domain Work-stage operation normalization and compatibility. Coding Feature Workflow and Bugfix Workflow are coding-domain subcomponents, not Agent Coordination core. |
| [FlowDefinition Contract](agent-coordination/history/retired-engine/contracts/flow-definition.md) | Domain Components And Extension Layer, with validation consumed by Agent Coordination Engine | Team Cognition Engine, Work Lifecycle Engine, Dispatch/Execution | Owns schema/IR for graph, roles, actors, operations, profiles, and declared policy hints. It should not own runtime state, executor choice, or evidence truth. |
| [CoordinationSession Contract](agent-coordination/history/retired-engine/contracts/coordination-session.md) | Agent Coordination Engine | Team Cognition Engine, Dispatch/Execution, Run Result Evaluator, Work Lifecycle Engine | Owns session manifest, event stream, assignment membership, aggregate bounds, topology state, and recovery. It should reference Assignment/Run/RunResult records, not duplicate them. |
| Assignment section of [Assignment, Run, And RunResult Contract](agent-coordination/contracts/assignment-run-runresult.md) | Agent Coordination Engine / Assignment Builder | Domain Components And Extension Layer, Domain Harnesses, Dispatch/Execution | Owns immutable semantic request shape and provenance. It should freeze mutation/evidence/budget/policy inputs before dispatch. |
| Run section of [Assignment, Run, And RunResult Contract](agent-coordination/contracts/assignment-run-runresult.md) | Dispatch And Execution Engine | Run Result Evaluator, Host/Surface, Agent Coordination Engine | Owns one concrete attempt and its resolved DispatchPlan/mechanism metadata. It should not become semantic task identity. |
| RunResult and Confidence sections of [Assignment, Run, And RunResult Contract](agent-coordination/contracts/assignment-run-runresult.md) | Run Result Evaluator | Agent Coordination Engine, Work Lifecycle Engine, Team Cognition Engine | Owns normalized outcome, confidence, accepted/rejected evidence, and failure classification. It should not authorize lifecycle mutation. |
| [Dispatch Control Plane](agent-coordination/architecture/dispatch-control-plane.md) | Dispatch And Execution Engine | Agent Coordination Engine, Domain Components And Extension Layer, Host/Surface | Owns executor/provider/model/tier/mechanism/adapter/governance resolution. It should not choose semantic operations or interpret success. |
| [Evidence And Result Architecture](agent-coordination/architecture/evidence-and-results.md) | Run Result Evaluator | Dispatch/Execution, Agent Coordination Engine, Work Lifecycle Engine, Domain Components And Extension Layer | Owns confidence boundaries, evidence freshness, and false-success rules. Adapters and domain evidence policy should feed it evidence, not replace it. |
| [Work Integration Boundaries](agent-coordination/architecture/work-integration.md) | Work Lifecycle Engine | Agent Coordination Engine, Domain Components And Extension Layer, Run Result Evaluator | Owns the rule that only Work verbs move domain-agnostic Work lifecycle state. Domain-specific lifecycle effects such as coding merge/technical approval belong to the relevant domain component. Sessions and RunResults may inform drivers only. |
| [Visibility And Herdr](agent-coordination/architecture/visibility-and-herdr.md) | Host And Surface Layer | Dispatch/Execution, Run Result Evaluator, Agent Coordination Engine | Owns observation and operator visibility. It must consume canonical Run/RunResult state where possible and must not become truth. |
| [ADR-007 Domain Harness Seam](agent-coordination/decisions/ADR-007-domain-harness-seam-and-non-driving-inline-evidence.md) | Domain Components And Extension Layer | Assignment Builder, Agent Coordination Engine, Work Lifecycle Engine | Owns domain-specific enrichment/rejection before normalization. It may add constraints/evidence/policy hints, but may not dispatch or mutate lifecycle. |
| Domain manifest and workflow declarations (`domains/<domain>/manifest.yaml`, `workflows/*.yaml`) | Domain Components And Extension Layer | Work Lifecycle Engine, Agent Coordination Engine, Assignment Builder, Dispatch And Execution Engine | Own stage vocabulary, legal operations, stage skill/taskSpec mapping, workflow selection, and domain policy hints. Other components read them; they do not reinterpret them. |
| Domain task-specs (`domains/<domain>/task-specs/*.md`) | Domain Components And Extension Layer | Agent Coordination Engine, Assignment Builder, Skills, Run Result Evaluator | Own executable contract, collaboration triggers, required skill/agent hints, expected outputs, gates, and return shape for an operation. They are not runtime state and should not choose executor transport. |
| Domain skills (`domains/<domain>/skills/*` or `.agents/skills/*`) | Domain Components And Extension Layer | Executors, Assignment Builder, Host/Surface | Own operational know-how for an executor. They must not silently replace task-spec authority, domain workflow legality, dispatch policy, or Work lifecycle verbs. |

Two contract files deserve special care:

1. `assignment-run-runresult.md` is a chain contract, not a single-component
   ownership contract. Assignment, Run, and RunResult should remain separate
   authority boundaries even if they are documented together.
2. `flow-definition.md` carries policy and evidence requirement fields, but
   those are declared requirements. Effective provider/model resolution belongs
   to Dispatch And Execution, and confidence computation belongs to the Run
   Result Evaluator.

Three coding-domain sources deserve the same treatment:

1. `domains/coding/workflows/*.yaml` (the six short workflows `discover`,
   `shape`, `plan`, `deliver`, `retro`, `cleanup`) and the route table
   `workflowFor` in `domains/coding/registry.yaml` are the source for each hop's
   input, output, runner and activities. `validate-plan` should be read from
   `plan.yaml` and `deliver.yaml` before any architectural question is asked.
2. `domains/coding/task-specs/*.md` are the task contracts. They should carry
   collaboration triggers and return-shape expectations.
3. `domains/coding/skills/*` are executor doctrine. They can describe how to do
   the work, but they do not own lifecycle movement or dispatch governance.

#### 8. Internal Boundary Map

These are lower-level boundaries that can live inside the high-level components
above. Some are bounded contexts with their own vocabulary and model; some are
authority boundaries that may remain as explicit ports, contracts, or policy
checks rather than standalone modules.

| Boundary | Type | Likely component | Owns | Must not own |
|---|---|---|---|---|
| Work Lifecycle | Bounded context + authority boundary | Work Lifecycle Engine | Work identity, status, stage, claim/return, related refs, context, documents, human gates, lifecycle verbs. | Agent runtime, task graph progress, executor selection, evidence confidence, domain-specific merge/worktree behavior. |
| Coordination Session Runtime | Bounded context | Agent Coordination Engine | One bounded coordination invocation, session manifest, event stream, AdhocTask graph, topology, budgets, recovery, synthesis boundary. | Work lifecycle mutation, provider/model execution choice, domain-specific branch authority. |
| Team Cognition Engine | Bounded context | Agent Coordination Engine | Runtime group reasoning: choose consult/research/debate/brainstorm/peer-review strategy, allocate semantic cohorts, manage visibility policy, and propose synthesis strategy. | Dispatch bypass, protocol schema ownership, canonical runtime record ownership, Work lifecycle. |
| Protocol Package / Definition | Extension boundary | Domain Components And Extension Layer | Reusable declared collaboration recipes: consult, research, debate, brainstorm, leader-worker, peer review, legal phases, operations, topology, and policy hints. | Runtime reasoning/adaptation, session persistence, executor choice, evidence truth. |
| Coding Domain Component | Domain component | Domain Components And Extension Layer | Coding-specific core, Feature Workflow, Bugfix Workflow, coding harness, coding evidence adapters, repository/resource model, worktree/merge behavior, technical approval gates. | Generic coordination runtime, direct executor launch, domain-agnostic Work lifecycle mutation outside Work verbs. |
| Coding Feature Workflow | Domain subcomponent | Coding Domain Component | Feature-specific stages, legal operations, TaskSpecs, Skills, and planning doctrine. | Bugfix-specific lifecycle semantics, generic Work state engine, direct executor launch. |
| Bugfix Workflow | Domain subcomponent | Coding Domain Component | Bugfix-specific stages such as reproduce/diagnose/fix/verify/review, operations, TaskSpecs, Skills, and verification doctrine. | Feature-specific planning semantics, generic Work state engine, direct executor launch. |
| Stage Operation Choice | Authority boundary | Work Lifecycle Engine, interpreting Domain workflow declarations | Select the next legal operation for the current Work stage from declared domain workflow operations and current evidence signals. | Declaring new operations, choosing concrete executor/provider/model, computing RunResult confidence. |
| Execution Contract / Assignment Builder | Authority boundary | Agent Coordination Engine | Convert declared operation or validated inline contract into immutable Assignment snapshot with provenance, mutation, evidence, budget, role, and policy inputs. | Dispatch target choice, retry lifecycle, Work mutation. |
| Dispatch Control Plane | Bounded context + authority boundary | Dispatch And Execution Engine | Resolve Assignment policy into DispatchPlan: executor, provider, model, tier, mechanism, adapter, governance, egress. Routes on exactly two identities, capability and executor-id — see the canonical [Dispatch Control Plane](agent-coordination/architecture/dispatch-control-plane.md) doc for the accepted DispatchRequest/PolicyPatch/DispatchPlan contracts and component-internal ownership list. | Choosing semantic operation, interpreting task success, mutating lifecycle. |
| Execution Adapters | Adapter boundary | Dispatch And Execution Engine | Deliver one approved Run through CLI, Herdr, MCP, API, or future native mechanism. | Policy decision, evidence confidence, Work state. |
| Run Runtime | Authority boundary | Dispatch And Execution Engine | One attempt, settlement, timeout, cancellation, retry boundary, process/transport metadata. | Semantic task identity, evidence truth, lifecycle progression. |
| Run Result Evaluation | Bounded context + authority boundary | Run Result Evaluator | Parse worker claim, collect/validate artifacts, compute confidence, produce RunResult. | Launching executors, choosing providers, approving Work. |
| Domain Harnesses | Extension boundary + authority boundary | Domain Components And Extension Layer | Domain knowledge, resource/conflict/isolation advice, domain evidence rules, Work integration policy. | Generic execution core, provider launch, hidden lifecycle authority. |
| Visibility / Herdr | Adapter boundary | Host And Surface Layer | Pane/process observation, operator visibility, diagnostics, live intervention surface. | Runtime truth, evidence authority, lifecycle authority. |

#### 9. Hexagonal Architecture View

The system model should stay independent from concrete storage, transport,
executor, and UI choices.

Core model candidates, grouped by owning component:

```txt
Work Lifecycle Engine:
  Work
  Work identity/status/stage/claim/context/document state

Agent Coordination Engine:
  CoordinationSession
  AdhocTask
  Assignment
  Synthesis

Dispatch And Execution Engine:
  DispatchPlan
  Run

Run Result Evaluator:
  RunResult
  Evidence
  ArtifactRef

Domain Components And Extension Layer:
  FlowDefinition normalized model
  PolicyPatch
  TaskSpec / Skill references
  domain workflow definitions
```

This replaces the flatter mental model:

```txt
CoordinationSession
AdhocTask
Assignment
DispatchPlan
Run
RunResult
Evidence
Synthesis
PolicyPatch
FlowDefinition normalized model
```

Port candidates, grouped by owning component:

```txt
Work Lifecycle Engine:
  WorkLifecyclePort
  OccupancyPort

Agent Coordination Engine:
  SessionStorePort
  AssignmentStorePort
  TeamCognitionPort
  WorkContextPort

Dispatch And Execution Engine:
  DispatchResolverPort   (superseded in naming by DispatchRuntimePort,
                          [component-authority spec §2.4 Doors](component-authority/spec.md#24-doors);
                          same candidate facade, not two live ports)
  RunStorePort
  ExecutorAdapterPort

Run Result Evaluator:
  EvidenceCollectorPort
  ResultNormalizerPort
  ArtifactStorePort

Domain Components And Extension Layer:
  DefinitionLoaderPort
  DomainHarnessPort
  ProtocolPackagePort
  PolicyProviderPort
  EvidencePolicyPort

Host And Surface Layer:
  VisibilityPort
  CommandSurfacePort
  ApiSurfacePort

Shared infrastructure:
  ClockPort
  IdGeneratorPort
  FilesystemPort
```

Adapter candidates:

```txt
YAML Workflow loader
Workflow definition loader
coding-domain harness
CLI spawn adapter
Herdr spawn adapter
MCP adapter
API adapter
local .fgos file store
Git evidence collector
test command evidence collector
Work engine verb adapter
```

This split makes replacement easier. For example, dispatch governance,
FlowDefinition validation, session DAG scheduling, Run supervision, or evidence
collection could move to Rust without requiring protocol packages or Skills to
move with them.

#### 10. Coding Domain Component

The coding domain is a useful test case because it is large enough to be a real
domain component, not just a thin harness function. It touches multiple engines
without belonging wholly to any one of them. In the model, coding-domain is a
child (`parent`) of domain-components, and the domain registry loader
(`src/state/domain-registry.mjs` (deleted after e7cb13c089), compiled by `scripts/build-domain-registry.mjs`)
is its own T7 component.

The key architectural stance is:

```txt
Coding Domain Component is one large domain component.
It is not Work Lifecycle.
It is not Agent Coordination.
It is not Dispatch.
It uses those platform engines to deliver coding-domain behavior.
```

That makes the responsibility line simpler:

- Work Lifecycle manages generic work-unit state.
- Agent Coordination manages collaboration sessions and Assignments.
- Dispatch runs approved Assignments through governed executors.
- Run Result Evaluator computes confidence for one Assignment Run.
- Coding Domain decides what "coding work" means: feature planning, bug fixing,
  repo isolation, worktree/branch behavior, merge/integration, code verification,
  and technical approval semantics.

This is the intended high-level reading:

```txt
Coding Domain Component
  owns coding-specific product and technical behavior

  subcomponents:
    Coding Domain Core
      - repo scope model
      - repository/resource conflict model
      - worktree, branch, and isolation policy
      - merge and integration policy
      - technical approval gates
      - verification expectations for code changes
      - coding-specific evidence policy and adapters

    Coding Feature Workflow
      - feature-oriented stage graph
      - product/technical shaping for new or changed behavior
      - feature planning doctrine
      - feature TaskSpecs and Skills
      - operations such as shape-plan and validate-plan

    Bugfix Workflow
      - bugfix-oriented stage graph
      - reproduce/diagnose/fix/verify/review doctrine
      - bugfix TaskSpecs and Skills
      - bugfix-specific evidence and verification expectations

    Lightweight Workflow
      - cheap path for small coding work
      - reduced planning/review shape where the domain contract permits it

  consumes:
    Work Lifecycle Engine
      - Work item identity
      - domain-agnostic status/stage
      - claim/return
      - related info, context refs, docs refs, questions
      - lifecycle verbs and human gates

    Agent Coordination Engine
      - CoordinationSession / Assignment path
      - role-based collaboration
      - reviewer/researcher/helper/advisor calls
      - session evidence and synthesis hooks

    Dispatch And Execution Engine
      - governed executor/provider/model/mechanism selection
      - run launch/settlement

    Run Result Evaluator
      - normalized RunResult and confidence judgment
```

Coding workflows should not be implemented as Agent Coordination core. They are
subcomponents of the Coding Domain Component. The domain component uses Work
Lifecycle and Agent Coordination as platform engines while preserving its own
technical core.

The split is valuable because feature work and bugfix work have different
questions:

| Workflow | Primary question | Typical stages/operations | Evidence posture |
|---|---|---|---|
| Coding Feature Workflow | What should be built, how should it be shaped, and is the plan feasible? | discover/explore/shape-plan/validate-plan/implement/review | Plan evidence, scope fit, blast-radius, implementation proof, tests. |
| Bugfix Workflow | What is broken, why is it broken, and did the fix address the proven cause? | reproduce/diagnose/fix/verify/regression-review | Reproduction proof, root-cause evidence, before/after behavior, regression checks. |
| Lightweight Workflow | Can this small coding item safely skip heavier planning ceremony? | classify/execute/verify/review-as-needed | Cheap but still reproducible proof; no silent bypass of lifecycle or confidence. |

The Coding Domain Core is what prevents those workflows from duplicating
technical mechanics. It should centralize repo-level concerns:

- resolving repository scope and allowed file/resource footprint;
- deciding whether the item needs isolated worktree/branch handling;
- protecting against cross-item resource conflicts;
- defining merge, catch-up, and integration policy;
- defining technical approval semantics for coding results;
- mapping coding-specific evidence into evidence policies/adapters;
- keeping coding-specific verification doctrine out of generic Work Lifecycle.

This means `Feature Workflow` and `Bugfix Workflow` can differ in product
process while sharing the same coding core for repository mechanics.

Current coding-domain placement should therefore be:

| Concern | Component placement | Reason |
|---|---|---|
| `feature` workflow graph | Coding Domain Component / Feature Workflow | Already declared as the default workflow. It owns feature stage operation vocabulary. |
| Future `bugfix` workflow | Coding Domain Component / Bugfix Workflow | Bugfix needs different doctrine: reproduce, diagnose, fix, verify, review. It should not overload feature planning. |
| Future `lightweight` workflow | Coding Domain Component / Lightweight Workflow | Small coding work can use a cheaper graph without pretending to be full feature delivery. |
| `workflowFor(kind)` selector | Coding Domain Component / Domain Registry | Domain-level routing from item kind to workflow. Not dispatch, not team cognition. |
| `shape-plan` | Coding Feature Workflow task-spec/skill pair | First half of planning. Produces plan.md and handoff material. |
| `validate-plan` | Coding Feature Workflow task-spec, executed through Agent Coordination as reviewer Assignment | Second half of planning. Proves the plan against repo evidence and returns structured verdict artifacts. |
| Worktree, branch, merge, technical approval | Coding Domain Core | These are coding-specific resource and integration concerns. Marketing Work items must not inherit them. |
| Claim/status/stage/context/docs/questions | Work Lifecycle Engine | Domain-agnostic Work-unit lifecycle. Coding consumes it; coding does not redefine it. |
| Executor/provider/model choice | Dispatch And Execution Engine | A workflow can declare policy hints; dispatch computes the effective mechanism. |
| RunResult confidence | Run Result Evaluator | A domain can provide evidence policy/adapters; the evaluator computes confidence. |

The most important architectural consequences are:

1. A coding feature workflow is a domain workflow, not the Work Lifecycle
   Engine itself.
2. Coding Core must not leak into Work Lifecycle. Work Lifecycle can manage a
   marketing work unit, a coding work unit, or an operations work unit through
   the same domain-agnostic primitives.
3. Worktree, branch, merge, and technical approval are coding-domain concerns.
   They may be implemented as harnesses/adapters behind Coding Domain Core, but
   they should not become generic Work lifecycle semantics.
4. Coding workflows should call into platform engines through contracts:
   Work verbs for lifecycle, Assignment for collaboration work, DispatchPlan
   for execution, and RunResult for confidence.
5. Marketing can use the same Work lifecycle primitives while owning very
   different task-specs, skills, knowledge, context assets, gates, and
   dashboards.

#### 11. Machine-First Decision Discipline

The architecture should encode the principle that agents must try hard to
decide from available evidence before asking a person.

That does not mean "never ask". It means each component must ask only at the
right authority boundary:

| Situation | First source of truth | If still unresolved |
|---|---|---|
| Which workflow applies to a Work item? | Domain registry `workflowFor(kind)` and default workflow. | Ask only if the domain has no declared selector and choosing changes product semantics. |
| Which operation is legal at the current stage? | Domain workflow operation declaration. | Stop/fail closed on undeclared operation; do not invent one. |
| A feature plan exists and needs validation. | `planning.validate-plan` operation + `validate-plan` task-spec + reviewer Assignment path. | Ask only if validation exposes a genuine product/authority gap. |
| Discovery ambiguity. | Machine-alone discovery and research consult where bounded evidence gaps exist. | Move to human-adjacent exploring only when evidence is insufficient. |
| Exploring product decision. | CONTEXT.md, refs, prior answers, material/grounded/answerable filter. | Ask the person only for material, grounded, answerable product decisions. |
| Planning uncertainty. | Existing locked decisions, CONTEXT.md, plan.md, codebase evidence, research consult. | Record Outstanding Question or ask only when the answer changes scope/contract. |
| Executor selection. | Dispatch policy and executor registry. | Report unavailable or fail by contract; do not ask the user to pick if policy is enough. |

This discipline belongs partly to task-spec/skill doctrine and partly to engine
guards. The skill prose teaches the executor how to reason; the executor/soul
decides within that envelope; mechanical guards block illegal operations,
missing task-specs, human-only dispatch, or insufficient evidence.

#### 12. Dispatch As A Replaceable System

Dispatch is a strong candidate for a separately owned subsystem because it has
one clear reason to change: execution allocation and governance.

It should accept:

```txt
Assignment snapshot + resolved policy inputs
```

and return:

```txt
DispatchPlan + launch/settlement metadata for one Run
```

Dispatch should not:

- decide which semantic operation should happen;
- inspect sibling Assignments to implement cohort diversity;
- infer task success from output text;
- move Work lifecycle (driving fanout batches and mutating Work state via `pick`/`return` belongs strictly to Work Driver `src/runner/fanout-batch.mjs` (deleted before 468c61e7a6));
- append audit event logs directly (delegated to `src/runner/dispatch-log.mjs` (deleted in 5cf4fd52f), since removed with `dispatch log`, decision 0062);
- implement team cognition or protocol graph rules.

Cohort diversity is a good example boundary. A coordinator or session allocator
may decide that independent branches should prefer distinct providers. It then
sets per-Assignment policy inputs. Dispatch still governs each Assignment one at
a time and remains the final egress/policy gate.

#### 13. Team Cognition And Protocol Packages

> Historical/deferred proposal, preserved for intent. The reusable Team Cognition
> Engine described below is not a current runtime module: the coordination
> engine was retired in `2180b4e72701bb090288af8fe8021008d9d42079`. Current owners
> are [CollaborationPattern and Workflow](agent-coordination/spec.md#current-summary);
> this passage allocates no contract id and authorizes no implementation.

Consult, research, debate, brainstorm, leader-worker, and peer review should be
treated as cognition/protocol capability on top of the foundation, not as the
foundation itself.

There should be a clear split between the engine and the packages:

```txt
Team Cognition Engine
  -> consumes objective, session state, optional protocol package, and
     domain/org constraints
  -> chooses or revises cognitive strategy
  -> proposes TaskCandidates, Assignment intents, actor allocation, topology
     usage, follow-up, and synthesis inputs

Protocol Package / Definition
  -> declares reusable graph, phases, roles, operations, topology, policy hints,
     expected results, and synthesis requirements
```

The Team Cognition Engine is the reusable runtime module. Protocol packages are
replaceable recipes/configuration that the engine may use. Agent-led planning
can use the same engine without selecting a predeclared package, as long as the
resulting execution contracts are validated by the foundation.

Together they should own:

- role and SessionActor doctrine;
- task decomposition patterns;
- allowed communication topology;
- independence/fan-in/fan-out rules;
- synthesis requirements;
- dissent and uncertainty preservation;
- protocol-specific evidence posture.

They should lower every executable action into the same Assignment path. A
protocol package should not spawn executors directly and should not create a
private result/evidence format.

This keeps "team cognition" reusable and replaceable. An organization
could provide a different debate framework, research doctrine, or cohort
allocation strategy without changing dispatch or Assignment/Run stores.

#### 14. Domain Harness Boundary

The domain harness should be a pure validation/enrichment seam for domain
knowledge, not a hidden runtime engine.

For coding, a harness may add or reject based on:

- repository scope;
- file/resource footprint;
- generated-file and lockfile risks;
- worktree/branch isolation advice;
- evidence required for code changes;
- Work-stage legality for supporting inline contracts.

It must not:

- choose the concrete executor/provider/model;
- spawn a process;
- mutate Work lifecycle;
- merge branches;
- create a second Assignment or Run runtime.

The existing one-function seam, `enrichAndValidateContract(contract, { domain,
work })`, is a good conservative starting point. It can grow only when a second
consumer proves a common foundation-level seam.

#### 15. Run Result Evaluator Boundary

Run Result evaluation deserves its own authority boundary instead of being
treated as a detail of dispatch or transport.

Execution adapters can prove that a process started, ended, timed out, or
returned bytes. They cannot prove semantic success. Workers can claim success,
but a claim is not proof. The Run Result Evaluator should be the component that
turns the Assignment contract, Run settlement, worker claim, artifacts, git
deltas, test outputs, hashes, timestamps, and domain evidence rules into a
RunResult confidence decision.

Its scope is deliberately narrow:

```txt
Input:
  Assignment contract
  Run settlement
  worker claim
  artifacts/evidence
  selected domain evidence policy

Output:
  RunResult
  confidence
  accepted/rejected evidence refs
  failure classification
```

It is not a general-purpose verification harness. A coding harness can provide
domain-specific evidence adapters and policy, but the evaluator owns the final
RunResult confidence decision for one Assignment Run.

This boundary matters because it lets new transports arrive without changing
truth semantics. CLI, Herdr, MCP, and API runs can all feed the same evaluator.

#### 16. Plugin And Extension Direction

The likely extension surfaces are:

1. Domain harnesses.
2. Protocol packages.
3. Executor adapters.
4. Domain evidence adapters and policies.
5. Policy providers.
6. Definition loaders.
7. Visibility adapters.

The caution is to avoid building a broad plugin SDK before real variation
exists. A better sequence is:

```txt
first: define narrow ports where two consumers already exist
then: stabilize schemas and provenance
then: expose extension packaging
finally: add marketplace or dynamic plugin loading
```

This follows the accepted rule that the foundation should not generalize from
one hypothetical consumer.

#### 17. Related Agent Coordination Contract Set

The system-wide boundary map is compatible with the Agent Coordination
documents as long as it is read at the same authority level as its header:
useful discussion guidance, not a normative contract or roadmap.

Whole-system alignment:

- The Vision says Agent Coordination is a domain-neutral foundation, Work is
  optional integration, predeclared Workflow/Protocol structure is optional,
  and every executable action still lowers to a validated semantic contract.
  The component map preserves that by keeping Work Lifecycle, Agent
  Coordination, Dispatch, Run Result Evaluation, Domain Components, and Host
  Surfaces as separate high-level responsibilities.
- ADR-001 and Work Integration make Work verbs the only delivery lifecycle
  authority. The advisory matches this by keeping status/stage/claim/return/
  human gates in Work Lifecycle and keeping coding merge/branch/technical
  approval out of generic Work semantics.
- ADR-002 and the Workflow Stage Operation contract preserve existing
  `stage.skill`/`stage.taskSpec` compatibility while adding multiple legal
  operations per stage. The advisory matches this by treating workflow
  operation selection as domain/workflow declaration plus driver
  interpretation, not Agent Coordination invention.
- ADR-003, ADR-006, Runtime Model, and the Assignment/Run/RunResult contract
  separate semantic request, concrete attempt, and normalized outcome. The
  advisory matches this by splitting Assignment Builder, Dispatch/Run Runtime,
  and Run Result Evaluator authority even when the records are documented in
  one chain.
- ADR-004 reserves `Job`; the advisory does not introduce a scheduler or use
  Job as a hidden lifecycle object.
- ADR-005 and Visibility/Herdr keep UI/process observation separate from
  evidence and lifecycle truth. The advisory matches this by placing Herdr in
  Host And Surface Layer only.
- ADR-007 makes the domain harness a pure validation/enrichment seam for
  agent-led contracts. The advisory matches this by allowing domain knowledge,
  evidence policy, and resource advice while forbidding hidden dispatch,
  lifecycle mutation, and private runtimes.
- Protocol Model says planning may be agent-led, declared, domain-assisted, or
  composed, and all paths lower into the same Assignment/dispatch/Run/RunResult
  runtime. The advisory matches this by separating Team Cognition Engine from
  protocol packages and by keeping protocol packages declarative.

CoordinationSession and FlowDefinition alignment:

- ADR-008 makes `CoordinationSession` the V1 executable/recovery root and keeps
  Assignment session-blind through one-way session-to-Assignment membership.
  This matches the advisory's split between Agent Coordination runtime state
  and the Assignment/Run/RunResult execution chain.
- ADR-009 promotes `FlowDefinition` as a shared graph/operation/policy IR with
  typed `Workflow` and `CoordinationProtocol` profiles. This matches the
  advisory's claim that protocol packages and domain workflows may share a
  kernel without collapsing Stage and Phase semantics or importing Work
  lifecycle authority into standalone coordination.
- ADR-010 keeps interactive and headless as operating modes over the same
  contracts and explicitly keeps branch, merge, Work transition, and isolation
  authority out of `src/runner/coordination/**`. This matches the advisory's
  Coding Domain Core boundary.
- The CoordinationSession contract stores session manifest/events under
  `.fgos/coordination/` and references Assignment/Run/RunResult records rather
  than duplicating them. This matches the advisory's authority split: session
  recovery is not execution truth.
- The FlowDefinition contract is additive over existing Workflow consumers.
  This matches the advisory's conservative stance: introduce shared seams only
  where unlike consumers prove the need, without forcing existing coding
  workflow paths to migrate prematurely.

The main caution for ongoing implementation is naming and placement drift:

- Do not let the new CoordinationSession ledger grow Work lifecycle fields,
  merge state, branch ownership, or technical approval state. It may reference
  domain-provided workspace/isolation context for auditability, but it cannot
  own those decisions.
- Do not let standalone protocol work borrow coding Stage vocabulary merely to
  reach dispatch. A declared `CoordinationProtocol` uses Phase semantics; an
  agent-led session may lower directly to validated execution contracts.
- Do not make a declared protocol mandatory for standalone coordination. A
  valid standalone agent-led session may have no Work, no Stage, and no
  predeclared protocol.
- Do not treat FlowDefinition policy fields as effective dispatch decisions.
  They are declared inputs; Dispatch And Execution still resolves the concrete
  executor/provider/model/mechanism under governance.
- Do not treat Run settlement or worker output as semantic truth. Run Result
  Evaluator remains the confidence boundary for one Assignment Run.
- Do not move Coding Domain responsibilities into the foundation when adding
  Work-attached mutation. Resource conflicts, worktree/branch isolation,
  merge/catch-up, verification expectations, and technical approval are the
  coding domain's authority.

The practical requirement is simple: coordination runtime, FlowDefinition,
dispatch, RunResult, Work lifecycle, and coding-domain authority stay separate
even when a single feature path exercises all of them.

#### 18. Implementation Reality: Additional Boundaries Found In Code

The source tree already exposes several high-level boundaries that are not
fully named in the component map above. They should be treated as discussion
inputs before any structural refactor. Some may become standalone foundation
components, while others should remain subcomponents inside a larger bounded
context. The goal is to name the authority clearly first, not to move files
prematurely.

Likely additional or more explicit boundaries:

1. Work State And Event Store Kernel.

   Existing code under `src/state/events.mjs` (deleted in 53523a917), `src/state/replay.mjs`,
   `src/state/store.mjs` (deleted in c59e306753), and `src/convention/fgos-file-registry.mjs` (since 2026-11 a T0 leaf every tier joins `.fgos` through) acts as the
   append-only truth substrate, projection layer, lock/CAS layer, and well-known
   `.fgos/` path registry. This can stay internal to Work Lifecycle as an
   implementation boundary, but its authority should be named separately from
   Agent Coordination.

2. Domain Registry And Workflow Definition Loader.

   Existing code under `src/state/workflow-stage-graphs.mjs` (deleted in 07bd0c594) plus
   `domains/*/manifest.yaml` and workflow definitions owns stage vocabulary,
   legal operations, workflow selection, skill/taskSpec mappings, and role
   graph metadata. This looks like a Domain Components And Extension Layer
   boundary, even if its physical placement is in `src/state` (deleted after b9912669cd) for
   dependency reasons.

3. Claim And Runtime Occupancy Coordination.

   Existing code under `src/runner/claim-port.mjs` (deleted in c59e306753),
   `src/state/runtime-coordination.mjs` (deleted in c59e306753), and
   `src/runner/main-checkout-lock.mjs` (deleted in cd7ed1207) owns effective claim state
   and main-checkout safety; worker seat pressure is owned by the lane pool in the run supervisor, enforced where a top-level seat starts. This is not the same thing as
   `CoordinationSession`; it is runtime occupancy around Work execution.

4. Work Driver And Automation Engine.

   Existing code under `src/runner/loop.mjs` (deleted before 468c61e7a6),
   `src/runner/operation-choice.mjs` (deleted before 468c61e7a6), runner recovery/anti-loop
   helpers, and the stage pool selectors decides which work is ready, which
   legal operation to attempt, when to dispatch, and when to park or halt. This
   should not be folded into Work Lifecycle truth. A cleaner boundary is:
   lifecycle owns legal state transition; driver owns automation policy that
   calls the lifecycle and dispatch surfaces.

5. Coding Repository Integration Core.

   Existing code under `src/runner/worktree.mjs`, `src/runner/merge.mjs` (deleted in 4b667b497c),
   `src/verbs/merge/approve.mjs` (deleted in 4b667b497c), `src/state/graph-harness.mjs`,
   `src/state/drift-status.mjs` (deleted in 4b667b497c), `src/state/cleanup-harness.mjs`,
   `src/runner/iron-law-gate.mjs` (deleted in 4b667b497c), and repository adapters owns worktree,
   branch, merge readiness, drift, cleanup, verification, and approval gates.
   Architecturally this should be discussed as a subcomponent of Coding Domain
   Core, not as a generic foundation component. Its location under `runner`,
   `state`, and `verbs` should not decide ownership by itself.

6. Setup, Doctor, And Distribution Health.

   Existing code under `src/setup/registrations.mjs` (deleted after bebe5a70f5),
   `src/setup/checks.mjs`, `src/config/shared-config-file.mjs` (deleted in 38361f01d), and global
   config helpers owns config defaults, doctor checks/fixes, and global/project
   config precedence. This is platform support infrastructure. It deserves an
   explicit boundary because new extension seams should be discoverable by
   setup and doctor instead of adding hidden prerequisites.

7. Gateway And External Interface Control Plane.

   Existing code under `apps/fgos/src/wiring/gateway_control.rs` and
   `apps/fgos-gateway/src/{gateway,mcp,ports}.rs` and
   `packages/herdr-fgos-common/rust/src/fgos.rs` own process lifecycle, REST
   and MCP exposure, authentication, terminal/UI ports, and the `VerbGateway`
   chokepoint. This belongs under Host And Surface Layer, but it should be
   called out so visibility/process control does not drift into lifecycle or
   evidence authority.

8. Knowledge, Learning, And Documentation Registry.

   Existing code under `src/state/knowledge-registry.mjs` (deleted in c59e306753),
   `src/report/knowledge-resolver.mjs` (deleted in c59e306753), `src/report/item-trace.mjs`, and
   `src/evolve/**` owns retrospective knowledge, topic/doc slots, trace, and
   learning outputs. This is
   lifecycle-adjacent and evidence-adjacent, but it is not Agent Coordination.

Naming risks found during the scan:

- `runtime-coordination.mjs` sounds close to Agent Coordination, but it is
  claim/runtime occupancy, not `CoordinationSession`.
- `session.mjs` manages git checkout sessions, not coordination sessions.
- `graph-harness.mjs` and `cleanup-harness.mjs` are not ADR-007 domain
  harnesses; they are merge/readiness and cleanup lifecycle gates.
- `operation-choice.mjs` lives at `src/runner/operation-choice.mjs` (deleted before 468c61e7a6), but its responsibility is closer
  to Work Driver / Workflow Interpreter than to Dispatch Control Plane.
- `assignment-runner.mjs` and `result-ladder.mjs` carry some result
  interpretation behavior in the dispatch path. The target authority split
  remains:
  dispatch governs execution attempts; Run Result Evaluator governs confidence
  over one Assignment Run.

#### 19. Rust Replacement Candidates

If implementation quality or runtime reliability pushes some components toward
Rust, the best candidates are the ones with stable contracts and mechanical
behavior:

- FlowDefinition/schema validation;
- policy merge and monotonicity checks;
- dispatch governance and egress classification;
- session/AdhocTask DAG readiness calculation;
- run supervision, timeout, and cancellation;
- file/git evidence snapshotting;
- artifact hashing and provenance checks.

The weaker candidates for early Rust migration are the fast-changing reasoning
surfaces:

- Skill prose;
- protocol authoring ergonomics;
- domain doctrine;
- synthesis wording;
- planning heuristics still under product discovery.

#### 20. Architectural Pressure Points

These are the areas most likely to become tangled if boundaries are not named
early:

1. Dispatch plus RunResult normalization: dispatch should govern execution;
   evidence evaluation should govern confidence.
2. Assignment/Run/RunResult chain ownership: one flow should not imply one
   module owns semantic intent, execution attempt, and confidence truth.
3. Protocol graph plus runtime task state: FlowDefinition defines legal shape;
   CoordinationSession/AdhocTask records runtime progress.
4. FlowDefinition policy fields plus dispatch policy resolution: protocol
   definitions declare hints and constraints; Dispatch computes effective
   executor/provider/model/mechanism under governance.
5. Coordinator planning plus domain harness: coordinator proposes; harness
   enriches or rejects; neither dispatches.
6. Work-attached session plus Work lifecycle: session may inform the driver;
   only Work verbs mutate domain-agnostic Work lifecycle, while coding merge,
   worktree, and technical approval behavior stays in the coding domain
   extension.
7. Herdr visibility plus runtime truth: Herdr shows processes; Run/RunResult
   settle truth.
8. Cohort diversity plus dispatch: session/coordinator allocates sibling-aware
   policy inputs; dispatch remains one-Assignment-at-a-time.
9. Agent-led planning plus free-form prose: inline contracts are mandatory;
   absence of a declared protocol must not mean unbounded execution.

#### 21. Suggested Next Discussion Artifact

If this advisory is accepted as useful, the next useful document is a canonical
or near-canonical "Component, Bounded-Context, And Authority Map" for fgOS as a
whole. It should record:

- each high-level component's packaging responsibility;
- each bounded context's model and vocabulary;
- each authority boundary's source of truth and writer;
- state it owns;
- ports it exposes;
- adapters it permits;
- forbidden dependencies;
- whether it belongs to foundation, domain, integration, visibility, or plugin
  layer;
- which seams are active boundaries and which are preserved extension points.

That document should not be a roadmap. It should be an ownership map that lets
implementation slices stay small without losing the architecture, while
also preventing a convenient module boundary from silently becoming authority
over state it does not own.

## Historical source carriage

The complete README and repo-layout-vision units are preserved in the literal
[historical source snapshot](system-architecture/history/component-boundary-source-carriage.md).
They are provenance, not current component names or a live layout contract.
