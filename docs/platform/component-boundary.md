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
- docs/platform/system-architecture/history/component-boundary-advisory-carriage.md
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
| `choice` | — | use-case | T3-event | none | live | fixed-option choice judgments and their decision records; choice kind declarations and option builders | adapter selection (bind); secret storage and resolution; judgments that need investigation or design | 0 | `docs/platform/choice/spec.md` | `packages/choice/`, `core/choice/` |
| `choice-clef` | `choice` | infra | T3-event | none | live | the Clef Workers AI call | choice judgment; secret storage and resolution; adapter selection (bind) | 0 | `docs/platform/choice/spec.md` | `packages/choice/clef/` |
| `choice-event-log` | `choice` | infra | T3-event | none | live | choice decision records appended to the Store | choice judgment; adapter selection (bind) | 0 | `docs/platform/choice/spec.md` | `packages/choice/event-log/` |
| `coding-domain` | `domain-components` | use-case | T7-domain | none | live | coding domain policies, worktree isolation doctrine, merge/catchup, code verification doctrine; the pre-land verification a code branch passes before `fgos land` (domains/coding/AGENTS.md) and the verify config namespace (core/config-standard/verify.yaml, core/config-schema/verify.schema.yaml); product/design, cook, bugfix, and small-change policies; repo scope, footprint, worktree/branch/isolation; merge/catchup, technical approval; coding evidence adapters | generic Work lifecycle; generic Agent Coordination runtime; direct executor launch; final confidence outside Run Result Evaluator | 1 | `docs/platform/component-boundary.md` | `domains/coding/` |
| `coding-pack` | `coding-domain` | entry | T7-domain | none | live | the pack manifest domains/coding/pack.yaml: verbs, sub-verbs, flags, permission rows and the config key of the generated files (generatedFiles); the fgos-coding binary: argument checks against the manifest, project root, and the call into each verb; test selection, verification and evidence: `fgos coding test` (the change's reach, the lists each run kept, the runs) and `fgos coding verify` (the project's declared checks and the evidence keyed by tree); the plan contract check: `fgos coding plan check` and every rule of the plan contract, the fast-lane smallness rule included (domains/coding/rust/src/plan/) | routing a verb to a pack (owned by host-surface: apps/fgos/src/pack_exec.rs); the component authority model and its rules (owned by component-authority) | 1 | `docs/platform/component-authority/spec.md` | `domains/coding/pack.yaml`, `domains/coding/rust/`, `domains/coding/rust/src/authority/mod.rs`, `domains/coding/rust/src/authority/verb.rs` |
| `component-authority` | — | domain | T7-domain | none | live | who owns what: components, subcomponents, doors, contract index, file-to-component mappings; single structural model at packages/component-authority/model/; locate and declare doors for structural registration; the `fgos coding authority` verb of the coding pack: locate, model, declare, render and check | contract contents (owned by providing components); runtime agent confinement (owned by Agent Confinement Authority); business rules and RULs (owned by individual area specs); L1-L10 platform laws and design principles (owned by platform foundations); decision records and historical narratives (owned by individual area specs) | 0 | `docs/platform/component-authority/spec.md` | `domains/coding/rust/src/authority/`, `domains/coding/rust/tests/authority_check_edges.rs`, `domains/coding/rust/tests/authority_check_rules.rs`, `domains/coding/rust/tests/authority_check_score.rs`, `domains/coding/rust/tests/authority_check_verb.rs`, `domains/coding/rust/tests/authority_model_checks.rs`, `domains/coding/rust/tests/authority_verb.rs`, `packages/component-authority/`, `docs/platform/component-authority/` |
| `component-authority-adapters` | `component-authority` | infra | T7-domain | none | live | the ports' implementations the authority verb wires: checkout, backlog rows, model directory, score store, host approvals | the model and its rules (owned by component-authority) | 0 | `docs/platform/component-authority/spec.md` | `domains/coding/rust/src/authority/git.rs`, `domains/coding/rust/src/authority/model_dir.rs`, `domains/coding/rust/src/authority/rows.rs`, `domains/coding/rust/src/authority/score.rs`, `domains/coding/rust/src/host.rs` |
| `config` | — | infra | T1-identity | none | live | configuration files, schemas, and effective config snapshot | secrets storage; lock implementations; yaml parsing | 4 | `docs/platform/config/spec.md` | `packages/config/rust/`, `packages/config/` |
| `containment-port` | `process` | infra | T0-native | none | live | containment port contract and process domain guarantees | attempt envelope; run supervisor process | 2 | `docs/platform/process/spec.md` | `packages/process/contracts/`, `packages/process/rust/src/containment/` |
| `convention` | — | domain | T1-identity | none | live | artifact placement rules; path conventions and slugs; convention check; declaration of the build directories fgOS creates | filesystem operations; state store writes | 1 | `docs/platform/convention/spec.md` | `packages/convention/rust/`, `packages/convention/` |
| `doc-writer-door` | `documentation` | domain | T8-delivery | none | live | documentation write procedure and template enforcement; the write door's ticket and the checks of its write moment (packages/documentation/rust/src/writer_door/); fgos doc ticket sub-verb (wiring apps/fgos/src/wiring/doc_ticket.rs) | document identity axes; admission policy | 0 | `docs/platform/documentation/subcomponents/doc-writer-door/spec.md` | `docs/platform/documentation/subcomponents/doc-writer-door/`, `packages/documentation/rust/src/writer_door/` |
| `document-identity` | `documentation` | domain | T8-delivery | none | live | document axis model, locate before write, and claim units; locate port (packages/documentation/rust); its search runs through semantic-search, space doc-locate; fgos doc locate sub-verb (wiring apps/fgos/src/wiring/doc_locate.rs); Observe kind fgos.doc.locate (packages/documentation/rust/observe-kinds.json); knowledge registry and resolution; retrospective learning and doc indexing; retrospective knowledge capture; doc slot/topic registry, projections, traces; end-user docs index; learning outputs | convention placement; doc checks; the search engine link, index databases, index lifecycle and the embedding model (semantic-search is the search door) | 0 | `docs/platform/documentation/subcomponents/document-identity/spec.md` | `docs/platform/documentation/subcomponents/document-identity/`, `packages/documentation/` |
| `documentation` | — | domain | T8-delivery | none | live | documentation architecture and maintained corpus; doc checks (packages/documentation/rust/src/doc_checks/); fgos doc check sub-verb (wiring apps/fgos/src/wiring/doc_check.rs) | runtime state mutation; code execution | 0 | `docs/platform/documentation/spec.md` | `docs/platform/documentation/`, `packages/documentation/rust/src/doc_checks/` |
| `domain-components` | — | use-case | T7-domain | none | live | domain-specific workflows, skills, task specs, and doctrine | generic runner primitives; state store kernel | 1 | `docs/platform/component-boundary.md` | `domains/` |
| `domain-registry-loader` | — | infra | T7-domain | none | live | runtime definition registry, domain and workflow loader, workflow definition validation; workflow/stage/operation declarations, task-spec/skill references, roles; workflow definition validation/projection | runtime session state; Work lifecycle writes; dispatch target choice; evidence confidence; setup/distribution config authority | 1 | `docs/platform/component-boundary.md` | `scripts/lib/domain-dirs.mjs` |
| `durable-file` | — | infra | T0-native | none | live | atomic and durable file write primitives, fsync | file contents; lock acquisition | 1 | `docs/platform/component-boundary.md` | `packages/durable-file/` |
| `execution-core` | — | infra | T5-execution | dispatcher | live | unit run execution loop; run admission and settlement; posture enforcement; Run creation; in-process Run mechanism; dispatch planning and launch; executor adapter invocation; confinement request assembly; Assignment-to-DispatchPlan resolution; governance/egress; launch, timeout, cancellation, retry attempt metadata | seat ranking; work lifecycle; git merge; Semantic operation choice; evidence confidence; coding merge/approval | 18 | `docs/platform/runner/spec.md` | `packages/execution/engine/`, `packages/execution/rust/`, `packages/execution/` |
| `executor-model` | `execution-core` | infra | T5-execution | dispatcher | live | executor model and derived facts; executor doctor judgments | seat ranking; dispatch launch | 2 | `docs/platform/runner/contracts/executor-model.md` | `docs/platform/runner/contracts/`, `packages/execution/rust/src/executor_model.rs` |
| `fgos-gateway` | — | entry | T9-surface | surface | live | REST API, MCP gateway, embedded web dashboard bundle | transport internals; in-process runner | 1 | `docs/platform/herdr-web-dashboard/spec.md` | `apps/fgos-gateway/` |
| `fgosd` | — | infra | T3-event | none | live | the guard and worker of the machine daemon and their restart and hang rules; the pulse source of every project: which project is pulsed when, and its limits; the machine files: project entries, wish, installed record and status | what a pulse does (scheduler); OS entries and installing its own binary (packaging-distribution); lock semantics (holder-lock) and process primitives (process) | 1 | `docs/platform/fgosd/spec.md` | `packages/fgosd/` |
| `fleet-coordination` | — | domain | T3-event | none | live | the door for queries and commands from another machine on fleet-query and fleet-command; the rule of who may send and which operations are accepted from another machine; the record of the calls taken or refused; events of its own | envelope structure, channels, delivery and filtering (message-bus); names and meaning of events and operations (the producing or performing component); the link between machines (machine-link); machine keys and pins (identity); the permission table by role (session-host); the Store and mail | 0 | `docs/platform/fleet-coordination/spec.md` | `packages/fleet-coordination/`, `docs/platform/fleet-coordination/` |
| `git` | — | infra | T2-workspace | none | live | git repository operations; worktree allocation and removal; refs management and publication; main-checkout mass-delete verdict | work lifecycle semantics; event stream interpretation | 7 | `docs/platform/git/spec.md` | `packages/git/rust/`, `packages/git/`, `scripts/git-one-door-scan.mjs`, `scripts/lib/git-spawn-match.mjs` |
| `graph` | — | kernel | T0-native | none | live | directed graph analysis, cycle detection, topological sorting | domain-specific graph models | 0 | `docs/platform/graph/spec.md` | `packages/graph/` |
| `group-thinking` | — | use-case | T7-domain | none | live | group-thinking protocol definitions, public request and replay adapters; versioned data-first protocol pack definitions; fgos-group-thinking skill; selects an explicit registered protocol, builds a public request, launches/resumes through coordination surfaces, renders public replay/evidence | session state mutation; terminal authority; visibility legality; aggregation validity; dispatch; Work lifecycle; hidden protocol semantics in prompts/adapters; Group-thinking runtime logic; hidden actor/topology changes; context grants; aggregate validation; specialist authorization; Work/git mutation | 0 | `docs/platform/component-boundary.md` | `core/skills/fgos-group-thinking/` |
| `herdr-transport` | — | infra | T1-identity | none | live | the dashboard reader over fgos JSON verbs: the owner-question source port, its row type, the fgos command builder and dashboard settings, used by herdr-dashboard and apps/fgos-gateway | assignment lifecycle decisions | 0 | `docs/platform/herdr-web-dashboard/spec.md` | `packages/herdr-fgos-common/rust/` |
| `holder-lock` | — | infra | T1-identity | none | live | kernel locks and lock scopes; main checkout mutex; lock registry | writer identity; state store transaction semantics | 12 | `docs/platform/holder-lock/spec.md` | `packages/holder-lock/rust/`, `packages/holder-lock/` |
| `host-runtime` | — | kernel | T0-native | none | live | host command routing and its hand-edited route and manifest contracts; host exit codes; operation provider routing | the verbs themselves; runtime lifecycle truth | 4 | `docs/platform/host-invocation-routing/spec.md` | `packages/host-runtime/` |
| `host-surface` | — | entry | T9-surface | surface | live | CLI/API/plugin/gateway/Herdr/webhook/chat entrypoints; auth, envelopes, visibility; process control, operator diagnostics; cli command dispatch; top-level verb routing; cli IO and exit codes | Work truth; CoordinationSession truth; dispatch governance; evidence confidence; engine lifecycle truth; state store writes; lock acquisition outside doors | 28 | `docs/platform/README.md` | `apps/fgos/`, `apps/fgctl/` |
| `human-gate` | — | domain | T3-event | none | live | gate decision and gate grant; enforcement at guarded steps; whether a recorded answer grants a gate; granting a subject with no ask | the question record; work item status; recording an answer | 0 | `docs/platform/human-gate/spec.md` | `packages/human-gate/`, `docs/platform/human-gate/` |
| `identity` | — | infra | T1-identity | none | live | writer identity minting and verification; machine and project id minting; launcher env scrub | lock authority; claim authority | 2 | `docs/platform/identity/spec.md` | `packages/identity/rust/`, `packages/identity/` |
| `land` | — | use-case | T8-delivery | launcher | live | the land door: commits an accepted change to the trunk through the git and lock ports; the base-overlap refusal; the land attempt record (`fgos.land.attempt`) | work item records and their renders (owned by work-item); plan, backlog and discussion files; verification: tests, gates, regenerate, plan contract (owned by the producing domain, coding-domain for code); git mutation primitives and the merge-slot lock (owned by git and holder-lock); when to land and the reaction to a refusal (owned by supervision) | 1 | `docs/platform/land/spec.md` | `packages/land/`, `docs/platform/land/` |
| `launch-gate` | `run-supervisor` | infra | T4-agent-runtime | none | live | agent process gate, env scrub application, and hard ceiling enforcement | supervisor adoption; seat assignment | 3 | `docs/platform/run-supervisor/spec.md` | `packages/run-supervisor/rust/src/gate/`, `packages/run-supervisor/rust/src/gate.rs`, `packages/run-supervisor/rust/src/go_pipe.rs`, `packages/run-supervisor/rust/src/go_channel.rs` |
| `machine-link` | — | infra | T0-native | none | live | the link key type and its proof in the handshake; connections between two machines; the bytes they carry: hello, frames, their confirmation and their limits | channels, items, the outbox and delivery (message-bus); who is a peer and where the key is kept (message-bus, identity); a process | 0 | `docs/platform/machine-link/spec.md` | `packages/machine-link/`, `docs/platform/machine-link/` |
| `message-bus` | — | infra | T3-event | none | live | the channel table and the services over the link; the item, the outbox and the lock that says a process accepts items; which machines are given to the link as peers, where its key is kept and the switch that closes it; the message-bus process | connections and the bytes they carry (machine-link); mail and its records (agent-mailbox); the machine key, pins and who is who (identity); what a receiver does with an item; truth about work (git and the store); a list of event or operation names, or their meaning (the producing and receiving components) | 0 | `docs/platform/message-bus/spec.md` | `packages/message-bus/`, `core/config-standard/messageBus.yaml`, `core/config-schema/messageBus.schema.yaml` |
| `observe` | — | infra | T3-event | none | live | friction repository and metrics collection; case lifecycle journals and telemetry; Measurement and scorecard calculation across substrate entities (run, session, executor, case, work); case lifecycle and snapshot journals, written as record kinds through RecordDoor under .fgos/observe/records/; independent friction repository (.fgos/observe/friction/); writer shards; store locks (.fgos/observe/.lock); snapshots; declaring ObservationSource / LegacyFrictionSource traits | work item status mutation; work item status/stage mutation; dispatch governance; RunResult confidence truth; Agent Coordination session lifecycle; direct dispatch governance | 3 | `docs/platform/observe/spec.md` | `packages/observe/rust/`, `packages/observe/`, `docs/platform/observe/` |
| `packaging-distribution` | — | infra | T9-surface | surface | live | packaging, release artifacts, and distribution; doctor readiness registry and check execution; setup and global/project config precedence; config defaults, config merge; install/upgrade/distribution health; required binaries/services/directories; doctor checks/fixes registry | runtime lifecycle truth; state store writes; domain workflow execution; Domain behavior; lifecycle mutation; dispatch or evidence truth | 17 | `docs/platform/packaging-distribution/spec.md` | `packages/distribution/`, `install.sh`, `scripts/install.ps1`, `scripts/fgos-shell-integration.sh`, `docs/platform/packaging-distribution/` |
| `platform-foundations` | — | kernel | T0-native | none | designed | pure foundation utilities; common path and text helpers | domain-specific logic; lifecycle writes; direct process control | 0 | `docs/platform/platform-foundations.md` | — |
| `process` | — | infra | T0-native | none | live | process liveness judgement; process signalling and process domain facts | attempt supervision; run lifecycle; terminal control | 6 | `docs/platform/process/spec.md` | `packages/process/rust/` |
| `project-direction` | — | kernel | T0-native | none | live | vision and mission statement by pointer; strategic themes, their ids, rank, status and review date; the strategic theme file shape | goal records, their facts and the backlog door; pull order; operating orders | 0 | `docs/platform/project-direction/spec.md` | `docs/platform/project-direction/`, `plans/strategic-themes.md` |
| `questions` | — | domain | T3-event | none | live | owner question shape and states; questions verbs and receipt hook; every answer to a question, a gate's ask included | workflow gates; wake-up of idle asker; whether an answer grants a gate | 0 | `docs/platform/questions/spec.md` | `packages/questions/`, `docs/platform/questions/` |
| `resource-referee` | — | kernel | T0-native | none | live | resource referee evaluation and claim arbitration | resource locking; filesystem state | 0 | `docs/platform/resource-referee/spec.md` | `packages/resource-referee/` |
| `run-result` | — | infra | T5-execution | none | live | Worker result parsing; evidence collection coordination; artifact freshness/provenance checks; confidence decision; RunResult normalization; failure classification for one Assignment Run; run outcome derivation; evidence policy evaluation; result normalization | Executor launch; provider choice; Work lifecycle; session completion policy; domain-specific evidence collection ownership | 0 | `docs/platform/runner/spec.md` | `packages/run-result/`, `packages/execution/rust/src/run_result/` |
| `run-supervisor` | — | infra | T4-agent-runtime | none | live | attempt supervision and receipts; adopt door and cleanup; attempt timeout enforcement; head request socket (a confined head's route to host verbs, head_request.rs); run directory listing (assignment_layout.rs) | terminal pane control; provider selection; work evaluation | 7 | `docs/platform/run-supervisor/spec.md` | `packages/run-supervisor/rust/`, `packages/run-supervisor/`, `docs/platform/run-supervisor/` |
| `runner` | — | use-case | T8-delivery | launcher | live | runner paths and repo locks; agent definitions and rigor rules; cross-flow routing; park/halt behavior; invoking lifecycle verbs and dispatch surfaces | work lifecycle; state store truth | 0 | `docs/platform/runner/spec.md` | `docs/platform/runner/` |
| `scheduler` | — | use-case | T3-event | none | live | the job table and its merge of built-in and project rows; the pulse: which due job starts, which is skipped; run records and one-off due entries | any job's work (watcher detects, keeper keeps); the sender of the pulse (fgosd) and its OS entry (managed-timer door); lock semantics (holder-lock) | 0 | `docs/platform/scheduler/spec.md` | `packages/scheduler/`, `core/config-standard/scheduler.yaml`, `core/config-schema/scheduler.schema.yaml` |
| `seat-binding` | — | infra | T5-execution | dispatcher | live | seat ranking and tier ladder; account assignment policy; executor binding; executor/provider/model/tier/mechanism selection; exactly two routing identities (capability, executor-id); purpose/--for is capability compatibility syntax; job is not a routing identity (ADR-004 (reserved unused job routing identity)) | execution launch; transport; confinement; seat list; Semantic operation choice; Work lifecycle; evidence confidence; coding merge/approval | 0 | `docs/platform/seat-binding/spec.md` | `packages/seat-binding/rust/`, `packages/seat-binding/` |
| `secrets` | — | infra | T1-identity | none | live | secrets storage and credential retrieval | config file parsing | 0 | `docs/platform/secrets/spec.md` | `packages/secrets/` |
| `semantic-search` | — | kernel | T0-native | none | live | pkm linking: the only crate whose manifest names a pkm-* dependency, and the one pkm pin (packages/semantic-search/rust); search space declarations (packages/semantic-search/spaces.v1.json): id, owner, question, door, corpus, threshold, worker and worker idle time of every space; index databases, derived from the space id under .fgos/runtime/search-spaces/<id>/; rebuildable views, never source state; index lifecycle of every space: status, stop, reset and run (fgos search-space), and the worker entry a space runs in; the embedding model check and fetch, the machine model folder, and the semanticSearch config namespace (semanticSearch.modelSource); pkm's licence copies (packages/semantic-search/third-party/pkm) | what a consumer's door ranks or filters; process spawning; a query over several spaces or a merged score across spaces | 1 | `docs/platform/semantic-search/spec.md` | `packages/semantic-search/` |
| `session-host` | — | infra | T3-event | none | live | agent session placement port; direct and terminal adapters; lineage folder of a head | pane allocation record; containment or receipts; identity minting | 2 | `docs/platform/session-host/spec.md` | `packages/session-host/`, `docs/platform/session-host/` |
| `session-rotation` | — | infra | T2-workspace | none | live | session rotation mechanics; session handoff contract | work lifecycle writes; identity minting | 0 | `docs/platform/session-host/spec.md` | `packages/session-host/rust/src/rotation/` |
| `store` | — | infra | T3-event | none | live | the event database, exchange between clones, refs/fgos/events publication; event streams and causal ordering | event schema definitions; business projection logic | 3 | `docs/platform/store/spec.md` | `packages/store/`, `docs/platform/store/` |
| `store-core` | `store` | kernel | T3-event | none | live | event envelope and causal order; the form of a ledger declaration; the ports of the store | input or output of any kind; a component's name; git, SQL, lock or link mechanics | 1 | `docs/platform/store/spec.md` | `packages/store/rust/core/` |
| `store-git` | `store` | infra | T3-event | none | live | the commit form of event refs; reading legacy history | when to push and which ledger goes | 1 | `docs/platform/store/spec.md` | `packages/store/rust/git/` |
| `store-open` | `store` | entry | T3-event | none | live | the only door that opens a store; conversion of an old store | rules of the store; anything a component imports | 1 | `docs/platform/store/spec.md` | `packages/store/rust/open/` |
| `store-sqlite` | `store` | infra | T3-event | none | live | SQL on store data | rules of sync, order or pace | 1 | `docs/platform/store/spec.md` | `packages/store/rust/sqlite/` |
| `supervision` | — | use-case | T8-delivery | orchestrator | live | project supervisor orchestration; plan admission and the pending footprint widen records; portfolio status and plan lane pool; when a plan lands and the reaction to a land refusal | work item state writes; git mutation primitives and the merge-slot lock (owned by git and holder-lock); the land door (owned by land) | 0 | `docs/platform/supervision/spec.md` | `packages/supervision/`, `core/watcher/`, `core/skills/fgos-supervisor/`, `core/config-standard/supervisor.yaml`, `core/config-standard/watcher.yaml` |
| `terminal-control` | — | infra | T2-workspace | none | live | terminal pane allocation and lifecycle; multiplexer driver port | run supervision; containment; agent protocol | 1 | `docs/platform/terminal-control/spec.md` | `packages/terminal-control/rust/`, `packages/terminal-control/` |
| `work-item` | — | domain | T8-delivery | launcher | live | work item identity, status, and stage; structured item facts as Store events; the `fgos backlog` door and the item view and its queries; related refs, context refs, document refs; human gates on an item; plan and discussion claim facts and the `fgos backlog claim` verb; the checkpoint: reverse load, render and landing of its own files (`fgos backlog checkpoint`); the read-only Work observation source over the project stream's Work events | Work's frozen runner claim and return; Work lifecycle verbs; unit execution; assignment membership; git merge and worktree mutation; Agent runtime; executor choice; evidence confidence; coding merge/worktree/technical approval | 0 | `docs/platform/work-state/spec.md` | `packages/work-state/`, `packages/work-item/`, `docs/platform/work-state/`, `scripts/check-decision-citation-drift.mjs` |
| `workflow` | — | infra | T6-workflow | driver | live | workflow guide and case ledger; admission port implementation; reservations and route events | git mutation; work status; locks; unit execution | 4 | `docs/platform/workflow/spec.md` | `packages/workflow/`, `docs/platform/workflow/` |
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
| historical component-boundary advisory (provenance only) | [component-boundary-advisory-carriage.md](system-architecture/history/component-boundary-advisory-carriage.md) |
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

## Provenance

Two historical snapshots hold the text this document used to carry. They are provenance, not current component names,
a live layout contract or an authority claim:

- the complete README and repo-layout-vision units, in the literal
  [historical source snapshot](system-architecture/history/component-boundary-source-carriage.md);
- the component-boundary advisory (21 sections of proposal text, "Canonical for: nothing"), moved verbatim to
  [component-boundary-advisory-carriage.md](system-architecture/history/component-boundary-advisory-carriage.md).
