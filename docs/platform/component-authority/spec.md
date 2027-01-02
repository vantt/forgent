# Component Authority Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent, tool author
Purpose: Define the single structural model of layerings, components, doors, contracts, and file-to-component coverage, and the four owners of structure, rules, decision history and documentation
Design status: Accepted (CA-D1..CA-D5, plans/discussions/ds-at6x3xj2ng-component-authority/DISCUSSION.md §4, signed by CA-D5)
Canonical: Yes
Owner: Component authority
Source: domains/coding/rust/src/authority/ (the coding pack); model and contracts in packages/component-authority/
Contracts: packages/component-authority/contracts/
Last reviewed: 2026-12-17
Related:
- docs/platform/component-boundary.md
- docs/platform/architecture-map.md
- docs/platform/platform-foundations.md
- docs/platform/governance.md
- docs/platform/convention/spec.md
- docs/platform/documentation/subcomponents/document-identity/spec.md
- docs/platform/documentation/subcomponents/admission/spec.md
- docs/platform/semantic-search/spec.md
- docs/platform/agent-confinement/spec.md
- docs/platform/system-overview/spec.md
Implementation: Partially implemented
Provenance: Created from plans/discussions/ds-at6x3xj2ng-component-authority/DISCUSSION.md and plan plans/261121-2109-component-authority/plan.md
Writer type: Agent draft writer
Canonical for: Who owns what: layerings, components, subcomponents, doors, contract index, file-to-component coverage, and the locate and declare doors
Use this when: Finding which component owns a door, contract, or path, or where a file stands in each layering, declaring new structural elements, or understanding system authority boundaries
Do not use this for: Runtime agent confinement (Agent Confinement Authority), contract contents, RULs, L1-L10 platform laws, design principles, or decision records
Supersedes: docs/platform/proposals/component-authority-boundary-map.md (retired; last commit e0d208e38)
Superseded by: None recorded
```

## 1. Purpose and boundary

Component Authority is the platform component that answers "who owns what" across fgOS. It maintains a single machine-readable structural model of layerings, components, subcomponents, doors, contracts, and file-to-component coverage.

**Component Authority is a tool of the coding pack.** Its verb is `fgos coding authority` (locate, model, declare, render, check), run by the pack binary `fgos-coding` (`domains/coding/rust/`, stack `T7-domain`), which the host routes to through the pack lane (`docs/platform/host-invocation-routing/spec.md`). The platform core reads neither the model nor this code: a rule unit's owner is a doctrine directory (`docs/platform/agent-context-engine/spec.md`), a backlog row's `area` is a free label, and the fast lane checks only that a row names one. The pack asks the host for an owner's answer (`fgos questions show`, through the activated host when the project has one) and reads the tracked backlog rows itself. Since plan `261215-1236-coding-pack-and-authority` the refusals `area-not-a-component`, `area-model-unreadable` and `row-area-not-a-component` and the score's open-row count (`openRows`) no longer exist.

**Component Authority holds design ownership and grants no runtime permission. It is not Agent Confinement Authority.** Runtime execution boundaries, sandbox containment, and isolation enforcement are owned exclusively by Agent Confinement Authority (`docs/platform/agent-confinement/spec.md`). Component Authority does not enforce runtime permissions, process containment, or operating system guards.

### Owns

- The single machine-readable structural model, in the directory the project's `authority.modelDir` config key names (this repository: `packages/component-authority/model/`; default for every other project: `.fgos/authority/model/`).
- The structural model schema in `packages/component-authority/contracts/model.v1.json`.
- The structure of fgOS: who owns what (components, subcomponents, doors, contract index, file-to-component coverage) and the four layerings that rank every component.
- The `locate` and `declare` doors for discovering and registering structural authority.
- The generation of derived human-readable ownership views across platform documentation.

### Must not own

- **Contract contents**: Schemas, fixtures, golden vectors, and validation logic remain co-located with the providing component (such as each package's `contracts/` directory). Component Authority indexes contracts (metadata, provider, consumers, paths) but never duplicates their contents.
- **Runtime agent confinement**: OS-level sandboxing, bwrap containment, and execution process isolation belong to Agent Confinement Authority (`docs/platform/agent-confinement/spec.md`).
- **Business rules and RULs**: Individual area specifications own their domain and architectural business rules.
- **Platform foundation laws (L1–L10) and design principles**: Platform Foundations (`docs/platform/platform-foundations.md`) exclusively owns core locked design laws and system principles.
- **Decision records and narratives**: Decision narratives (D-ADR, D-ID) remain in each owning area's decision directory or specification.
- **Rule text**: What a rule says, who holds it and whom it applies to belongs to Agent Context Engineering (ACE); this component holds only the data and checks of the rules a machine verifies.

### Four owners

Each job has one owner. No second component, and no document, does the same job.

| Job | Owner | Boundary |
|---|---|---|
| Structure: who owns code, contracts and doors; the layerings | Component authority (this component) | The model at `packages/component-authority/model/`. |
| Rules: the text, who holds it, whom it applies to through `when:`, overlap and conflict | ACE | A rule that an ADR produces is an ACE unit with `Source: D-ADR####`; superseding the ADR edits the unit in the same change. A machine-checked rule has its text in ACE and its data and check here; ACE points to this component, never the reverse. |
| Decision history: why, when, and which decision replaced which | D-ADR records | An ADR's scope is the id of the component that holds the topic. The narrative lives in the "Lịch sử quyết định" section of the row's `spec`, or in the place the row names in its `decisions` field. An old scope id resolves through `aliases`. |
| Documentation: `architecture-map.md`, `component-boundary.md`, `system-overview`, the governance tables | Renders and reading paths | Generated from the model, with no hand-written authority. |

Components are the decision scopes: the holder table of `governance.md` and the scope column of the decision index are read from component rows, and a component row carries the field `decisions` (section 2.2). An old decision kind id resolves through the `aliases` of the component that took it over; decision kinds were retired into component rows, so each component is its own decision scope.

## 2. Data model

Sections 2.1-2.3, the `summary` field, the new section 3.2 checks and the section 4 checks are designed and land with plan `261127-1247-component-authority-layerings` phases 2-7; the render layout lands with plan `261201-1206-component-authority-decision-kinds-and-rendered-prose`.

The structural model stores these row kinds under `packages/component-authority/model/`, validated against `packages/component-authority/contracts/model.v1.json`:

The model files are YAML (`layers.yaml`, `components.yaml`, `contracts.yaml`, `doors/<slug>.yaml`). Only the Rust crate reads them; every other reader, Node tests and code included, takes the loaded model from `fgos coding authority model --json`. The generated ownership views of the platform docs are written by `fgos coding authority render` (`--check` reports drift without writing).

### 2.1 Layerings

Defined in `layers.yaml`. The word "layer" never stands alone in this model: it always comes with the name of a layering.

A **layering** is one view, in its own language, on the same system. It answers its own group of questions, has ordered values and has its own rules. Every layering ranks every `live` or `designed` component, the views may coincide, and they are independent of each other: seeing a component through every layering together shows its role and whether it is organised sensibly (a component that needs many exceptions, or spreads over many values of one layering, plays several roles).

The model declares each layering as one row of `layerings` with these fields:

- `id`: The layering name, also the name of the field that carries its value on a component row.
- `aliases`: Synonyms and legacy names, so `locate` finds the layering by an old word.
- `questions`: The questions the layering answers (more than one).
- `meaning`: One sentence stating what the layering is.
- `granularity`: What gets a value: a component, a path inside a component, or a file path.
- `distinctFrom`: Which other layering it is easily confused with, and how it differs.
- `values`: The ordered values, from top to bottom, each with its own `meaning`. A value may carry `sameAs` (the value of another layering that means exactly the same) or `distinctFrom` (a value of another layering it shares a word with but must not be confused with).
- `rules`: The rule kinds that check this layering (below).
- `source`: Where a value comes from: `declared` (read from the field named after the layering on the component row, plus `exceptions`) or `fromPaths` (derived from a file's path). There is no other source; one that derives a layering from another is added only when a real layering needs it.

The layering row carries no list of known violations. A real violation of a rule is a line in the component's `exceptions` with a reason; there is no baseline file.

The schema, the Rust crate and the architecture test read the value lists from the model; no list of value names is written in code. `domains` stays as the list of domain names (`coding`, `council`, `marketing`) that the `domain-scope` layering reads.

**Rule kinds.** The rule kinds are fixed in code; the model only says which layering uses which kind. There is no general rule interpreter, and adding a kind is a deliberate code change.

| Rule kind | What it checks |
|---|---|
| `order-downward` | A file depends only on a file of its own value or a later one in `values`. A call that runs upward is allowed only as a callback through a port; the dependency still points downward. |
| `isolation` | Files of values at the same level never touch each other. This is the former `domain-siloing`. |
| `port-wiring` | The second value holds the adapters: an adapter reaches the value right after it, where ports are declared, only through a port it implements (a contract whose `port.implementers` names its component and whose `path` covers the port and its argument and return types). Every other edge is judged by `order-downward` alone, so no edge counts twice; only the first value stands above the adapters, so it alone wires an adapter to a port. |

**The four layerings.**

| Layering | Questions | Values (top to bottom) | Granularity | Rules | Source |
|---|---|---|---|---|---|
| `hexagon` | Where does a piece of code stand against the world outside fgOS? Who declares a port, who implements it, who wires it? | `entry`, `infra`, `use-case`, `domain`, `kernel` | A path inside a component: default by component plus path exceptions | `order-downward`, `port-wiring` | `declared` |
| `stack` | Which capability is built on which? | `T0-native` to `T9-surface` (below) | A component, plus exceptions | `order-downward` | `declared` |
| `orchestration-ring` | At what scope is an orchestration decision made? Which role does a component play? | `surface`, `orchestrator`, `launcher`, `router`, `driver`, `dispatcher`, `none` | A component, plus exceptions | `order-downward` on dependencies; shortcut calls downward are allowed and results flow back as return values or port callbacks | `declared` |
| `domain-scope` | Is the code shared, or private to one field? | `core`, `domain` (`domains/<name>/`) | A file path | `isolation` | `fromPaths` |

`hexagon` and `stack` are orthogonal: every stack value holds every hexagon value. `orchestration-ring` is close to `stack` but cannot be derived from it; the two cross-check each other, and a pair ordered in opposite directions is a wrong declaration. The word `domain` appears in three layerings and is told apart by the field name: `hexagon: domain` is the rule core inside a component, `stack: T7-domain` is the Domain capability level, and `domain-scope: domain` is a business domain.

**`stack` values.** `T0-native`, `T1-identity`, `T2-workspace`, `T3-event`, `T4-agent-runtime`, `T5-execution`, `T6-workflow`, `T7-domain`, `T8-delivery`, `T9-surface`. `T4-agent-runtime` is the environment that runs one agent (`run-supervisor`, `launch-gate`, `agent-mailbox`). `T8-delivery` takes a piece of work from the moment it is chosen to the moment it is delivered and durable on main. Domain sits at tier 7 and delivery at tier 8: delivery is not a base level and stands above Domain. The old tier descriptions are the `meaning` of each value. The Work rows `work-state`, `runner` and `supervision` carry `T8-delivery`; the Domain rows `domain-components`, `coding-domain`, `group-thinking` and `domain-registry-loader` carry `T7-domain`; `src/report/knowledge-resolver.mjs` (deleted in c59e306753) is a `T8-delivery` exception of its component.

**`orchestration-ring` values.** The ring speaks the language of orchestration. The original ring names (`strategic`, `activation`, `flow`, `execution`) live in the `aliases` and `meaning` of the values. No value has a class or entity of its own.

| Value | Role |
|---|---|
| `surface` | The only value that talks to the outside. |
| `orchestrator` | Selects which work runs next and babysits work already running until it ends (watching, spotting a stall, recovering, telling a person), as `supervision` does. This differs from `run-supervisor` watching one process (deadline, kill, adopt), which enforces rules and decides no orchestration. |
| `launcher` | Starts one work that was already chosen; called by `orchestrator` or `surface`. |
| `router` | Chooses the domain or workflow by the work and its stage or status. |
| `driver` | A workflow driving the work through its steps to execute it. |
| `dispatcher` | Brokers one run. |
| `none` | Plays no orchestration role: foundations, domain doctrine, documents. |

The ring has `source: declared`, because its names do not map one to one onto `stack`, so no ring value carries `sameAs`. Its rule is `order-downward`: dependencies run only downward, shortcut calls downward are allowed (`surface` to `launcher`, `orchestrator` consulting `dispatcher` directly), and a result that flows back is a return value or a callback through a port, never a dependency.

**Same word, same meaning.** A word shared by two layerings must mean exactly the same thing, declared with `sameAs` on the value and checked at the declare door. `stack.T9-surface` and `orchestration-ring.surface` are `sameAs`, and `stack.T7-domain` and `domain-scope.domain` are `sameAs`. The one declared exception is `hexagon.domain`, which carries `distinctFrom` to `stack.T7-domain` and `domain-scope.domain`: it is the rule core inside a component, not a capability level or a business domain.

**Rules of `hexagon`.** Canonical ports and adapters (Cockburn, Garrido de Paz, Martin's clean architecture, Palermo's onion): dependencies point inward only. (1) Position runs from the outside in: entry, infra, use-case, domain, kernel. (2) Every value imports only inward (`order-downward`): entry may import anything and is the composition root; infra may import domain and kernel; use-case imports domain and kernel and never infra, reaching infra only through a port it declares; domain imports kernel; kernel imports only kernel. (3) Infra imports from use-case only the port it implements and that port's argument and return types (`port-wiring`); adapters hold translation and technology logic, never business rules. (4) Entry is the only place that wires an adapter to a port, because it alone stands outside infra. There are two kinds of port: a driving port (its adapter sits at entry) and a driven port (its adapter sits in infra, or in another internal component through a callback). The side that needs the capability always declares the port.

**Departures by path.** A layering with `declared` source takes a departure for one path in the component's `exceptions` (section 2.2); there is no second exception store. A component that mixes roles, such as `runner`, declares its departures by path with a reason: `anti-loop`, `recovery` and `rigor` are `domain`, and `github-adapter` and `worktree` are `infra`, in `hexagon`; `loop.mjs` is `orchestrator` and `operation-choice.mjs` is `router` in `orchestration-ring`, while the component's own default stays `launcher`. Splitting such a component is its own item, done when worth doing.

### 2.2 Components and subcomponents

Defined in `components.yaml`:
- `id`: Unique identifier (e.g., `component-authority`).
- `canonical`: Primary canonical display name.
- `aliases`: Array of synonyms and alternate terms (e.g., `["ownership registry", "authority ledger"]`).
- `meaning`: Clear single-sentence statement of component purpose, used for `locate` matching (a layering `meaning` is likewise matched by `locate`).
- `summary`: The one sentence the rendered views print for the component (distinct from `meaning`, which `locate` matches). It says what the component does, written once when `declare` registers the component and again when its responsibility changes. `declare` requires it. The rendered views print it; render writes no prose.
- `parent`: Optional parent component ID for hierarchical subcomponents.
- `hexagon`, `stack`, `orchestration-ring`: The component's value for each layering with source `declared`. The field is named after the layering id. Layering values apply only to `live` and `designed` rows.
- `paths`: Array of repository-relative directory or path prefixes owned by the component. It is the one ownership field; there is no separate `source` field. The rendered "Source links" read it. Where two components point at the same crate, the parent keeps the crate and the subcomponent keeps the deeper directory.
- `exceptions`: Per-path overrides `{path, <layering id>?, reason}`; one line may carry a value for several layerings. A real violation of a rule is a line here with a reason.
- `owns`: Array of responsibilities and boundaries owned.
- `mustNotOwn`: Array of explicit non-goals and forbidden boundaries.
- `spec`: Canonical specification path.
- `decisions`: Where the component's decision narrative lives; default is the "Lịch sử quyết định" section of `spec`. An old decision scope id resolves through the `aliases` of the component row.
- `aliases` also carry the id of every row merged into this one or deleted in its favour, so `locate` finds the old name.
- `status`: Lifecycle state (`live`, `designed`, `planned`, `draft`). Status is checked against real code, not trusted from the field: a crate that runs makes the row `live`. `fgos coding authority check` refuses a `live` row with no covered file under its `paths`, no contract it provides and no door it owns (`status-without-code`), and a `designed` or `planned` row with a covered file under its `paths` (`code-without-live-status`).

**A component owns something.** A component row, subcomponent included, owns at least one of: code under `coverage.roots`, a contract it provides, a door; or it is `designed`/`planned` and points to the plan or backlog row that will make it. A row that owns nothing is a section of another component's document, not a component. Documentation under a component's directory is covered by adding the directory to that component's `paths`, not by a row of its own.

**No retired rows.** A `retired` row owns nothing and is deleted: no contract, consumer or path stays on it, every `live` contract has a `live` or `designed` provider, and the old id moves into the `aliases` of the successor. History stays in git and in the decision history. A retired component with no successor leaves no alias.

**Subcomponent or path exception.** A part of a component becomes a subcomponent (a row with `parent`) when it owns something by name of its own: a contract it provides, a door, or its own spec. A part that differs from its component only in a layering value stays a path exception with a reason. A component whose exceptions span several roles is a split candidate: it is recorded as a backlog row, never forced at declare. `declare` refuses `exception-on-subcomponent-path` (an `exceptions` path under the `paths` of a subcomponent of the same component, which describes the part twice, whichever row is declared second) and warns `split-candidate` in its answer (an `exceptions` path that holds the `path` of a contract the component provides; the declare still succeeds).

A **component** is the unit of ownership; a **module** is the unit of packaging (a crate, a package, a directory). Every module belongs to exactly one component, checked through `paths`, so the model has no module row. Reopen this only for a question that `paths` cannot answer.

**Agent-harness vocabulary.** The model has no harness tier, layering or field (decision in section 7). fgOS is the outer harness around the agent CLIs (Claude Code, Codex, omp, pi, agy); each CLI is the inner harness of one agent and keeps the model call, the tool loop and the context window of one session. The nine harness components map onto existing rows below. The first row of each line carries the harness alias and a harness sentence in its `meaning`, so `fgos coding authority locate` answers a question asked in harness words; a phrase that points at several rows lives in that first row's `meaning`, never as a shared alias, because an alias is also a decision-scope name and belongs to one row. The layering values of each row are the model's, shown in the generated views, and are not repeated here.

| Harness component | Inner part held by the agent CLI | Rows that hold the fgOS part (first row: alias) |
| --- | --- | --- |
| Model interface | the model call | `seat-binding` (`agent model interface`), `executor-model`, `agent-protocol` |
| Tool registry | the tool loop and its catalog | `executor-model` (`agent tool registry`), door `agent-hook-table` of `packaging-distribution`, `fgos-gateway` (MCP) |
| Context manager | the context window of one session | `agent-start-context` (`agent context manager`), `agent-context-engine`, `session-rotation` |
| Planning module | the steps inside one turn | `coding-domain` (`agent planning module`), `workflow`, `supervision` (plan admission) |
| Execution engine | the model-tool loop | `execution-core` (`agent execution engine`, which took in `dispatch-transport` in harden 5n), `run-supervisor`, `launch-gate` |
| Memory system | the CLI's file memory | `learning-docs-registry` (`agent memory system`), `store`, `document-identity`, `observe` (friction) |
| Feedback and observation loop | none | `observe` (`agent feedback loop`), `run-result`, the watcher of `supervision` |
| Safety and guardrails | the CLI's own permissions | `agent-confinement` (`agent guardrails`), `launch-gate`, `containment-port`, `write-scope`, `holder-lock`, `component-authority` (architecture gate) |
| Orchestration | none | `supervision` (`agent orchestration layer`), `runner`, `work-item`, `workflow`, `session-host`, `agent-mailbox` |

### 2.3 Coverage

The model declares `coverage.roots` and `coverage.ignore` next to `paths`: they are structural facts of the project, not runtime configuration. For fgOS the roots are `src/`, `bin/`, `packages/`, `apps/` and `domains/`. Every file under a root, minus the ignored ones, of any file type, belongs to exactly one component, resolved by longest `paths` prefix.

Edges are read per language behind one port. Node (import statements, including dynamic `import()`, `require()` and a one-hop re-export) and Rust (`use` and `mod`, plus crate dependencies in `Cargo.toml`) are the readers of step A. A reader for another language is added when a project needs it.

### 2.4 Doors

Defined under `doors/` (one YAML file per door job; the file name is the door's slug):
- `job`: Description of the single-door job being protected.
- `kind`: Door kind identifier (`door`).
- `severity`: Required, one word: `high`, `medium` or `low`, placed right after `kind`. `high` is a live twin or copy that decides a live answer which can disagree; `medium` is a live side that only asks the owner, or live named debt that decides nothing differently; `low` is a twin reached only by dead code, or a row with no debt and no twin. It is returned by `fgos coding authority model --json` and, for a door match, by `fgos coding authority locate` (omitted on every other kind of match).
- `patterns`: Regular expression patterns matching both primitive operations and canonical/alias symbols.
- `primitives`: Regular expression sources of the calls or imports that do the job (for example the rename and fsync pair of an atomic write, `process.kill`, `/proc/`, `Command::new`). Matched on code tokens only.
- `names`: The canonical name plus its aliases, matched as whole identifiers on code tokens only. Comments and string contents never match, and a bare word in prose is never a door (decision 0031).
- `allowed`: Allowed caller files, either plain strings or objects with `{path, count, reason}`. In an allowed file, more matches than `count` fails; outside allowed files any match fails.
- `debt`: Transitional callers awaiting retirement, each with `{path, reason}`. Allowed only on the rows of the named debt list in `checkDoors` (`NAMED_DOOR_DEBT` in `test/architecture.test.mjs`), each with a `retiredBy`; a named row without debt, a named row without `retiredBy` and debt on any other row each fail, and a debt entry whose file no longer matches fails, so the list cannot go stale.
- `reason`: Explanation of why this door exists and how callers are bounded.
- `retiredBy`: Plan, program step or backlog item under which debt entries are eliminated; required wherever `debt` is.
- `owner`: Optional component ID owning the guarded mechanism.

Named debt (the owner's decisions of 2026-11-23, discussion ds-wham5txfkv: no warn-only switch, two rows keep named debt; and 2026-11-24, q-aanvfxaopa option B: all remaining debt is named and retired right after the release): every door row that still holds `debt` when the guard locks is on the list, so the guard runs from the release on, and `261121-2110-component-authority-doors#phase-12` retires them all. Rows `doctor-readiness-registry` (retiredBy S7, the last Node-owned row moves to Rust) and `installation-shim-location` (retiredBy `p-rypvkc3kai`) are the first two named rows; the others keep their own `retiredBy` (`p-24xw2cwdvo`, S7, `p-nwife3i4kc`, the mailbox-verb move, or phase 12). `primitives`, `names` and `count` are checked by the guard and the crate now loads them; no model row writes them until a release carries that crate, after which phase 10b fills them.

### 2.5 Contract index

Defined in `contracts.yaml`:
- `id`: Unique contract identifier (e.g., CTR code or package contract name).
- `canonical`: Canonical contract name.
- `aliases`: Alternate names or legacy designations.
- `meaning`: Clear sentence stating what interaction the contract governs.
- `provider`: Exactly one component ID responsible for publishing and maintaining the contract.
- `consumers`: Array of component IDs consuming the contract. For a `live` contract each consumer must have an edge in the code: an import or crate dependency from a file under its `paths` into a file under the provider's `paths`, or a file under its `paths` that names the contract `path` as text; `fgos coding authority check` refuses a consumer with neither (`consumer-without-edge`). A consumer reached only through a process exec, an event stream or a data file is not listed until the check can read that edge; the gap is a backlog row.
- `guards`: Optional array of guards or checking mechanisms.
- `port`: Optional, present when the contract is a hexagon port: `{kind, implementers}`. `kind` is `driving` or `driven`; `implementers` is an array of component IDs that implement it. The provider is the side that declares the port, the side that needs the capability.
- `version`: Version token or number.
- `path`: Path to contract schema, specification, or definition file.
- `evidence`: Array of test paths, golden vector files, or replay fixtures verifying the contract.
- `status`: Lifecycle status (`live`, `designed`, `planned`).

### 2.6 Files

The former file-to-layer mapping (`files.json`) moved from `docs/architecture-manifest.json` (retired; last commit 00dddf7ae) during model migration and is gone: layering values come from the component rows and their path `exceptions`.

### 2.7 Decision scopes

Decision kinds are not a row kind of the model. Each component row is a decision scope: an ADR scope is a component id, the narrative lives in the `decisions` field of the row (default: the "Lịch sử quyết định" section of its `spec`), and an old kind id resolves through the component `aliases`.

## 3. Operations: `locate` and `declare`

Component Authority provides two operational doors (specified for implementation in sibling plan `plans/261121-2110-component-authority-doors/plan.md`):

### 3.1 `locate`

`locate` accepts a natural language sentence describing an intended task or capability and returns matching components, doors, and contracts.

- **Text rank.** Every row kind is matched against canonical names, recorded aliases, and meaning sentences. An old component id resolves through the `aliases` of its successor. Best first: the sentence is a canonical name, the sentence is an alias, a canonical name inside the sentence, an alias inside the sentence, then the number of words shared with the meaning sentence; ties break by kind, then id.
- When it suggests where code belongs, it answers all four layerings, so the caller sees the component from every view at once.
- **Components are also found by meaning.** The host asks search space `authority` of the semantic-search component (`docs/platform/semantic-search/spec.md`, section 3) which components the sentence means. That space holds the component rows only, one unit per row; contracts and doors are not in it. The component-authority code links neither the search engine nor semantic-search: the host hands it the component ids the search found, best first, cut at the space's threshold.
- **The merge rule.** Contract and door rows are ranked by text as before and keep their place in the list exactly; only the places the text rank gave to components are refilled. Those places take, in order: the components the sentence names (a canonical name or alias match), in text order; then the components found by meaning, in the search's order; then the remaining components of the text rank. A component found only by meaning is added with `matchedOn: "semantic"` and score 0; components that no place is left for follow the list. So a component found both ways ranks above one found by text alone, a named component is never pushed down by the search, and nothing found among contracts and doors moves.
- **The search never makes `locate` fail.** The answer carries `ranking.components`: `meaning` when the search answered, `text` with a `ranking.reason` when it did not (no embedding model, an index still being built when the bound of 20 seconds passed, an index that holds no component row). The first call in a checkout builds the index (5 to 16 seconds measured) and may answer by text; the next call goes on from what was indexed. Each checkout keeps its own index, under its own `.fgos/runtime/`.

### 3.2 `declare`

`declare` registers a new structural row (component, door, or contract), or updates an existing component row with `--update`. The declare kinds are `component`, `door` and `contract`.

Checks at the door, on a new row and on an update alike:

- Every `declared` layering has a value for the component (`hexagon`, `stack`, `orchestration-ring`); a missing one is refused. `domain-scope` is derived from paths.
- The ring is checked against the stack: where `orchestration-ring` puts A above B and `stack` puts A below B, the declaration is refused and the answer names both layerings and the component pair.
- A `sameAs` pair whose two sides disagree on a component is refused.
- A row that owns nothing is refused.
- A `live` contract needs a `live` or `designed` provider.
- A component row carries a `summary`.
- An `exceptions` path under the `paths` of a subcomponent of the same component is refused (`exception-on-subcomponent-path`, section 2.2). An `exceptions` path that holds the `path` of a contract the component provides is not refused: the answer carries a `split-candidate` line in `declared.warnings`.

- Reuses the admission model from Documentation H2 (`docs/platform/documentation/subcomponents/admission/spec.md`): an independent reviewer verifies the declaration within an approved frame.
- **A new component always requires project owner approval**. `--approved-by` names it in one of two forms: the id of an answered owner question (`q-...`), or `discussion:<ds-id>#<D-ID>`, a decision the owner settled in a discussion. The second is accepted only when the work-item record says the discussion is `settled` and the first cell of a row under its "Quyết định đã chốt" heading (section 4) is that D-ID; a discussion that is not settled is refused `approval-not-settled`, an unknown discussion or D-ID `approval-not-answered`. A bare D-ID with no discussion is never accepted.
- When new synonyms are identified, they are recorded as aliases on the existing row to prevent duplicate implementations.
- With `--kind component --update`, the row carries the existing `id` and the fields to change. Each supplied field replaces that field; omitted fields stay unchanged. The merged row passes the same checks as a new component row and needs no owner question or `--approved-by`. The `id` is the lookup key, not a rename target; an unknown id is refused, and changing `parent` is refused. Other row kinds do not support `--update`.
- In the fgOS repository, a successful declaration also re-renders the generated ownership views. If that render fails after the model write, the answer reports the model write and the render failure separately.
- `declare` and `render` act on the caller's own checkout, including a linked worktree when the shell helper appends `--dir` naming its main checkout. An explicit `--dir` targeting another project still selects that project. Their answers name the `root` they write; `render` lists the files written and `declare` includes the view result.

CLI verb shapes:

```text
fgos coding authority locate "<sentence>"
fgos coding authority declare --kind <kind> --row <json|file>
fgos coding authority declare --kind component --update --row <json|file>
```

### 3.3 Adding a field to the model

The model parser is strict: every model struct refuses a field it does not know, so a typo is never read as valid. The model files are read by the activated host, including by the pre-commit rule-unit gate and the pre-land regenerate step (`verify.regenerate.run`), so a branch that adds a field and also uses it is refused until a release that carries the new parser is activated. A new model field therefore lands in two steps: (1) land the parser change alone (`model.rs` and the schema); (2) release and activate it; (3) land the model rows and any rule unit that use the field. The refusal names this section. Reproduce the failure: with a worktree whose `components.yaml` carries a field no layering declares, `echo '{"root":"<worktree>"}' | fgos internal context-engine check --protocol 1 --paths core/instructions/design-principles.md` answers `model file invalid ... unknown field`. A tolerant parser was refused: it would let an old host read a typo as valid, and fields are added rarely.

## 4. Callers and enforcement points

Component Authority is invoked across the system lifecycle:

1. **Documentation**: During discussion and specification authoring, authors call `locate` before creating new component or contract definitions to discover existing authorities, and call `declare` when a new authority is approved.
2. **Planning**: During plan creation, every new capability, function, or module must map via `locate` to an existing authority row, or include a `declare` step. Any plan overlapping an existing component must explicitly name the survivor. Plan review gates reject plans lacking this mapping.
3. **Implementation**: Implementers call `locate` before writing helper utilities, replacing ad-hoc prose searches in `domains/coding/skills/fgos-coding-implement/SKILL.md`. A new module or slice has its component row, declared through `declare`, before its code lands: a file under `coverage.roots` with no owning component is a coverage problem of `fgos coding authority check` (item 4), so the land gate refuses code that came first.
4. **Land gate and `npm test`**: Deterministic checks validate the structural model:
   - Each layering's rules hold, per rule kind, on the values the model declares, judged by one command, `fgos coding authority check`, with the same code at three points. Before land, `--diff <base>` refuses an import edge the diff adds (present at head, absent at base) that breaks any rule of any layering, including a rule that still has old violations; an old violating edge on a touched file is only reported, and no baseline file or list of known violations exists. A new `exceptions` line needs a `reason` and the backlog row that will remove it, or it is refused; a valid one is listed in the land outcome. At plan review, `--plan` returns a layering value that is invalid or contradicts ring and stack, and an expected edge that breaks a rule. At release, `--all --record` scans the whole repository, records one measure event, says which count rose since the previous one and lists the worst components with the backlog row that fixes each. A file whose language has no reader is reported `unchecked`, never green. A violation that is old stays a named `exceptions` line or a backlog row; only a wrong model value is fixed in the model.
   - Guarded doors are respected (matching primitive invocations and aliases, never plain keyword blacklists).
   - Every file under `coverage.roots` maps to exactly one component.
   - The model's claims match the code, by `check --all` and, for what the change makes newly false, `check --diff`: a component's `status` (`status-without-code`, `code-without-live-status`) and a `live` contract's consumers (`consumer-without-edge`), section 2.2 and section 2.5.
   - Every contract has exactly one provider component and an existing file.
5. **Periodic review**: Automated reviews reconcile the model with codebase evolution.

**Step B (built).** The dependency-edge rules are one Rust command, `fgos coding authority check`: the edge readers are written in Rust behind the port of section 2.3; the pre-land verification of the coding doctrine runs it on the diff (`--diff <target>`; the land door ran it as a `land.gates` entry until plan `261215-1220-land-trunk-transaction-only`) and the release check runs the full scan; the architecture tests that duplicated it are deleted; a file whose language has no reader is reported `unchecked` with its count, never green; content guards (doors, config one-door guards, Work-shaped input, Workflow step literals) stay in `test/architecture.test.mjs`. The model directory is the project's configured `authority.modelDir`, so the gate runs in a project other than fgOS.

## 5. Generated views and retired ledgers

The model at `packages/component-authority/model/` is the single source of truth for repository structure and authority. All human-readable ownership views are generated deterministically from this model:

- `docs/platform/component-boundary.md`
- Section 6 and Section 7 of `docs/platform/architecture-map.md`
- Area Map and Shared Entities in `docs/platform/system-overview/spec.md`
- Shared Entities tables in area specifications
- The component owner table in `docs/platform/README.md`
- The decision scope to holder table in `docs/platform/governance.md`

`architecture-map.md` and `component-boundary.md` are renders with a short hand-written head (neither page has this head or the markers today; both land with plan `261201-1206-component-authority-decision-kinds-and-rendered-prose`) (what question the page answers, how to read it, and the rule for changing it: edit the model, then run `fgos coding authority render`); the rest sits between markers and `render --check` catches drift. Render writes no prose and calls no model; the sentences come from the model, written once by the agent that runs `declare` (the `summary` field and the `meaning`, `owns` and `mustNotOwn` sentences) and reviewed with the code. The reading path is `reading-map.md`, then `architecture-map.md`, then `component-boundary.md`, then the component spec; `fgos coding authority locate` answers a question about one file.

**Layout of the rendered pages (decided; the render code lands with the later plan `261201-1206-component-authority-decision-kinds-and-rendered-prose`, so today's renders do not have it yet).** `architecture-map.md` puts the layerings side by side from `layers.yaml`, one section per layering: the heading is the question it answers, then a paragraph of meaning, a Mermaid diagram generated from the order of the values, each value with its meaning and two or three representative components (the first live rows carrying it, in model order), a "differs from" line, and the rules written as sentences. `component-boundary.md` is the component and contract ledger: components grouped by `stack`, one brief card per component (`summary`, what it does from `owns`, what it does not do from `mustNotOwn`, its layering values, the contracts it provides, a link to its spec), and the contract ledger moves there from `architecture-map.md`. Both pages are briefs; the detail lives in the specs. What plan `261127-1247-component-authority-layerings` changes in the model is the `summary` field and its value on every row.

### Retired ledgers

With the establishment of Component Authority, previous disparate ownership ledgers are consolidated and retired:
- `docs/platform/proposals/component-authority-boundary-map.md` (retired; last commit e0d208e38): Retired; useful boundary definitions are incorporated into the model.
- `docs/architecture-manifest.json` (retired; last commit 00dddf7ae): Fully migrated into `packages/component-authority/model/` and retired in phase 7.

## 6. Settled facts

1. Component authority is design ownership, not runtime permission. It does not replace or duplicate Agent Confinement Authority (`docs/platform/agent-confinement/spec.md`).
2. Every contract in the system has exactly one provider component.
3. When porting from Node to Rust, twin implementations are forbidden (decision 2 in section 7). The legacy implementation is removed in the same change, and the commit message and specification record the final commit SHA of the removed implementation.
4. Subcomponents are modeled as component rows with a `parent` field rather than maintained in a separate ledger.
5. Business rules (RULs), platform foundation laws (L1–L10), and decision records remain outside the structural model; the model points to their locations.
6. The proposal map `docs/platform/proposals/component-authority-boundary-map.md` was retired; its rows and contract matrix were carried into `packages/component-authority/model/` (evidence `plans/261121-2109-component-authority/reports/proposal-map-coverage.md`), last commit `e0d208e38`.

7. A layering is one cut of the whole system with ordered values and its own rules; the word "layer" never stands alone. The model declares four: `hexagon`, `stack`, `orchestration-ring`, `domain-scope`.
8. Layering values sit on the component row under the layering id; path departures sit in `exceptions`. The model has no separate exception store and no per-layering fields other than the layering id.
9. The rule kinds `order-downward`, `isolation` and `port-wiring` are fixed in code; the model chooses one per layering by its `rules` and nothing interprets a free-form rule.
10. A component is the unit of ownership and a module the unit of packaging; every module belongs to exactly one component.
11. A port is declared on the contract index, never guessed from a file name; the declaring side is the provider. A component not yet split declares its departures as `exceptions` lines with a reason; there is no list of known violations and no baseline.
12. A layering is one view on the same system and ranks every `live` or `designed` component; a word shared by two layerings means exactly the same, declared with `sameAs`, except `hexagon.domain` (`distinctFrom`).
13. A component owns code under `coverage.roots`, a contract it provides, a door, or points to the plan or backlog row that will make it; a `retired` row is deleted and its id becomes an alias of the successor.
14. Four owners, one job each: structure here, rules in ACE (pointing here, never the reverse), decision history in D-ADR records, documentation as renders only.
15. The model is checked against the code, not trusted: status and contract consumers are problems of `fgos coding authority check` like a coverage gap. They were measured over the tree in report mode first and the wrong rows fixed (two `designed` crates that run were made `live`, 26 consumers with no edge were removed), then the problems were turned on. There is no exception field for a consumer reached another way.
16. `locate` ranks contract and door rows by text only. Component rows are ranked by text and by meaning: the host asks search space `authority` of semantic-search and hands the ids it found to the merge of section 3.1. The component-authority code links neither the search engine nor semantic-search, and a search that cannot answer leaves the text rank, with the reason in the answer.
17. The coding pack also owns test selection and verification. `fgos coding test plan|run|report` asks one adapter contract (`domains/coding/rust/src/test/adapter.rs`) for its tests, their run as JUnit and, where it can, their inputs and what a change reaches: built in for Rust and Node, and declared by a project under `verify.tests.adapters` (its `list` and `run` commands), so a project with neither language has a result per test. What an adapter leaves out makes the pack run more. A change selects the union of the adapter's own rule (the crate graph and what each crate was built from, the Node import graph) and the input lists kept of each test; only a run with `--record` (the nightly full run) records a list, which also writes the dependency map (`.fgos/runtime/test-deps.json`) that chooses a Node test with no usable list (none, not complete, or naming every file), a list is complete only when it comes from a green unfiltered run over inputs that did not change under it, and only a complete list that still holds leaves out what the adapter would reach. A base that does not resolve, or no change against it, runs everything, and nothing green is skipped. Every test gets an answer (passed, failed, flaky, deferred or skipped, and missing); a cut or absent report, a duplicate identity or an exit the report contradicts is never green. Results and lists are a cache in `.fgos/runtime/coding/test-results.db` of the main checkout: rows are only added, so no list recorded by one branch replaces another's, and without it more tests run and no answer changes. Tests running at once are capped for the whole machine by test seats (`verify.machine.testsAtOnce`), each adapter asking for its `parallel`; a suite-sized job that certifies a release or the trunk takes the machine-wide `full-suite` lock, any other takes a build seat, and a run that has to wait names what it waits for in the ticket's progress (`waitingOn`); the cargo child of a smaller run takes one of the queue's build seats, each with a bounded `CARGO_BUILD_JOBS`; a run builds through a per-user local sccache only when it asks with `--compile-cache`, the global-only `verify.compileCache` allows it and sccache 0.21.0 or later answers. The Node runner contract is the environment protocol `FGOS_TEST_FAILED_FILES_TO`, `FGOS_TEST_JUNIT_TO`, `FGOS_TEST_DEP_RECORD_TO` and `FGOS_FULL_SUITE_QUEUE_HELD`; the recorder and the runner of this repository stay Node (`scripts/lib/test-dep-recorder.mjs`, `scripts/run-tests.mjs`). `fgos coding verify` runs the checks of the moment the caller names (`--moment`, default `before-land`; rule 18) with no shell, compares each red check with the merge base by the full identity of its failing tests, read from the report each check writes (only red checks run again, in a clean checkout, and a result kept from a clean tree at that commit answers without a run; the comparison is `release check`'s, D-ADR0104 (one command before a land)), and writes evidence for the tree at `.fgos/runtime/coding/verify/<tree>/<mergeBase>-<checksDigest[..12]>.json` of the main checkout; after a unit or a phase `--dirty` verifies the uncommitted tree under a name of its content, and evidence that cannot be written is then a note. `verify.checks`, `verify.moments` and `verify.tests` are read whole from the trusted main checkout. The core of selection and verification names no language or language tool.
18. What is checked and when are two configurations of the coding pack, not code: D-ADR0103 (checks and moments are pack data and project config). The default checks and the default order per language and moment are pack data (`domains/coding/checks.yaml`); `verify.checks` overrides a default by name or adds a check; `verify.moments.<moment>` is a list of groups of check names, or `default` for the pack's order. The pack has an order for `after-unit` (the changed tests), `after-phase` (the affected tests), `before-land` and `before-release` (the whole suite); a project may write further moments. `land` is the old name of `before-land` and is still read. Every check of a group runs; the next group starts only when the group has no red that counts against the branch (a red the merge base has too, with the same failing tests, does not); the answer names what did not start. What a project does not write follows the defaults. A moment naming an unknown check is refused; a declared check no moment runs, and a default check a written `before-land` lacks, are warnings. A project with `verify.checks` and no `before-land` order runs its list alone, one after the other, as before moments. When each moment happens belongs to the process: the caller names one, a name nobody writes and the pack does not ship is refused, and neither `release.checks` nor CI reads moments by itself.
19. A verify never takes a shortcut it cannot justify. (a) A red check is run again at the merge base only when its failing names are the whole of its failure; otherwise it is `incomplete` and counts against the branch. (b) That run never takes the branch's build directories: the toolchains' variables, those of `release.buildDirEnv` and those of `verify.branchPoint.cacheEnv` are all pointed elsewhere. One verify at a time holds the project's branch-point lock: its checkout is at a fixed path and the variables of `cacheEnv` (unset: what the toolchains build into) name persistent directories, so dependencies are kept and the project's own sources, newer than every artifact, are built again. A checkout found at the fixed path is removed only when it is detached at a commit of the trunk; anything else stays and the run is cold, naming the path. Busy, unusable or an empty list: the run is cold, in directories inside its own checkout. A check that runs a cached binary without building it first is not protected. The evidence records the time spent there, the checks not run again and whether the run was warm.

## 7. Lịch sử quyết định

### Verify chỉ chạy lại cái phải chạy

- **Ngày**: 2026-12-29
- **Nguồn**: [plan 261229-1515-verify-in-minutes-and-two-verify-seats](../../../plans/261229-1515-verify-in-minutes-and-two-verify-seats/plan.md); hàng backlog p-ly3lpnt4xk, p-bipmnlr7uh
- **Nội dung**: một lần verify đỏ tốn thêm 21 đến 57 phút ở điểm rẽ nhánh (chạy cả workspace, biên dịch lại mọi phụ thuộc). Luật 19 ghi cách làm. Không chọn: cache kết quả điểm rẽ theo merge base (main đổi mỗi lần land nên hiếm khi trúng), một thư mục gate cho mỗi checkout tạm (luôn lạnh). Chưa làm: bỏ qua check đã xanh khi cây đã đổi; theo quyết định của owner trong thảo luận ds-manamp7ukt, đó là phần nâng cấp của bộ chọn test sẵn có, không phải kho nhớ riêng, và phải đo trước khi bỏ qua.

### Check và moment là hai cấu hình của coding pack

- **Ngày**: 2026-12-26 (chủ dự án thống nhất trong chat); D-ADR0103 (checks and moments are pack data and project config), sửa D-ADR0099 (the Rust adapter supplies a default verify ladder and a lint baseline proposal) ở chỗ đặt default ladder
- **Nguồn**: báo cáo checks and moments direction của planner (`planner-261226-1035-checks-and-moments-direction.md`, ghi trên main sau điểm rẽ của nhánh này); hàng backlog p-6ql7xbzfcl
- **Nội dung**: lệnh kiểm tra trung tâm vẫn là một (`fgos coding verify`); kiểm cái gì (`verify.checks`) và khi nào, theo thứ tự nào (`verify.moments`) là hai cấu hình riêng. Default ladder không còn nằm trong adapter Rust: nó là dữ liệu pack (`domains/coding/checks.yaml`), dự án ghi đè từng check theo tên hoặc viết cả danh sách của một moment (luật 18). Phần còn lại của D-ADR0099 (the Rust adapter supplies a default verify ladder and a lint baseline proposal) giữ nguyên: đề xuất lint baseline vẫn do adapter Rust, không ngôn ngữ và không checks vẫn bị từ chối. Không chọn: đánh dấu `cheap` trên từng check (release cũ từ chối cả file config) và khoá riêng `verify.cheapChecks` (nhóm theo moment cho cùng kết quả). Chưa làm: `release.checks` và CI lấy bước từ danh mục này; moment `release`.

### Toolchain port và default ladder trong coding pack

- **Ngày**: 2026-12-20 (D-ADR0098 (one Toolchain port per language for test selection and run), D-ADR0099 (the Rust adapter supplies a default verify ladder and a lint baseline proposal))
- **Nguồn**: [plan 261219-2224-coding-toolchain-port-rust-first](../../../plans/261219-2224-coding-toolchain-port-rust-first/plan.md); thảo luận ds-qwiw5qjsjf
- **Nội dung**: chọn test, dependency map và chạy test đi qua một trait `Toolchain` (`domains/coding/rust/src/test/toolchain.rs`, cùng dạng với `EdgeReader`; adapter Rust ở `domains/coding/rust/src/test/cargo.rs`, Node ở `domains/coding/rust/src/test/node.rs`), chọn adapter theo `startContext.languages`; vẫn thuộc hàng `coding-pack`, không có hàng riêng. Adapter Rust cũng trả default ladder (`cargo check`, `cargo clippy ... -D warnings` đúng như CI, `cargo build`, `fgos coding test run --base {base}`) và một đề xuất lint baseline; `fgos coding verify` dùng ladder khi `verify.checks` rỗng, config luôn thắng, không ngôn ngữ và không checks vẫn bị từ chối `verify-checks-undeclared`. Đề xuất lint chỉ là lời khuyên in ra (dòng `lint baseline:` và `proposals` trong JSON), không bao giờ ghi file vào project. Hàng `coding-pack` giữ nguyên owner; `test::cargo`/`test::node` không còn bị gọi trực tiếp ngoài adapter.
- **Thay thế 2027-01-01** (plan `261229-2303-faster-verify-by-better-test-selection`, quyết định của owner cùng ngày): trait `Toolchain` thành một adapter contract (`domains/coding/rust/src/test/adapter.rs`, adapter Rust và Node ở `domains/coding/rust/src/test/adapters/`, thêm adapter khai trong config); verb `refresh` và việc đọc tên test đỏ từ log bị xoá (map `test-deps.json` vẫn là luật chọn của test Node không có danh sách dùng được, lượt ghi hằng đêm cập nhật nó); mốc verify đổi thành bốn moment do thảo luận ds-manamp7ukt chốt, `land` là tên cũ của `before-land`. Danh sách file mỗi test đọc chỉ được ghi ở lượt đầy đủ hằng đêm: ghi bằng strace làm verify chậm hơn (đầy đủ 1.919 → 3.208 giây, chỉ sửa tài liệu 210 → 3.174 giây). Luật 17 đến 18 ghi hành vi hiện tại; các mục lịch sử phía trên giữ tên file của thời điểm đó.

### Crate root chỉ khai module lấy giá trị chung của các module, hoặc `entry`

- **Ngày**: 2026-12-18 (chủ dự án trả lời q-s74xar5r3e (A))
- **Nguồn**: [plan 261218-0042-authority-violations-to-zero](../../../plans/261218-0042-authority-violations-to-zero/plan.md); hàng backlog p-qshb4uhujq
- **Nội dung**: Một crate root (`lib.rs`) chỉ chứa dòng `mod`, re-export và hằng số thì không có logic, nhưng bộ đọc vẫn tính mỗi dòng `mod` là một cạnh import, và bộ đọc Cargo (`check/cargo.rs`) ghim mọi phụ thuộc Cargo của crate lên file root. Root như vậy lấy giá trị `hexagon` mà các module của nó cùng có, và `entry` khi chúng không cùng một giá trị; giá trị ghi bằng một dòng `exceptions` có lý do. Theo luật đó `packages/land/rust/src/lib.rs` là `infra` (module duy nhất là infra) và `packages/supervision/rust/src/lib.rs` là `entry` (module trộn nhiều giá trị, và chỉ composition root `apps/fgos` phụ thuộc crate). Đây không phải đổi nhãn chỉ để qua luật mà q-rvwbfgqkyh (A) cấm: nhãn không che logic nào vì file không có logic. Không đổi checker: bỏ qua dòng `mod` phải đổi luật cho mọi project dùng fgOS và phải tìm chỗ mới cho việc ghim phụ thuộc Cargo (phương án B, bị từ chối). Cái mất đi được gọi tên: với nhãn `entry`, phụ thuộc Cargo của `supervision` không còn bị xét trên root; xét chúng trên chính file dùng chúng là hàng p-y6kt3hpykj.

### Chọn test và verify thành verb của coding pack

- **Ngày**: 2026-12-15 (owner quyết, phương án (a)), làm xong 2026-12-17
- **Nguồn**: [plan 261215-1327-coding-pack-test-and-verify](../../../plans/261215-1327-coding-pack-test-and-verify/plan.md)
- **Nội dung**: bộ chọn test Node (`scripts/test-affected.mjs`, `scripts/lib/test-deps.mjs`, bản cuối ở b280e374e1) chuyển sang Rust trong pack: `fgos coding test plan|run|refresh|report`, cùng `fgos coding verify`. Bảng artifact và runner thành config (`verify.tests`, `verify.checks`) đọc từ main checkout, nên mọi project dùng được, không chỉ repo này. `release.checks` gọi `fgos coding test run --only node|rust`; DoD và doctrine miền coding gọi `fgos coding test run` và `fgos coding verify`. Parity trên 48 case: 46 bằng nhau, 2 rộng hơn có chủ đích (`components/` không còn kéo cả workspace Rust; file không phải Rust dưới `domains/coding/` chạm crate `fgos-coding`). Ở lại Node: runner `scripts/run-tests.mjs` và recorder (chúng là cách chạy test của riêng repo này, nối với pack qua giao thức env); việc đặt chúng vào một component là nợ có tên (p-cgsag7jzju). Evidence của verify nằm dưới `.fgos/runtime/coding/verify/` của main checkout (mặc định Q1).

### Component authority thành công cụ của coding pack

- **Ngày**: 2026-12-15 (owner quyết), làm xong 2026-12-17
- **Nguồn**: [plan 261215-1236-coding-pack-and-authority](../../../plans/261215-1236-coding-pack-and-authority/plan.md)
- **Nội dung**: crate `packages/component-authority/rust` (bản cuối ở e0263f1aaf) chuyển sang `domains/coding/rust` thành crate `fgos-coding` (binary `fgos-coding`), cùng phần nối của host (verb, git, thư mục model, điểm số). Verb đổi từ `fgos authority` sang `fgos coding authority`; host chuyển verb qua lane pack theo `domains/coding/pack.yaml`, không chạy code của pack trong tiến trình mình. Ba chỗ core từng đọc model bỏ việc đó: owner của rule unit là thư mục `components/` hoặc `domains/`, `area` của hàng backlog là nhãn tự do (cửa backlog và portfolio check không từ chối nữa), fast lane chỉ đòi hàng có `area`. Điểm số bỏ `openRows` vì pack không đọc được area của hàng mở qua verb nào của host (Q3). Model và hai file contract ở lại `packages/component-authority/` (event-store nhúng file event-streams lúc build, dời đi sẽ tạo cạnh build từ core vào `domains/`). Lý do: model là cách làm của miền coding, không phải luật nền; core giữ cửa, pack giữ công cụ.

### `locate` tìm component theo nghĩa; contract và door giữ nguyên chỗ

- **Ngày**: 2026-12-15
- **Nguồn**: [plan 261210-1810-semantic-search-space](../../../plans/261210-1810-semantic-search-space/plan.md) (phase 7, hàng backlog `p-peokivdmox`); số đo ở [measure-authority-recall](../../../plans/261210-1810-semantic-search-space/reports/measure-authority-recall.md) và [authority-space](../../../plans/261210-1810-semantic-search-space/reports/authority-space.md)
- **Nội dung**: `locate` hỏi thêm search space `authority` của semantic-search để tìm component theo nghĩa; contract và door vẫn xếp theo text. Luật ghép ở mục 3.1: hàng contract và door giữ đúng vị trí text đã cho; chỉ các vị trí của component được xếp lại, theo thứ tự component được gọi đúng tên, rồi component tìm theo nghĩa, rồi phần còn lại. Lý do giữ chỗ contract và door: đo trên 94 câu, đưa ba component theo nghĩa lên đầu thì component đạt 62,9% top-3 nhưng contract và door rơi từ 37,5% xuống 0%. Với luật đã chọn, component đi từ 37,1% lên 50,0% top-3 (50,0% lên 61,4% top-10), contract và door không đổi. Code của component-authority không link pkm lẫn semantic-search: host hỏi space rồi đưa danh sách id vào hàm ghép thuần. Corpus của space là bản mirror của riêng file `components.yaml`, vì thư mục model có thể nằm trong đường dẫn bị git bỏ qua. Khi search không trả lời được (thiếu model nhúng, index chưa xong trong 20 giây) `locate` trả thứ hạng text và ghi lý do, không bao giờ lỗi. Ngưỡng 0,93 của space là `provisional`: nó chỉ cắt độ dài danh sách, không phân biệt đúng sai.

### `hexagon` theo ports and adapters chuẩn: infra ở vòng ngoài

- **Ngày**: 2026-12-14
- **Nguồn**: chủ dự án trả lời (A) ngày 2026-12-14 trên backlog p-rdl2guk75f và p-xpd3c42wr7; nguồn tham chiếu: Cockburn (hexagonal architecture), Garrido de Paz (hexagonal architecture explained), Martin (the clean architecture), Palermo (the onion architecture)
- **Nội dung**: Thứ tự `hexagon` đổi từ `entry, use-case, domain, kernel, infra` thành `entry, infra, use-case, domain, kernel`: phụ thuộc chỉ trỏ vào trong. Entry import được mọi thứ và là nơi duy nhất nối adapter vào port; infra import được domain, kernel, và từ use-case chỉ port nó implement cùng kiểu tham số và kiểu trả về của port đó (không phải mọi thứ trong use-case); use-case không bao giờ import infra mà đi qua port nó khai; domain chỉ import kernel; kernel chỉ import kernel. `port-wiring` không còn coi giá trị cuối là infra: giá trị thứ hai là vòng adapter, nó chỉ chạm giá trị ngay sau nó qua port nó implement; kiểm tra trùng "không phải infra thì không import infra" bị bỏ vì `order-downward` đã phủ, nên không cạnh nào bị đếm hai lần. Trước đó 126 cạnh infra->kernel (adapter dùng primitive thuần dùng chung, như `fgos_write_scope::canonicalize`) bị đếm thành 252 vi phạm dù đúng theo hexagonal chuẩn; prose mục 2.1 đã đúng hướng, thứ tự và code thì ngược. Crate Rust trộn I/O và phần thuần trong một crate (bộ đọc Cargo ghim mọi cạnh crate lên `lib.rs`) được gán nhãn theo vai chính của crate, không tách crate trong đợt này; crate nào nhãn còn gây hiểu lầm được ghi thành việc tiếp theo. Gán lại nhãn dùng `exceptions` hiện có, không thêm field hay cơ chế (RUL104 (tốt hơn, không to hơn)). Hai dòng exception không đổi gì (`src/state/decision-question.mjs`, `src/runner/work-dispatch.mjs`) bị xoá. Gán lại nhãn theo vai thật: `config`, `event-store`, `identity`, `domain-registry-loader` thành `infra` (vai chính là đọc ghi file, git, tiến trình); `src/convention/domain-dirs.mjs` thành `infra`; `src/event-store/seal-coalescing.mjs` thành `kernel`; `src/workflow/case-admission.mjs` và `src/workflow/seats.mjs` (retired; last at `3fda0e6433`) thành `domain`; `src/intake/plan.mjs` (retired; last at `62d55f7397`) thành `use-case`. Câu luật `port-wiring` trong `architecture-map.md` do code render của host đã activate sinh ra, mà bước regenerate của land chạy host đã activate còn `cargo test -p fgos` so bản render với host build từ source, nên đổi câu đó trong cùng đợt sẽ làm land đỏ; câu cũ được giữ tới khi có cách land một thay đổi chữ của render, và bảng luật ở mục 2.1 là bản đúng.

### Agent harness không có tier riêng; từ vựng harness sống trong alias và meaning

- **Ngày**: 2026-12-09 (thực hiện 2026-12-14)
- **Nguồn**: [discussion ds-wupmnvyeko](../../../plans/discussions/ds-wupmnvyeko-harness-tier-component-authority/DISCUSSION.md) §4, §6; backlog p-54zqhvv3rd; chủ dự án trả lời q-ooquuufdzj (A)
- **Nội dung**: Không thêm tier, layering hay field "harness". Chín thành phần harness trải từ T0 tới T9 nên không là một bậc của `stack`; một layering "vai harness" không có luật nào (order-downward, isolation, port-wiring) dùng được, và vai orchestration đã có `orchestration-ring`. Vai harness là từ vựng để tìm chủ: mỗi thành phần có một alias là cụm có nghĩa trên đúng một row chủ (không dùng từ trơn như "memory" hay "planning", vì alias còn là tên decision scope), cùng một câu harness trong `meaning` của row đó; bảng ánh xạ nằm một chỗ ở mục 2.2. Không đổi tier của `session-rotation` dù nghĩa của nó gần T3/T4 hơn (chỉ ghi nhận).

### Cổng kiến trúc chủ động: `authority check` chặn cạnh mới ở land, bỏ baseline

- **Ngày**: 2026-12-07
- **Nguồn**: [discussion ds-qboehybkhj](../../../plans/discussions/ds-qboehybkhj-component-authority-active-gate/DISCUSSION.md); plan [261205-2102-component-authority-active-gate](../../../plans/261205-2102-component-authority-active-gate/plan.md); chủ dự án trả lời q-ibpo55wijp (A)
- **Nội dung**: Quyết định chặn cạnh mới từ diff thay câu trả lời q-rvwbfgqkyh (A) ("một luật còn vi phạm chỉ báo cáo, guard tay cũ vẫn chặn"). Mọi luật của mọi layering chặn cạnh import mà diff thêm vào; cạnh cũ chỉ được báo cáo; không có baseline; một dòng `exceptions` mới phải có `reason` và backlog row sẽ gỡ nó. Guard tay trùng lặp trong `test/architecture.test.mjs` bị xoá cùng đợt bật cổng; 26 file từng bị giữ giá trị để guard tay không đỏ nay mang giá trị thật (adapter ở `infra`, verb và việc nối tiếp ở `use-case`), không còn lý do nào nhắc q-rvwbfgqkyh.

### Subcomponent hay path exception, và thêm field model theo hai bước

- **Ngày**: 2026-12-09
- **Nguồn**: plan [261209-1119-component-authority-every-stage](../../../plans/261209-1119-component-authority-every-stage/plan.md) (quyết định P2, P3); backlog p-gyn72duyeg, p-5t2dc4k7va
- **Nội dung**: Một phần trở thành subcomponent khi sở hữu thứ có tên riêng (contract nó cung cấp, một door, hoặc spec riêng); khác component chỉ ở một giá trị layering thì là path exception có lý do; component có exception trải nhiều vai là ứng viên tách, ghi thành backlog row, không ép tách lúc declare. Cửa `declare` từ chối `exception-on-subcomponent-path` và cảnh báo `split-candidate`. Thêm field vào model theo hai bước (parser trước, release và activate, rồi mới đến hàng và rule unit dùng field) thay vì parser dung thứ field lạ, vì parser dung thứ sẽ để host cũ đọc lỗi gõ thành hợp lệ và field được thêm hiếm; thông báo từ chối field lạ trỏ tới mục 3.3. Tái hiện trước khi viết: host đã activate từ chối model có field lạ ở bước `context-engine check`.

### Decision kind được gộp vào hàng component

- **Ngày**: 2026-12-02
- **Nội dung**: decision kind bị retire: `decision-kinds.yaml`, `declare --kind decision-kind` và cờ `--plan`/`--move` đã bị xoá; mỗi hàng component là một decision scope, narrative nằm ở trường `decisions` (mặc định là spec), id kind cũ phân giải qua `aliases` của component.

### Component authority khai bốn layering như dữ liệu, luật như code

- **Ngày**: 2026-11-27 (phần bốn chủ / bỏ decision-kinds và bản render tài liệu kiến trúc / trường summary: 2026-11-28)
- **Nguồn**: [discussion ds-zfqskcns7j](../../../plans/discussions/ds-zfqskcns7j-component-authority-scope-and-levels/DISCUSSION.md) §4, §6; plan [261127-1247-component-authority-layerings](../../../plans/261127-1247-component-authority-layerings/plan.md)
- **Nội dung**: Component là đơn vị sở hữu, module là đơn vị đóng gói, mỗi module thuộc đúng một component, kiểm qua `paths` và không thêm hàng module. Chữ "layer" không đứng một mình; bốn layering có tên `hexagon`, `stack`, `orchestration-ring`, `domain-scope`, giữ chữ `domain` cho một hạng của `hexagon`. Năm luật `hexagon` cùng hai loại port driving và driven, port do bên cần năng lực khai. Component-authority giữ layering là dữ liệu trong mô hình, luật là ba loại cố định trong code, không có bộ thông dịch luật tổng quát (theo RUL104 (tốt hơn, không to hơn)). Mỗi layering lưu định nghĩa gồm `id`, `aliases`, `questions`, `meaning`, `granularity`, `distinctFrom`, `values`, `rules`, `source`. Giá trị nằm trên hàng component theo tên layering, ngoại lệ dùng chung `exceptions`, `tierExceptions` bị xoá; `hexagon` mặc định theo component cộng ngoại lệ theo path, port khai qua chỉ mục contract, phần chưa tách là nợ có tên (ghi thành dòng exceptions có lý do). Giá trị `stack` dạng `T<N>-<name>`, `orchestration-ring` là layering riêng với `source: declared`, `source` chỉ còn `declared` và `fromPaths`, và T7/T8 đổi chỗ thành `T7-domain`, `T8-work`. Không chọn danh sách hạng viết cứng vì nghĩa đã trôi khi mô hình lớn lên; không chọn một thứ tự duy nhất vì `hexagon` và `stack` vuông góc nhau.
- **Các quyết định tiếp theo** (cùng discussion, 2026-11-27 và 2026-11-28): `declare` đòi giá trị cho mọi layering `declared`, từ chối khi `orchestration-ring` đặt A trên B mà `stack` đặt A dưới B và nêu cả hai layering cùng cặp component; `locate` trả đủ bốn layering. Layering là góc nhìn lên cùng một hệ thống và mỗi layering xếp được mọi component; `T8-work` đổi thành `T8-delivery`; cùng chữ ở hai layering phải cùng nghĩa, khai bằng `sameAs`, ngoại lệ duy nhất `hexagon.domain` mang `distinctFrom` (phần định nghĩa, `T8-delivery` và `sameAs` giữ nguyên và thay các phần trước đó về `T8-work` và ring đặt theo tên tầng sản phẩm; đề xuất suy ring từ `stack` qua `fromLayering` sau đó bị thay bởi quyết định đưa `orchestration-ring` về tên vai gốc nên `fromLayering` không quay lại và `source` vẫn chỉ còn `declared` và `fromPaths`). `orchestration-ring` dùng tên vai gốc `surface`, `orchestrator`, `launcher`, `router`, `driver`, `dispatcher`, `none`, `source: declared`, gọi tắt xuống được phép, kết quả đi ngược là giá trị trả về hoặc callback qua port (thay các phương án giá trị ring trước đó dùng tên tầng sản phẩm hoặc suy từ `stack`). Gộp `source` vào `paths`, phủ theo `coverage.roots` khai trong mô hình, bộ đọc cạnh theo ngôn ngữ sau một port. `orchestrator` chọn việc và trông việc đang chạy, `T4-supervisor` đổi thành `T4-agent-runtime`. Layering chỉ áp cho hàng `live` hoặc `designed`, trạng thái kiểm bằng code thật, tám hàng vướng được xếp. Component phải sở hữu ít nhất một thứ, hàng `retired` bị xoá và id cũ vào `aliases` của kế nhiệm, thêm component `host-runtime`. `team-cognition-engine` retire, `work-driver` gộp vào `runner` (thay phần xếp riêng `work-driver` ở `T6-workflow`/`router` với ngoại lệ path cho phần chọn việc trước đó), `MODEL_DIR` thành backlog row riêng. Bước A đo ở chế độ báo cáo trước khi chặn và không refactor code; bước B là `fgos coding authority check`, chưa xây. Bốn chủ, mỗi việc một chủ, bỏ `decision-kinds.yaml`, thêm trường `decisions`, scope ADR là id component, và bỏ điều kiện sở hữu một decision kind khỏi quy tắc "component phải sở hữu ít nhất một thứ". `architecture-map.md` và `component-boundary.md` là bản render có đầu viết tay ngắn, trường `summary` viết một lần lúc declare, render không viết văn. Phần xoá decision kind và bố cục render các trang kiến trúc (xếp các layering từ `layers.yaml` vào `architecture-map.md`, thẻ brief và sổ contract vào `component-boundary.md`) được viết ở đây như đã quyết, còn mã chạy do plan `261201-1206-component-authority-decision-kinds-and-rendered-prose`; plan [261127-1247-component-authority-layerings](../../../plans/261127-1247-component-authority-layerings/plan.md) làm phần còn lại gồm trường `summary`.

### Cập nhật component qua cửa `declare` duy nhất

- **Ngày**: 2026-11-24
- **Nguồn**: [plan 261124-1433-authority-declare-update](../../../plans/261124-1433-authority-declare-update/plan.md)
- **Nội dung**: Chọn cờ `--update` trên `declare`, không thêm verb anh em, vì `declare` là đường ghi duy nhất vào mô hình (quyết định 6). Hàng gửi vào mang `id` và các trường thay thế; kiểm tra hàng sau ghép như hàng mới, không cho đổi `id` hay `parent`, nên không cần hỏi lại chủ dự án. Không chọn bộ cờ riêng cho từng trường vì nó làm phình giao diện mà vẫn cần cùng bộ kiểm tra. Trong repo fgOS, `declare` gọi bộ render hiện có ngay sau ghi để không để mô hình và bản đọc lệch nhau. `declare` và `render` chọn checkout của người gọi; không đổi shell helper vì đổi nó sẽ đổi root của mọi verb, và không bỏ qua `--dir` vì vẫn phải phục vụ project khác. Bằng chứng thuộc `packages/component-authority/rust/src/declare.rs` và `apps/fgos/tests/authority.rs` (bản cuối ở e0263f1aaf; nay ở `domains/coding/rust/src/authority/declare.rs` và `domains/coding/rust/tests/authority_verb.rs`); phép thử release đã kích hoạt được ghi riêng trong báo cáo tích hợp của plan.

### Quyết định 1 — Authority, boundary và contract là yếu tố hạng nhất của toàn hệ thống

- **Ngày**: 2026-11-21
- **Lời chủ dự án**: "chọn A, mở discussion riêng đi em" và "authority/boundary và contract là yếu tố hạng nhất của cả system"
- **Nguồn**: `plans/discussions/ds-at6x3xj2ng-component-authority/DISCUSSION.md` §4 decision 1; rounds 12–14 của `orchestration-skeleton`
- **Nội dung**: Xác lập việc quản lý authority, boundary và contracts là yếu tố hạng nhất của hệ thống, tách riêng thành một chủ đề nghiên cứu và giải quyết độc lập thay vì xử lý tạm bợ hoặc gom chung vào các kế hoạch khác.

### Quyết định 2 — Cấm giữ twin khi port sang Rust

- **Ngày**: 2026-11-21
- **Lời chủ dự án**: "anh không muốn giữ bản node để làm chi, git có rồi thì truy lịch sử cũng được, chỉ cần ghi chuyển rust thì có note đầy đủ tham chiếu bản cũ."
- **Nguồn**: `plans/discussions/ds-at6x3xj2ng-component-authority/DISCUSSION.md` §4 decision 2, §3 row 3d
- **Nội dung**: Cấm duy trì triển khai song song (twin) giữa Node và Rust khi thực hiện chuyển đổi. Bản cũ phải được xoá trong cùng đợt cắt chuyển, toàn bộ caller phải được chuyển sang bản Rust. Lịch sử được truy xuất qua Git; commit và lịch sử quyết định ghi rõ commit SHA cuối cùng còn giữ bản cũ.

### Quyết định 3 — Thành phần mới component-authority quản lý quyền sở hữu

- **Ngày**: 2026-11-21
- **Lời chủ dự án**: "ok, chọn thành phần mới component-authority" (Q4) và "giữ component-authority" (round 12)
- **Nguồn**: `plans/discussions/ds-at6x3xj2ng-component-authority/DISCUSSION.md` §4 decision 3, §3 row 4
- **Nội dung**: Quyền sở hữu và ranh giới kiến trúc được giao cho một thành phần mới, nhỏ gọn, cô lập mang tên `component-authority`. Thành phần này chỉ thực hiện công việc quản lý mô hình cấu trúc, cung cấp hai cửa `locate` và `declare`, tái sử dụng năng lực tìm kiếm và mô hình admission của Documentation H2 (`docs/platform/documentation/subcomponents/admission/spec.md`).

### Quyết định 4 — Gộp tầng kiến trúc vào mô hình cấu trúc duy nhất

- **Ngày**: 2026-11-21
- **Lời chủ dự án**: "ok, gộp: một mô hình cấu trúc" (Q5)
- **Nguồn**: `plans/discussions/ds-at6x3xj2ng-component-authority/DISCUSSION.md` §4 decision 4, §3 row 4a(iv)
- **Nội dung**: Gộp toàn bộ dữ liệu tầng kiến trúc (layers, rules, tiers, mapping file) từ `docs/architecture-manifest.json` (retired; last commit 00dddf7ae) vào mô hình cấu trúc của `component-authority`, loại bỏ tình trạng duy trì hai tập tin bản đồ kiến trúc song song.

### Quyết định 5 — Duyệt thiết kế tổng thể của component-authority

- **Ngày**: 2026-11-21
- **Lời chủ dự án**: "ok duyệt."
- **Nguồn**: `plans/discussions/ds-at6x3xj2ng-component-authority/DISCUSSION.md` §4 decision 5, §6
- **Nội dung**: Phê duyệt toàn bộ thiết kế kiến trúc và vận hành của `component-authority`: hai cửa `locate`/`declare`, các điểm kiểm tra tại planning/land, tự động sinh các bản đọc cho người và thu hồi các sổ cũ; quản lý contract theo chỉ mục; subcomponent là hàng có `parent`; quy tắc kinh doanh và bản ghi quyết định nằm ngoài mô hình.

### Quyết định 6 — Hai cửa `locate`/`declare` và quy tắc Authority map vào vận hành

- **Ngày**: 2026-11-24
- **Lời chủ dự án**: câu trả lời phương án A cho việc plan contract bắt buộc có Authority map.
- **Nguồn**: `plans/261121-2110-component-authority-doors/plan.md`
- **Nội dung**: `declare` là đường ghi duy nhất vào mô hình của một project: kiểm tra trước, rồi ghi YAML qua các cửa YAML và durable-file. `locate` và `model` trả `authority: inactive` (exit 0) ở project chưa có mô hình. Mô hình nằm ở thư mục mà khoá cấu hình `authority.modelDir` chỉ ra (mặc định `.fgos/authority/model/`; repo fgOS đặt `packages/component-authority/model/`); một giá trị dưới `.fgos/` đi qua thư mục `.fgos` của main checkout nên worktree liên kết thấy cùng mô hình. Thành phần mới luôn cần một câu hỏi chủ dự án đã được trả lời. Plan contract thêm mục **Authority map**: mỗi quyết định, hàm hoặc module mới ánh xạ tới một hàng của mô hình hoặc tới một `declare`, và plan chồng lên thứ đã có phải nêu bên sống sót. scripts/plan-contract-check.mjs (deleted 2026-12-18) kiểm tra mục này với plan `draft`/`ready` tạo từ 2026-11-24 trở đi, nên các plan cũ vẫn land được. Các skill planning, implement, validating, shaping và tài liệu gọi `locate` trước khi viết và `declare` khi tạo.

### Quyết định 7 — Mỗi hàng cửa đóng bằng cách xoá bản cũ; nợ có tên là ngoại lệ duy nhất

- **Ngày**: 2026-11-24
- **Lời chủ dự án**: phương án B (2026-11-24): mọi nợ còn lại được gọi tên và gỡ ngay sau bản phát hành; không có công tắc chỉ-cảnh-báo cho door guard (2026-11-23).
- **Nguồn**: `plans/261121-2110-component-authority-doors/plan.md`; các báo cáo `unit-*-result.md` của plan
- **Nội dung**: Mỗi hàng cửa đóng bằng cách chuyển mọi caller sang bên sống sót và xoá bản cũ trong cùng đợt (quyết định 2); SHA cuối còn bản cũ được ghi ở đây hoặc ở spec chủ của nó. Đã đóng: năm lần ghép `.fgos` của tầng Work chuyển sang `fgosDirFromRoot` (không xoá file nào); mô tả `wire-agents` không còn nêu thiết lập mà verb không ghi (bên sống sót `packages/distribution/rust/src/agent_config.rs`); bộ dò rc của shell chỉ còn `rc_lines.rs` (`src/setup/shell-rc.mjs`, SHA cuối `12f8a187a`); bảng hook Node `src/setup/agent-hooks.mjs` (SHA cuối `871a77074`) đã xoá và `agent_hooks.rs` là bảng duy nhất; `findAgySubHomes` của `src/setup/agy-permissions.mjs` (SHA cuối `6b37add13`) đã xoá, `find_sub_homes` trong `packages/execution/rust/src/checks.rs` là bên duy nhất; nơi gọi write-scope còn sống (`src/workflow/definition.mjs`; `src/session-host/head-request.mjs` đã xoá ở phase 1g của plan 261124-1026) đọc qua gói write-scope Rust; bộ đọc argv của route run-supervisor, terminal-control, session-host và `scripts/write-test-marker.mjs` đọc qua bộ phân tích đối số của CLI, còn lister thư mục run của host hỏi bố cục assignment của `fgos-execution` (SHA cuối của mã đã sao `f10347332`). Door guard khớp theo primitive và theo tên chuẩn cùng alias, đếm số khớp trong file được phép, và chỉ cho `debt` trên danh sách nợ có tên (17 hàng, mỗi hàng có `retiredBy`); bước gỡ toàn bộ chạy ngay sau bản phát hành. `doctor-readiness-registry` và `installation-shim-location` (khi `p-rypvkc3kai` còn mở) giữ nợ cho tới khi cổng Workflow/Work hoặc mục backlog đó xoá thân hàm cuối cùng.
- **Cập nhật 12d (2026-11-24)**: 12d không tìm thấy bản sao thứ hai nào (mọi ứng viên của 10b đều là caller của bên sống sót), nên không xoá gì; các tệp được đưa vào `allowed` như caller, trừ `packages/execution/rust/src/runner_check.rs` chỉ có một tham số tên `executor_confinement` (trùng tên, không phải caller), với số khớp đo được (commit `9d43ee843`, `1baa7feae`, `d92dc675d`); số của `packaging.rs` tăng từ 10 lên 28 vì các tên mới cũng khớp cả những chỗ gọi nằm trong bên sống sót; hai hàng doctor-judgment nay đều mang tên; trường `severity` (quyết định của chủ sở hữu về việc gắn cho mỗi hàng cửa một mức một từ: high, medium hoặc low; `plans/discussions/ds-wqsrwmiier-harden-next-round/DISCUSSION.md`, hàng N18) được nhận như trường tuỳ chọn trên hàng cửa; chưa hàng nào mang nó cho tới khi một bản phát hành biết trường này được kích hoạt, rồi phase 12d2 gắn giá trị cho mọi hàng (giá trị ở `plans/261121-2110-component-authority-doors/reports/unit-261124-1109-p12d-door-severity-values.md`).
- **Cập nhật 12d2 (2026-11-24)**: cả 83 hàng cửa nay mang `severity` (6 high, 7 medium, 70 low; `skill-generated-stamp` là high vì bản sao Node `ownedSkillNames` còn sống và quyết định tên skill do fgOS sở hữu); trường trở thành bắt buộc trong `model.v1.json` và `Door`; `fgos coding authority locate` trả `severity` cho kết quả loại cửa.
