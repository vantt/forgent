# Platform Documentation

```txt
Document type: Platform portal
Audience: Human reviewer, architect, maintainer, agent
Purpose: Route readers through platform-wide and area-specific fgOS docs
Design status: Accepted
Implementation: Partial
Provenance: Promoted from documentation-system redesign
Writer type: Human + agent coauthor
Canonical for: Platform documentation entry and area registry
Use this when: You need to understand or change fgOS platform behavior or design
Do not use this for: User-facing task guidance or generated indexes
Last reviewed: 2026-09-25
Related:
- `docs/platform/governance.md`
- `docs/platform/documentation/history/switchboard.md`
- `docs/reading-map.md`
Supersedes: Transitional legacy-source delegations; preserved provenance does not establish current authority
Superseded by: None recorded
```

This is the portal for fgOS platform documentation.

## 1. Platform-wide Anchors

These docs are cross-area authority and live directly under `docs/platform/` in
the target structure.

| Entry | Role | Current exact owner / retained scope |
|---|---|---|
| [vision.md](vision.md) | Whole-platform mission and direction | [vision.md](vision.md); retained [binding laws](platform-foundations.md) and [original lifecycle direction](vision.md) keep their scopes |
| [intent-preservation-ledger.md](intent-preservation-ledger.md) | Whole-platform preserved intent | [intent-preservation-ledger.md](intent-preservation-ledger.md), with exact design/evidence distinctions |
| [platform-foundations.md](platform-foundations.md) | Orientation, non-law rules and carried decision narratives | [platform-foundations.md](platform-foundations.md) exclusively owns complete binding laws |
| [architecture-map.md](architecture-map.md) | Architecture entry | Retained [full map](architecture-map.md); exact boundary owner [component-boundary.md](component-boundary.md) |
| [component-boundary.md](component-boundary.md) | Component boundaries and responsibilities | [component-boundary.md](component-boundary.md), no retiring-tree delegation |
| [herdr-web-dashboard/contracts/](herdr-web-dashboard/contracts/) | Cross-area contracts | Retained [handoff contract](runner/contracts/routing-handoff.md) and explicit contract-level owners |

## 2. Area Registry

Target area docs live at `docs/platform/<area>/`. Owner rows below are generated from `packages/component-authority/model/`; edit the model (the YAML files) and run `fgos coding authority render`.

<!-- generated:component-authority:readme-owner-table -->
Component owners, one row per component and subcomponent, sorted by id. <!-- rendered from packages/component-authority/model/ by `fgos coding authority render`; edit the model, never this block -->

| Component | Parent | Role | Owner doc | Paths |
| --- | --- | --- | --- | --- |
| `agent-confinement` | — | Single authority for agent isolation, container boundaries, and sandboxing. In agent-harness terms it is the safety and guardrails layer: the guardrails that confine agent processes in a sandbox and refuse unsafe writes outside their grant; the agent CLI's own permission prompts stay inside it. | `docs/platform/agent-confinement/spec.md` | `docs/platform/agent-confinement/`, `packages/execution/engine/src/confinement/` |
| `agent-context-engine` | — | One checked store of every fgOS rule: the rule schema, the when: key registry, composition and write-time checks; it hands the start-context component one effective rule set with a digest. | `docs/platform/agent-context-engine/spec.md` | `packages/agent-context-engine/`, `docs/platform/agent-context-engine/` |
| `agent-mailbox` | — | Placing a mail from one agent session into context of the right live head. | `docs/platform/agent-mailbox/spec.md` | `packages/mailbox/`, `docs/platform/agent-mailbox/` |
| `agent-protocol` | — | Pure per-CLI adapters (claude, codex, agy, pi, omp) translating CLI output to status. | `docs/platform/agent-protocol/spec.md` | `packages/agent-protocol/`, `docs/platform/agent-protocol/` |
| `agent-start-context` | — | The one composer of the text every fgOS-started agent receives: it fills start facts from live data, selects the agent context engine's rules by when:, places payloads and contributor blocks, applies the delivery budget and writes one record per start. In agent-harness terms it is the context manager at start: it decides what goes into the prompt context of an agent; the context window inside one session stays with the agent CLI. | `docs/platform/agent-start-context/spec.md` | `packages/agent-start-context/`, `docs/platform/agent-start-context/` |
| `canonical-json` | — | Authority for canonical JSON bytes per RFC 8785. | `docs/platform/component-boundary.md` | `packages/canonical-json/` |
| `choice` | — | One verb for fixed-option judgments: pick one option from a small closed set, through a model port, with every call logged. | `docs/platform/choice/spec.md` | `packages/choice/`, `core/choice/` |
| `choice-clef` | `choice` | The ChoiceModel adapter for Clef on Workers AI: one HTTPS call with the two secrets read through the secrets seam. | `docs/platform/choice/spec.md` | `packages/choice/clef/` |
| `choice-event-log` | `choice` | The DecisionLog adapter of the choice use case: appends choice.answered and choice.settled to the Store under the caller's writer identity. | `docs/platform/choice/spec.md` | `packages/choice/event-log/` |
| `coding-domain` | `domain-components` | Coding Domain Core, policies, repo scope, footprint, worktree isolation, merge catchup, and code verification doctrine. Its planning skills and plan contract are the planning module of the agent harness: they break a goal into a plan with phases before execution. | `docs/platform/component-boundary.md` | `domains/coding/` |
| `coding-pack` | `coding-domain` | The coding domain pack: its manifest declares the verbs the host routes as `fgos coding <verb>`, and its binary fgos-coding runs them. | `docs/platform/component-authority/spec.md` | `domains/coding/pack.yaml`, `domains/coding/rust/`, `domains/coding/rust/src/authority/mod.rs`, `domains/coding/rust/src/authority/verb.rs` |
| `component-authority` | — | Defines the single structural model of layers, components, doors, contracts, and file-to-component mappings, and runs the architecture gate: its layering check can check and rate the foundation architecture against the layering rules at plan review, land and release. | `docs/platform/component-authority/spec.md` | `domains/coding/rust/src/authority/`, `domains/coding/rust/tests/authority_check_edges.rs`, `domains/coding/rust/tests/authority_check_rules.rs`, `domains/coding/rust/tests/authority_check_score.rs`, `domains/coding/rust/tests/authority_check_verb.rs`, `domains/coding/rust/tests/authority_model_checks.rs`, `domains/coding/rust/tests/authority_verb.rs`, `packages/component-authority/`, `docs/platform/component-authority/` |
| `component-authority-adapters` | `component-authority` | The adapters of the component authority verb: the checkout's tracked files and commit trees, the backlog row files, the model directory, the score measure in the store, and the owner answers asked of the host. | `docs/platform/component-authority/spec.md` | `domains/coding/rust/src/authority/git.rs`, `domains/coding/rust/src/authority/model_dir.rs`, `domains/coding/rust/src/authority/rows.rs`, `domains/coding/rust/src/authority/score.rs`, `domains/coding/rust/src/host.rs` |
| `config` | — | Configuration authority: project and global config and schema. | `docs/platform/config/spec.md` | `packages/config/rust/`, `packages/config/` |
| `containment-port` | `process` | OS-neutral process domain per attempt with drivers and containment guarantees. | `docs/platform/process/spec.md` | `packages/process/contracts/`, `packages/process/rust/src/containment/` |
| `convention` | — | Deterministic artifact names, repository-relative placement, path classification, and conformance checking. | `docs/platform/convention/spec.md` | `packages/convention/rust/`, `packages/convention/` |
| `doc-writer-door` | `documentation` | Defines the one door through which any agent writes, changes, or moves documentation. | `docs/platform/documentation/subcomponents/doc-writer-door/spec.md` | `docs/platform/documentation/subcomponents/doc-writer-door/`, `packages/documentation/rust/src/writer_door/` |
| `document-identity` | `documentation` | Defines how maintained documentation is placed in axes so writers find before create. | `docs/platform/documentation/subcomponents/document-identity/spec.md` | `docs/platform/documentation/subcomponents/document-identity/`, `packages/documentation/` |
| `documentation` | — | Platform documentation umbrella, architecture docs, and maintained doc tree. | `docs/platform/documentation/spec.md` | `docs/platform/documentation/`, `packages/documentation/rust/src/doc_checks/` |
| `domain-components` | — | Domain-specific behavior, workflows, skills, task specs, and doctrine. | `docs/platform/component-boundary.md` | `domains/` |
| `domain-registry-loader` | — | General runtime definition registry and config loader for domains, workflows, and declarations. | `docs/platform/component-boundary.md` | `scripts/lib/domain-dirs.mjs` |
| `durable-file` | — | Authority for how records reach disk durably: temp file, fsync, atomic install. | `docs/platform/component-boundary.md` | `packages/durable-file/` |
| `execution-core` | — | Single authority for how a Unit runs (mechanism, posture, gates) through run door. In agent-harness terms it is the execution engine around the agent CLI: the one door to run an agent unit, drive its attempt and settle its result. | `docs/platform/runner/spec.md` | `packages/execution/engine/`, `packages/execution/rust/`, `packages/execution/` |
| `executor-model` | `execution-core` | Authority for what an executor entry means and facts derived from it. In agent-harness terms it holds the tool registry fgOS controls: the invocation arguments that set the catalog of tools an agent may call and which tools are allowed; the tool loop itself stays inside the agent CLI. | `docs/platform/runner/contracts/executor-model.md` | `docs/platform/runner/contracts/`, `packages/execution/rust/src/executor_model.rs` |
| `fgos-gateway` | — | Detached gateway daemon serving REST API, MCP search/execute, and embedded web dashboard. | `docs/platform/herdr-web-dashboard/spec.md` | `apps/fgos-gateway/` |
| `fgosd` | — | The one daemon of a user account: a guard keeps a worker alive, and the worker pulses the scheduler of every fgOS project on the machine. It does no business work, and stopping it never ends what a pulse started. | `docs/platform/fgosd/spec.md` | `packages/fgosd/` |
| `fleet-coordination` | — | The one closed, recorded door through which another of the owner's machines asks this one a listed question or starts and stops a head here. | `docs/platform/fleet-coordination/spec.md` | `packages/fleet-coordination/`, `docs/platform/fleet-coordination/` |
| `git` | — | Repository facts, typed Git operations, index, refs, worktrees, and WAL recovery. | `docs/platform/git/spec.md` | `packages/git/rust/`, `packages/git/`, `scripts/git-one-door-scan.mjs`, `scripts/lib/git-spawn-match.mjs` |
| `graph` | — | Deterministic facts about directed graphs with typed edges and exclusion pairs. | `docs/platform/graph/spec.md` | `packages/graph/` |
| `group-thinking` | — | Versioned group-thinking protocol pack definitions and skill for structured multi-agent deliberation. | `docs/platform/component-boundary.md` | `core/skills/fgos-group-thinking/` |
| `herdr-transport` | — | The work-dashboard reader shared by the herdr dashboard plugin and the gateway: it reads the owner questions by running fgos JSON verbs and reads the dashboard's own toggles from effective config. | `docs/platform/herdr-web-dashboard/spec.md` | `packages/herdr-fgos-common/rust/` |
| `holder-lock` | — | Authority for who holds which resource as kernel sees it, lock registry, and state root resolution. | `docs/platform/holder-lock/spec.md` | `packages/holder-lock/rust/`, `packages/holder-lock/` |
| `host-runtime` | — | The shared host runtime crate: exit codes, contract loading, civil time, and the routing of a host command to its operation provider. | `docs/platform/host-invocation-routing/spec.md` | `packages/host-runtime/` |
| `host-surface` | — | CLI entrypoints, top-level verbs, argument parsing, and command execution. | `docs/platform/README.md` | `apps/fgos/`, `apps/fgctl/` |
| `human-gate` | — | The one authority that decides whether a guarded step needs a human, records the question, turns a human answer into a grant and refuses a guarded step without one. | `docs/platform/human-gate/spec.md` | `packages/human-gate/`, `docs/platform/human-gate/` |
| `identity` | — | Foundation authority for writer, machine, and project identities. | `docs/platform/identity/spec.md` | `packages/identity/rust/`, `packages/identity/` |
| `land` | — | Commits an accepted change to the trunk: a branch merged cleanly onto the current tip, refused when the trunk changed the same paths since the branch's base, or exact main-checkout paths, pushed, published and recovered under the merge slot. It runs no command and reads no plan, backlog or rendered file. | `docs/platform/land/spec.md` | `packages/land/`, `docs/platform/land/` |
| `launch-gate` | `run-supervisor` | Process root of the agent inside containment domain, owns IO, GO signal, and ceiling. | `docs/platform/run-supervisor/spec.md` | `packages/run-supervisor/rust/src/gate/`, `packages/run-supervisor/rust/src/gate.rs`, `packages/run-supervisor/rust/src/go_pipe.rs`, `packages/run-supervisor/rust/src/go_channel.rs` |
| `machine-link` | — | The link between two of the owner's machines: it listens and dials on the addresses it is given, accepts the keys it is given and carries opaque frames. It knows no service, channel or receiver. | `docs/platform/machine-link/spec.md` | `packages/machine-link/`, `docs/platform/machine-link/` |
| `message-bus` | — | The protocol on top of machine-link that lets the owner's machines learn of each other's work within seconds: it carries items on declared channels between confirmed machines and hands each to the component that owns that kind of goods. It keeps nothing that must not be lost; git carries that. | `docs/platform/message-bus/spec.md` | `packages/message-bus/`, `core/config-standard/messageBus.yaml`, `core/config-schema/messageBus.schema.yaml` |
| `observe` | — | Measurement and scorecard calculation across substrate entities, metrics, friction repository, and shards. In agent-harness terms it is the feedback and observation loop: it observes agent runs, scores results and feeds signals back. | `docs/platform/observe/spec.md` | `packages/observe/rust/`, `packages/observe/`, `docs/platform/observe/` |
| `packaging-distribution` | — | Packaging, distribution, installation, upgrade, and doctor readiness. | `docs/platform/packaging-distribution/spec.md` | `packages/distribution/`, `install.sh`, `scripts/install.ps1`, `scripts/fgos-shell-integration.sh`, `docs/platform/packaging-distribution/` |
| `platform-foundations` | — | Core platform utilities, foundation laws L1-L10, and cross-cutting helpers. | `docs/platform/platform-foundations.md` | — |
| `process` | — | Process liveness, signalling by identity, and native process facts door. | `docs/platform/process/spec.md` | `packages/process/rust/` |
| `project-direction` | — | The direction of a project above its goals: its vision, its mission and the ordered strategic themes, in a common shape every project that uses fgOS follows; the content of each project lives at a path taken from `fgos convention`. | `docs/platform/project-direction/spec.md` | `docs/platform/project-direction/`, `plans/strategic-themes.md` |
| `questions` | — | One authority for questions a session sends to owner: asked, stored, answered, received. | `docs/platform/questions/spec.md` | `packages/questions/`, `docs/platform/questions/` |
| `resource-referee` | — | Applying ruleset data to facts about units and resource claims. | `docs/platform/resource-referee/spec.md` | `packages/resource-referee/` |
| `run-result` | — | Evidence and confidence boundary for assignment run results. | `docs/platform/runner/spec.md` | `packages/run-result/`, `packages/execution/rust/src/run_result/` |
| `run-supervisor` | — | Rust supervisor process owning attempt lifecycle, deadlines, containment domain, and adopt door. | `docs/platform/run-supervisor/spec.md` | `packages/run-supervisor/rust/`, `packages/run-supervisor/`, `docs/platform/run-supervisor/` |
| `runner` | — | Top-level runner orchestration, paths, locks, rigor, and agent definitions. | `docs/platform/runner/spec.md` | `docs/platform/runner/` |
| `scheduler` | — | The one component that knows what is due when: it starts each due recurring job of the job table in its own process under its own lock, skips a job still running, records each run, and raises one event for each one-off entry that falls due. It runs no job's work and orders no job. | `docs/platform/scheduler/spec.md` | `packages/scheduler/`, `core/config-standard/scheduler.yaml`, `core/config-schema/scheduler.schema.yaml` |
| `seat-binding` | — | Authority for which executor, invocation, model, effort, tier and account runs an agent seat. In agent-harness terms it is the model interface fgOS holds: which language model provider, model and account an agent calls; the model call itself stays inside the agent CLI. | `docs/platform/seat-binding/spec.md` | `packages/seat-binding/rust/`, `packages/seat-binding/` |
| `secrets` | — | Secrets vault and safe token management. | `docs/platform/secrets/spec.md` | `packages/secrets/` |
| `semantic-search` | — | The one door to search by meaning: the only crate that links pkm and opens an index database. Each search space is declared once (id, owner, question, door, corpus, threshold, worker) and a query names exactly one space. | `docs/platform/semantic-search/spec.md` | `packages/semantic-search/` |
| `session-host` | — | Authority for placing an agent session, worker or head: start, alive, front, retire. | `docs/platform/session-host/spec.md` | `packages/session-host/`, `docs/platform/session-host/` |
| `session-rotation` | — | Session handoff and rotation mechanics across session boundaries. | `docs/platform/session-host/spec.md` | `packages/session-host/rust/src/rotation/` |
| `store` | — | Authority for how an fgOS event becomes durable on this machine, is passed between machines, is put into git on refs/fgos/*, and is read back. | `docs/platform/store/spec.md` | `packages/store/`, `docs/platform/store/` |
| `store-core` | `store` | The store's envelope, order, ledger declaration, ports and the rules over them, with no input or output. | `docs/platform/store/spec.md` | `packages/store/rust/core/` |
| `store-git` | `store` | The durable port of the store on git, and the door that reads legacy history. | `docs/platform/store/spec.md` | `packages/store/rust/git/` |
| `store-open` | `store` | Opening a store: the adapters put into the ports, and the conversion of an old store. | `docs/platform/store/spec.md` | `packages/store/rust/open/` |
| `store-sqlite` | `store` | The local-storage port of the store over SQLite. | `docs/platform/store/spec.md` | `packages/store/rust/sqlite/` |
| `supervision` | — | Coordinates the plans of a project with no person sitting by. In agent-harness terms it is the top of the orchestration layer: it lets fgOS coordinate many agents, choose the next work and hand off between agents, with runner, work-state, workflow and the agent mailbox beneath it. | `docs/platform/supervision/spec.md` | `packages/supervision/`, `core/watcher/`, `core/skills/fgos-supervisor/`, `core/config-standard/supervisor.yaml`, `core/config-standard/watcher.yaml` |
| `terminal-control` | — | Foundation component for terminal multiplexer pane allocation and key addressing. | `docs/platform/terminal-control/spec.md` | `packages/terminal-control/rust/`, `packages/terminal-control/` |
| `work-item` | — | The domain-agnostic work item record: identity, structured facts in the Store, the `fgos backlog` door, the view and its queries, and the status and stage design. | `docs/platform/work-state/spec.md` | `packages/work-state/`, `packages/work-item/`, `docs/platform/work-state/`, `scripts/check-decision-citation-drift.mjs` |
| `workflow` | — | Workflow guide schema, case ledger, reservations, admission, and worktree binding. | `docs/platform/workflow/spec.md` | `packages/workflow/`, `docs/platform/workflow/` |
| `write-scope` | — | Authority for what a declared path scope means and whether two scopes overlap. | `docs/platform/write-scope/spec.md` | `packages/write-scope/` |
| `yaml-document` | — | Lossless reading, editing, and merging of YAML documents with positions. | `docs/platform/yaml-document/spec.md` | `packages/yaml-doc/` |
<!-- /generated:component-authority:readme-owner-table -->

Hand-written registry rows the model does not hold (non-component areas and portal links retained from the prior area registry):

| Area | Current exact owner / retained scope |
|---|---|
| [runner](runner/README.md) | [runner/spec.md](runner/spec.md), exact contracts/rules/decisions linked there; retained root handoff contract |
| [work-state](work-state/README.md) | [work-state/spec.md](work-state/spec.md), exact area contracts; retained root CLI I/O authority |
| [packaging-distribution](packaging-distribution/README.md) | [Area spec](packaging-distribution/spec.md), exact contracts and implementation alignment, not legacy-source fallback |
| [host-invocation-routing](host-invocation-routing/README.md) | Exact area contracts/architecture/decisions linked by the portal |
| [convention](convention/spec.md) | [convention/spec.md](convention/spec.md) — implemented executable naming and placement authority; no document-body health rules |
| [component-authority](component-authority/spec.md) | [component-authority/spec.md](component-authority/spec.md) — single structural model of authority, components, doors, contracts, and file mapping; holds design ownership and grants no runtime permission |
| [agent-mailbox](agent-mailbox/spec.md) | [agent-mailbox/spec.md](agent-mailbox/spec.md) — first slice signed at G0 on 2026-10-20 (numeric values and later parts stay proposals; implementation not started): first slice is delivery of a mail into a live agent session (Claude Code, Codex, agy, one machine, same project; the recipient is an independently started head, never a runner Unit attempt); acknowledgement, expiry and cross-machine are recorded as later parts; V-011 narrowed by V-013 (2026-10-20); revised after a second architecture panel before signing |
| [secrets](secrets/spec.md) | [secrets/spec.md](secrets/spec.md) — draft proposal, not signed: where a secret lives, one resolver and one `${VAR}` expansion that fails loud, a `SecretSource` port (first adapter a 0600 file), login-store writers per agent CLI, and trust rules for loading a secret into the one process that needs it; config loading depends on it later |
| [agent-coordination](agent-coordination/README.md) | Surviving current contracts and qualified design; retired-engine records are history, execution uses runner/Workflow |
| system-architecture | Architecture routes: [architecture intent](system-architecture/architecture/architecture-intent.md), [roadmap](system-architecture/architecture/roadmap.md), [workspace topology](system-architecture/architecture/workspace-topology.md), [topology audit](system-architecture/architecture/workspace-topology-audit.md); related [topology roadmap](system-architecture/architecture/workspace-topology-roadmap.md) and [system vision](system-architecture/architecture/system-vision-trong-mem-ngoai-cung.md) |
| [system-overview](system-overview/spec.md) | System overview; use [component boundaries](component-boundary.md#4-current-high-level-components) for current ownership routes |
| [holder-lock](holder-lock/spec.md) | Kernel lock port, registry, predecessor-domain rules and guarantee levels |
| [process](process/spec.md) | Process facts and control; shared judge vectors and platform limits |
| [store](store/spec.md) | The database of the running system: ledgers, sync between linked machines, git as durable place ([D-ADR0105](store/spec.md#lịch-sử-quyết-định)); what is not built is in [its limits](store/spec.md#18-support-matrix-and-known-limits) |
| [agent-confinement](agent-confinement/README.md) | Area portal; retained sources are identified there |
| claude-plugin (retired area) | Absorbed by the `host-surface` component (spec holder: this README); the retained source stays at [claude-plugin/README.md](claude-plugin/README.md) as history |
| decision-citation-drift (retired area) | Absorbed by [work-state](work-state/spec.md), which owns `scripts/check-decision-citation-drift.mjs`; the retained source stays at [decision-citation-drift/README.md](decision-citation-drift/README.md) as history |
| [distillery](distillery/README.md) | Area portal; retained sources are identified there |
| [herdr-web-dashboard](herdr-web-dashboard/README.md) | Area portal; retained sources are identified there |
| [observe](observe/README.md) | Area portal; retained sources are identified there |
| `skills` | domain and skill docs under [../../domains/](../../domains/), [../../.agents/skills/](../../.agents/skills/), [../../plugins/fgOS/skills/](../../plugins/fgOS/skills/) |
| ui-spec (retired area) | Folded into the gateway: see [herdr-web-dashboard](herdr-web-dashboard/spec.md); the retained source stays at [ui-spec/README.md](ui-spec/README.md) and [../ui-spec/](../ui-spec/) for visual contracts |
| `documentation-system` | Full-horizon proposal: [proposals/documentation-system-unification.md](proposals/documentation-system-unification.md); historical documentation migration plan: `plans/260925-documentation-authority-unification/plan.md`; implemented end-user registry foundation: `archive/plans/260825-1841-knowledge-registry/plan.md` |

## 3. Decision Surface

| Status | Question | Where |
|---|---|---|
| Settled | Platform-wide docs live directly under `docs/platform/`; area docs live under `docs/platform/<area>/` | `docs/platform/governance.md` |
| Settled | No `system` folder and no `areas` layer under `docs/platform/` | `docs/platform/governance.md` |
| Historical migration record | Authority-unification execution order | `plans/260925-documentation-authority-unification/plan.md`; this portal does not certify implementation or authorize a further phase |
| Open | Final area list and naming | Inventory and minimum constitution in the historical H1 migration plan |
| Preserved | Full multi-profile Knowledge and Documentation Engine and separate Agent Context Engine | [proposals/documentation-system-unification.md](proposals/documentation-system-unification.md) and [intent-preservation-ledger.md](intent-preservation-ledger.md) |

## 4. How To Change Platform Docs

1. Open [governance](governance.md) for document types, metadata and links; its header records source provenance.
2. Follow governance sections 5 and 8 for the one-owner rule. [The former switchboard](documentation/history/switchboard.md) and [migration authoring rules](documentation/history/migration-authoring-rules.md) are transition evidence, not operative routers.
3. Read this portal and the relevant area portal/spec.
4. Read the relevant vision and intent-preservation ledger when the change
   narrows, stages, or simplifies the full design.
5. Use a discussion scratchpad for multi-round shaping.
6. Promote settled content into the right canonical doc.
7. Update links and verification pointers. For cross-area changes, follow the
   [map registration and verification ritual](system-architecture/history/architecture-map-carriage.md#9-luật-vận-hành-bản-đồ),
   [boundary change rule](component-boundary.md#5-how-to-change) and
   [six-question acceptance test](platform-foundations.md#l5-definition-of-done-sáu-câu-hỏi).

Documentation authoring routes: [types](governance.md#3-document-types),
[metadata](governance.md#5-metadata), [links and boundary checks](governance.md#11-linking-discipline),
[cross-area proposal collection](proposals/README.md), and
[proposal shape](documentation/architecture/documentation-system-design.md#67-proposal).
These are reading links; each linked document states its authority and implementation limits.

## 5. Related Files

| Relationship | File |
|---|---|
| governs docs | [governance.md](governance.md) |
| historical transition evidence, not current routing | [documentation/history/switchboard.md](documentation/history/switchboard.md) |
| migration authoring rules (history) | [documentation/history/migration-authoring-rules.md](documentation/history/migration-authoring-rules.md) |
| routes readers | [../reading-map.md](../reading-map.md) |
| defines platform direction | [vision.md](vision.md) |
| preserves platform intent | [intent-preservation-ledger.md](intent-preservation-ledger.md) |
| defines durable laws | [platform-foundations.md](platform-foundations.md) |
| maps architecture | [architecture-map.md](architecture-map.md) |
| maps component boundaries | [component-boundary.md](component-boundary.md) |
| preserves deferred documentation-system architecture | [intent-preservation-ledger.md](intent-preservation-ledger.md) |
| proposes full documentation operating system | [proposals/documentation-system-unification.md](proposals/documentation-system-unification.md) |
| plans near-term authority unification | `plans/260925-documentation-authority-unification/plan.md` |
