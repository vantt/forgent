# fgOS Domainization Architecture

```txt
Document type: Architecture
Audience: Human reviewer, architect, maintainer, agent
Purpose: Define the stated scope and preserve its source provenance and limits
Design status: Accepted at atomic cutover
Implementation: Source snapshot retained; current implementation truth not certified
Provenance: docs/architect/domainization/README.md at fb046210539cbcbe8ca1dab254763f5e78c573d2; blob 10bba1a86978a08564cac0ca623bc4ed0326b987
Writer type: Agent draft writer
Canonical: Yes
Canonical for: The document scope stated above; source implementation limits remain explicit
Use this when: Reading the scope, contracts and implementation limits stated here
Do not use this for: Claims outside the stated scope or unrecorded implementation proof
Last reviewed: No current review date recorded; retained source dates are historical
Related:
- docs/platform/domainization/architecture/domainization.md#fgos-domainization-architecture
Supersedes: The mapped source location; source provenance is retained
Superseded by: None
```

Carriage note: Source carriage; Retain mapped architecture; preserve advisory and partial status verbatim. Original source metadata and text follow. Physical relative-link destinations alone are rebased to the same repository paths. Units with inherited missing links are preserved as literal fenced source text, without substituting another design or changing any assertion. Source metadata is provenance, not implementation approval.

Source relationship: [original source](#fgos-domainization-architecture).


Document type: Architecture advisory
Design status: Discussion / Visionary advisory
Implementation: Partial
Last reviewed: 2026-09-03
Canonical for: domainization direction only; owning contracts still live in specs, domain files, and engine contracts
Related: [Component Boundary Advisory](../../component-boundary.md), [System Overview](../../system-overview/spec.md), [Work Item Lifecycle Vision](../../vision.md), [Work-State Spec](../../work-state/spec.md)

## 1. Purpose

This document records the architecture direction for turning fgOS into a
multi-domain platform without letting domain-specific behavior leak into the
foundation.

Domainization answers a narrower question than the whole-system component map:

```txt
What belongs to core foundation?
What belongs to one domain?
How does core discover and govern domain-provided material?
Which files are authoring sources, and which files are render/runtime targets?
```

It does not define every fgOS component. For the system-level component and
authority map, read [Component Boundary Advisory](../../component-boundary.md).

## 2. Boundary Rule

The core rule is:

```txt
core = closed port, shared by every domain
domains/<name>/ = open adapter, owned by one domain
```

Put a concern in core only when it has the same meaning and is read the same
way across every domain. Put domain-local behavior in `domains/<name>/`, then
let core consume it through a resolver, loader, or explicit contract.

Source placement is not authority. A domain file may be consumed by core, and a
core resolver may normalize domain data, but domain-owned vocabulary and
workflow declarations remain domain-owned.

## 3. Target Domain Shape

A domain is a self-contained authoring unit:

```txt
domains/<name>/
  manifest.yaml
  workflows/*.yaml
  skills/*.md
  task-specs/*.md
  specs/*.md
  knowledge/*.md
  agents/*.yaml
  AGENTS.md
```

The intended domain folder is YAML plus Markdown/prose. Domain authors should
not need to write JavaScript to declare a domain. Core code owns scanning,
parsing, validation, normalization, and runtime projection.

## 4. Concern Placement

| Concern | Core Placement | Domain Placement | Boundary |
|---|---|---|---|
| Work store | One shared fgOS store/event log | Domain identity and domain-local fields | Domains do not get separate fgOS installs or stores. |
| Work fields | Top-level work schema and closed editable field set | `domainFields.<domain>.*` | Top-level fields are platform ports; domain fields are adapter territory. |
| Workflow engine | Domain/workflow resolver and normalized runtime shape | `manifest.yaml` and `workflows/*.yaml` | Core loads and validates; domains declare vocabulary and legal operations. |
| Task-specs | `core/task-specs/` for domain-agnostic skills | `domains/<name>/task-specs/` | Task-spec is executable contract by task kind, not work-item field schema. |
| Skills | `core/skills/` for shared skills | `domains/<name>/skills/` | Authoring source is split; generated skill trees remain render targets. |
| Knowledge | Platform-wide decisions and shared knowledge registries | `domains/<name>/knowledge/` | Knowledge is curated expertise, distinct from raw feature context. |
| Context | `docs/history/<feature>/` | Same shared context location | Context is raw, feature-scoped material; do not tag it as domain knowledge. |
| Doctrine | Root `AGENTS.md` for domain-agnostic doctrine | `domains/<name>/AGENTS.md` | Routing reads domain doctrine after domain resolution. |
| Agent types | `core/agents/` for domain-agnostic agent types | `domains/<name>/agents/` | Location records authorship/flavor, not an execution-use restriction. |
| External render targets | `.agents/skills/`, `.claude/skills/`, `.claude/agents/`, plugin skill trees | None | Render targets keep host-facing shape stable while authoring sources move. |

## 5. Manifest And Workflow Boundary

`manifest.yaml` owns domain-level identity, selector, and policy data:

```txt
roleGraph
worktreeBacked
statusLabels
parkReason
classification
defaultWorkflow
workflowFor
```

`workflows/*.yaml` owns workflow-specific data:

```txt
stages
stepMap
transitions
skillMap
taskSpecMap
legal operations
```

The `workflows` map is not authored. Core derives it by scanning
`domains/<name>/workflows/*.yaml`; the filename is the workflow name.

Core then normalizes author-friendly YAML into the runtime shape consumed by
existing resolver functions such as `getDomain`, `resolveWorkflow`,
`skillForStage`, and future path/bundle resolvers.

The filename is uniform across authored extension kinds. `kind` (for example
`fgos.domain`) selects the schema; it is not encoded in a second filename.
The runtime registry is a derived index built after manifests and workflows
are validated, so authors do not maintain both a manifest and a registry.

## 6. Resolver Boundary

Cross-boundary access should go through resolver functions, not raw path joins
or direct imports of a specific domain file.

Important resolver responsibilities:

- resolve a domain and workflow for a work item;
- resolve a task-spec path from `(domain, specId)`;
- resolve a stage bundle from `(domain, stage, item kind)` into `{skill, taskSpec}`;
- expose role graph and workflow legality without letting callers inspect raw
  YAML layout;
- preserve current runtime signatures where possible while changing the data
  source behind them.

This keeps domain files replaceable and keeps core code from depending on a
particular domain's source layout.

## 7. Doctrine Loading

Root doctrine stays domain-agnostic. Domain doctrine lives at:

```txt
domains/<domain>/AGENTS.md
```

Do not rely on tool-specific automatic discovery of nested `AGENTS.md` files.
The reliable contract is explicit loading: once routing resolves `work.domain`,
it reads `domains/<domain>/AGENTS.md` before handing control to the domain
driver or stage skill.

This mirrors the stage-level bundle rule: routing resolves domain doctrine once
per session; driving resolves skill/task-spec material per stage.

Doctrine is read from the payload of the running fgOS, never from the project's
working directory, and a project has no extension path (owner decision 79 Q4 a;
section 14).

## 8. Skill And Agent Authoring

Skill authoring sources split by ownership:

```txt
core/skills/
domains/<domain>/skills/
```

Existing generated/render targets remain stable:

```txt
.agents/skills/
.claude/skills/
plugins/fgOS/skills/
```

Agent-type authoring follows the same ownership split:

```txt
core/agents/
domains/<domain>/agents/
```

Generated Claude-facing agents still land in one flat `.claude/agents/` target.
Because that render target is flat, agent-type names must be globally unique
across core and every domain. This should be enforced by doctor/setup checks,
not left as a silent overwrite risk.

## 9. Eligibility Boundary

Eligibility should be declared in the direction that minimizes maintenance:

```txt
agent type declares what it has:
  role
  persona / decision boundary
  skills

task-spec declares what it needs:
  agent        # optional explicit pin
  requires-skill
```

Avoid the inverse shape where every agent type lists every task-spec id it can
handle. That creates an N-by-M maintenance problem: adding one task-spec forces
edits across many agent files.

Selection order:

1. `agent` pin on the task-spec wins outright.
2. Without a pin, keep the current agent type when it satisfies
   `requires-skill`.
3. Otherwise choose deterministically from matching agent types by declaration
   order.

The same eligibility mechanism applies to stage-entry work and to declared
collaboration calls. They differ only in which task-spec is being matched.

## 10. Dispatch / Routing / Driving

Domainization uses the existing execution concepts:

```txt
DISPATCH = chooses or validates the persona/executor for a work order
ROUTING = resolves the item's domain and loads domain doctrine
DRIVING = loops through the domain workflow stages
```

Driving should not stop merely because a stage would benefit from a different
persona. The default answer is a synchronous collaboration call through the
declared role graph while the same holder continues driving. Driving stops only
for an interaction that explicitly declares asynchronous handoff, such as a
review gate.

Synchronous collaboration needs a nesting-depth cap, not a lifetime call-count
cap. Sequential sync calls across stages are valid; nested sync calls can loop
and should be bounded.

## 11. Enforcement

Domain boundaries should be mechanically checked where possible:

- core must not import a specific domain directly;
- one domain must not import another domain directly;
- cross-domain/core access should go through core resolvers or data contracts;
- generated render targets should be rebuilt from canonical authoring sources;
- setup/doctor should know about generated skill/agent outputs and uniqueness
  checks;
- task-spec and agent eligibility should fail loud when no valid match exists.

This should reuse the existing `packages/component-authority/model/` and
`test/architecture.test.mjs` approach where possible instead of introducing a separate package system only for enforcement.

## 12. What Stays Out

Domainization is not a mandate to relocate all core runtime code.

`bin/`, `src/`, and `herdr-dashboard/` can remain at top level while still being
core. Moving heavily referenced runtime paths only to make the tree look
symmetrical creates churn without clarifying authority.

Domainization is also not a mandate to make every domain file private to that
domain. A domain-authored skill or agent type may be eligible elsewhere if its
declared capabilities match. File location records ownership and default
flavor; contracts decide legal use.

## 13. Implementation Slices

The domainization material decomposes into these implementation slices:

- split domain declaration into `manifest.yaml` plus `workflows/*.yaml`, with core
  aggregation and normalization;
- move coding task-specs from `docs/task-specs/coding/` (deleted in 2921bd3e0) to
  `domains/coding/task-specs/`;
- add `resolveTaskSpecPath(domain, specId)`;
- add `bundleForStage(domain, stage, item kind)` returning `{skill, taskSpec}`;
- split skill authoring into `core/skills/` and `domains/<domain>/skills/`,
  then assemble existing render targets;
- split agent authoring into `core/agents/` and `domains/<domain>/agents/`,
  then render the flat `.claude/agents/` target with uniqueness checks;
- move domain-specific doctrine into `domains/<domain>/AGENTS.md` and teach
  routing to read it after domain resolution;
- create `core/task-specs/` for domain-agnostic skills;
- invert eligibility from agent `claims` to agent `skills` plus task-spec
  `requires-skill` / `agent`;
- add a domain-siloing architecture check;
- cap nested sync collaboration depth.

Each slice should leave existing host-facing surfaces stable unless its own
contract explicitly says otherwise.

## 14. Settled Facts (HARDEN T8, 2026-11-09)

Settled by owner decision 79 (narrative in the
[packaging-distribution decision history](../../packaging-distribution/spec.md#lịch-sử-quyết-định); the
decision-scope table in `docs/platform/governance.md` routes skill and domain
distribution there). Render and distribution rules are in
`docs/platform/packaging-distribution/contracts/skill-package-distribution.md`
section 3.1; this section holds only what is about domain data and doctrine.

- **Doctrine comes from the running payload.** `domains/<domain>/AGENTS.md` is read
  from the fgOS payload (`<root>` of `<root>/bin/fgos.mjs`, printed by the
  `legacy-node-payload-present` row of `fgos doctor`), never from the project's
  working directory; a project's own `domains/` folder is not read for doctrine, and
  there is no project extension path. `fgos-routing` says so (Q4 a). No new verb was
  needed to print the root.
- **Doctrine is the domain's rules, not a tool's block.** `domains/coding/AGENTS.md`
  carries no managed block of a code-intelligence tool and no prose that
  `domains/coding/instructions/worktree-safety.md` already projects; each rule was
  diff-checked against its owner before it left.
- **One list of domains.** `listDomainDirs(domainsDir)` (`scripts/lib/domain-dirs.mjs`,
  the repo tooling's walk; the host reads compiled domains itself) returns the sorted names of the domain directories under a `domains/`
  folder; an absent folder is an empty list. Setup, runner, workflow and the build
  scripts call it. One hand-written walk remains, `loadDomainsFromDisk` in
  `src/state/domain-registry.mjs` (deleted after e7cb13c089), owned by Work and filed as backlog item
  `p-bxahsop7em`. Filters that belong to one caller (a dot name, a `skills/` subdirectory)
  stay with that caller.
- **`compiled.json` equals its compile.** `checkCompiledDomains`
  (`scripts/build-domain-registry.mjs`) is the one judge behind
  `npm run build:domains -- --check`, the `domain-registry-compiled` doctor row and
  their test: every `compiled.json` has a `registry.yaml` (no orphan), equals the
  compile of its YAML byte for byte, and no two workflow files of one domain define
  the same key (`x.yaml` and `x.yml` make the build fail naming both).
- **Skill names in task-specs resolve to owned skills.** A `requires-skill` claim
  passes `checkAgentClaimsResolve` (judged by `npm test`) only when an agent provides the skill and the name is
  an owned skill source; the retired name `fgos-coding-compounding` is gone from skill
  text, task-specs and agent definitions in favour of `fgos-coding-knowledge`.
- **Persona projection.** `scripts/project-agents.mjs` (run by hand; it has no package
  script) names its output after the source file stem, refuses a declared name that
  differs and any scalar holding a newline, and skips, naming it, an existing target
  without its generated stamp.
