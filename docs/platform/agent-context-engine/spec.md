# Agent Context Engine Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Define the one store of every fgOS rule: its schema, checks, compiled effective set and contracts
Design status: Accepted
Implementation: Built: `packages/agent-context-engine/rust` (crate fgos-agent-context-engine), wired in `apps/fgos/src/wiring/context_engine.rs`
Canonical: Yes
Owner: Agent-context-engine component (tier 3)
Source: packages/agent-context-engine
Contracts: packages/agent-context-engine/contracts/
Provenance: First written 2026-11-25
Writer type: Human + agent coauthor
Canonical for: Rule units, owners, when: keys, write-time checks, the compiled effective rule set and its digest
Use this when: Adding or changing a rule unit, a when: key, or the effective set that ASC reads
Do not use this for: Selecting rules for a start or gathering contributor context (agent start context); writing host files (packaging-distribution)
Last reviewed: 2026-12-10
Related:
- docs/platform/packaging-distribution/contracts/instruction-composition-and-projection.md
- docs/platform/packaging-distribution/spec.md
- docs/platform/component-boundary.md
- plans/discussions/ds-e26zcar63f-agent-context-engine/DISCUSSION.md
- plans/discussions/ds-2d55ty37zz-agent-start-door-and-context-seam/DISCUSSION.md
- plans/discussions/ds-2la64d7syu-outside-tool-instructions-held-and-loaded-by-context/DISCUSSION.md
```

## 1. Purpose and scope

ACE (Agent Context Engine) is the one place that organizes, stores and manages every fgOS-owned rule, and keeps them
free of duplicates and conflicts. Scope is fgOS rule units plus the outside units it holds (section 9): text another
tool (AgentKit, GitNexus, MDView or any other) wrote into a file an agent CLI reads whole, held unchanged beside the
rules and labelled so the composer can select it. ACE never edits outside text, knows no agent, writes no host file
and selects nothing for a start.

Three roles, dependency order ACE ← ASC ← packaging-distribution:

| Role | Owns | Does not |
|---|---|---|
| ACE | rule units, owners, `when:` metadata and key registry, duplicate and conflict checks, the compiled set | write a file for a host, know which agent starts |
| ASC (agent start context) | taking start facts, selecting rules from ACE, gathering contributor context, ordering blocks | write a host file, own the keys |
| packaging-distribution | which file for which CLI, block markers, the scan and cut of other tools' blocks, doctor drift rows | select a rule |

ACE never depends on ASC or on the documentation component. ACE reaches the search engine only through the
`semantic-search` component ([spec](../semantic-search/spec.md)): it owns the search spaces `rules` and `rows`, their
profile, pack and wording, and keeps its own rule schema, apart from document identity. It links no pkm crate and
holds no index path.

## 2. Owner and tier

Owner: the agent-context-engine component, tier 3. Allowed dependencies: tier 3 or below, plus
`semantic-search` (not pkm: `semantic-search` is the only crate that links it). Its
component row and the four contract rows are declared in the authority model when the crate lands; the id
`agent-context-engine` is free today. The store adapter (the only code that calls `semantic-search` with its index)
sits behind a cargo feature, so a reader links no search engine.

The two indexes are views that `semantic-search` keeps under the project's
`.fgos/runtime/search-spaces/rules/` and `.fgos/runtime/search-spaces/rows/`; the path is derived from the space id
and no ACE code or host wiring names it. The rule profile and its pack
(`packages/agent-context-engine/pkm/profile.yaml`, `ace.yaml`) are compiled into the crate, so a release and its
profile cannot disagree; the rows profile and pack are constants of the store. Neither profile carries a threshold.

## 3. Ports

| Port | Does | Adapter |
|---|---|---|
| `RuleStore` | index the three roots, list rules in force, validate the graph | search space `rules` of `semantic-search`, graph questions only (lifecycle classes, effective set, typed edges, rules R12, R14, R15, R16); no model |
| `NearestRules` | find the in-force rules nearest in meaning to a unit; write time only | search space `rules`, asked by the unit's own note (needs the embedding model) |
| `OwnerRegistry` | say whether an owner is `core` or a doctrine directory | the project's `components/` and `domains/` directory names (since plan `261215-1236-coding-pack-and-authority`; the component authority model is the coding pack's tool and the core does not read it) |
| `ValueSource` | live allowed values for a `when:` key | supplied by the caller (ASC or host); ACE declares the source, never owns the data |

## 4. Rule schema

A rule unit is a Markdown file in `core/instructions/`, `components/<c>/instructions/` or `domains/<d>/instructions/`.
Frontmatter is [rule-unit.v1.json](../../../packages/agent-context-engine/contracts/rule-unit.v1.json): pkm type `rule`,
roles `id` (`id_scope: vault`), `lifecycle`, `valid_from`, `valid_to`, `superseded_by`; edges `refines`, `depends_on`,
`conflicts_with`, `related`; fgOS fields `owner`, `kind`, `mode`, `scope`, `specificity`, `when`.

`when:` maps a key to a list of allowed values (any-of); several keys all must match; empty or absent means always.
Keys are the registry [when-keys.v2.json](../../../packages/agent-context-engine/contracts/when-keys.v2.json), in three
groups, each key with a value type and a value source (decided 2026-11-25: ACE owns the `when:` key registry). What the
work is: `domain`, `workType` (the `classification.kind` of each domain registry), `workflow`, `stage`, `project`, `language` (a language of the project, from the config marker table behind
`startContext.languages`; a project may have several and a rule applies when any is in its list). Who
the agent is: `persona` (its charter; head names are persona values), `role` (its part in one workflow step, from each
domain registry's `roleGraph`), `sessionType` (`head`, `worker`, `hand-opened`), `agentFamily` (`claude`, `openai`,
`gemini`), `agentCli` (the agent-protocol adapter ids). When in its life the rules are put together: `agentLifecycle`
(`start`, `rotate`; hook-event moments join as data when something composes rules at that moment). How the text reaches
the agent (a file written at setup, a hook's injected output, an opening message, a CLI argument) is ASC's delivery, not
a key. Which keys a start supplies is ASC's start request, not here.

Decision on the component-scoped unit (`components/packaging-distribution/instructions/verification.md`): there is no
`component` key. The unit is owned by its component through `owner`, with `scope: component` and an empty `when:`; its
`appliesTo: ["*"]` becomes that empty `when:`, so today's repo projection stays byte-identical. A later narrowing by
component adds the key to the registry first.

## 5. Mapping of today's fields

| Today | Becomes |
|---|---|
| `supersedes: X` | on rule X: `lifecycle: replaced`, `superseded_by`, `valid_to` (R12) |
| `conflictsWith`, `dependsOn`, `refines` | pack edges `conflicts_with`, `depends_on`, `refines` |
| `appliesTo`, `scope` | `when:` keys; `scope` remains for specificity and authority order |
| `kind`, `mode`, `specificity`, `owner` | unchanged |

Composition semantics (roots, force, order, override and conflict rules) carry over from the packaging-distribution
instruction-composition contract §4-9.

## 6. Write-time checks

Every refusal below is raised when a rule is written (pre-commit, `check` verb), never at agent start. The codes are in
[refusals.v1.json](../../../packages/agent-context-engine/contracts/refusals.v1.json); each has a vector under
`contracts/vectors/refusals/`.

Structural refusals are hard and always run, over the whole corpus, in the crate (`check`), so every refusal has one
owning test there:

- `rule-unit-invalid`: the unit does not read: frontmatter, schema, a `superseded_by` that is not exactly one link.
- `rule-when-key-unknown`: a `when:` key is not in the registry.
- `rule-when-value-invalid`: a value is not allowed by the key's value source.
- `rule-owner-unknown`: the owner is not `core` and names no `components/` or `domains/` directory of the project. Because a unit's owner must also be the directory it sits in, the host's own tree never raises it; the crate's vectors prove it with a fixed registry.
- `rule-id-duplicate`: two units share an id.
- `rule-replacement-incomplete`: a replaced rule lacks `superseded_by` or `valid_to`, or its replacement is missing.
- `rule-dependency-not-in-force`: a `depends_on` or `refines` target is not in force.
- `rule-conflict-in-force`: two in-force rules are joined by `conflicts_with`.
- `rule-law-overridden`: a lower authority overrides or forbids a law without sealed supersession evidence.

### 6.1 Nearest-rule check

For each unit it is asked about, the check asks the search space `rules` which in-force rules are nearest in meaning to that unit (the
unit's own note, so the score is the note-to-note cosine the threshold was measured in; a text query is rescored by the
language pack and does not keep the cosine). The unit itself and rules not in force are dropped from the answer.

- `rule-near-duplicate` refuses the unit when the nearest rule scores at or above the threshold of the search space
  `rules` (0.93, declared once in `packages/semantic-search/spaces.v1.json` with its measure source; not a config
  key and not in the rule profile: `semantic-search` writes the number into the profile it hands the index, and
  refuses a profile that declares it) and neither rule declares a relation to the other. The message names the unit, the nearest rule with its
  score, and the fix. A relation is `superseded_by` (written on the old rule), `refines`, `depends_on`,
  `conflicts_with` (which then fails structurally until one side is retired) or `related`, meaning "checked,
  distinct"; it may be written on either rule. No new edge type exists for this.
- Below the threshold the semantic part is advisory. The probe of the embedding model on the real rule corpus found one
  of seven verified paraphrase pairs at 0.93 and four of seven among the top three hits, so the search is a recall
  aid there, not a duplicate gate. The top three hits below the threshold that score at least 0.84 are printed as
  candidates in the same output (`advisories` of the door) and never refuse. A paraphrase that scores under 0.93 and
  sits outside the top three is not caught; review is the backstop.
- `rule-search-unavailable` refuses when the search cannot run (no embedding model, no index). The message names the
  doctor fix `semantic-search-model-fetch`, the row that fetches the one model every search space uses. The check never
  skips the search silently. `compile` and the structural checks need no model.

The backlog write door's near-duplicate search (`fgos backlog add`) is the same adapter over the search space `rows`:
the open rows are handed in as the space's whole corpus (a mirror the space keeps; no row file is written into the
project tree), the new row is asked by its note, and the best hit at or above the threshold of the space `rows`
refuses the row. That threshold is the `rows` declaration's own (0.956, measured in
`plans/261216-1503-rows-duplicate-threshold-measured-with-advice/reports/measure-advice-floor.md`); the row search
never reads the `rules` threshold, because a score is only comparable inside the space that measured it. Below `0.956`
down to `ROW_ADVISE_MIN` (`0.91`, measured in the same report), the search returns up to three hits best first as
non-blocking advice (`RowMatches::advice`), which the door reports in `warnings`. A search that cannot run is a
warning of the door, never a refusal.

`check` takes the units to search: `fgos internal context-engine check --paths <unit paths>` (repository paths, newline
separated in one value; an empty value names none), so a hook searches only the staged units. Without `--paths` every
unit is searched, which is what a build does. A unit that is not in force, and a lone rule with nothing to be near, are
not searched. A `--paths` entry that is not a unit of the three roots is refused as `rule-unit-invalid`.

### 6.2 Pre-commit hook

`.githooks/pre-commit` runs the door once per commit that stages a unit under `core/instructions/`,
`components/*/instructions/` or `domains/*/instructions/`: structural checks over all units, the nearest-rule search
over the staged ones (read from the working tree, not the staged blobs). A refusal refuses the commit; advisory
candidates are printed as warnings. The hook calls the activated host the way its other native calls do. A host that
does not carry the door, prints no answer, or fails refuses the commit and names the fix (activate a release that
carries the context-engine door); a rule unit is never committed unchecked.

## 7. Compile step and digest

At build or setup time ACE compiles pkm's effective set into
[effective-rules.v1.json](../../../packages/agent-context-engine/contracts/effective-rules.v1.json): schema version, the
`when-keys` version it was checked against, a digest, and the in-force rules in composition order, each with id,
owner, kind, scope, specificity, body, sources and `when:`. Digest = sha256 hex of the canonical JSON (sorted keys, no
whitespace, UTF-8) of the `rules` array. The vector `vectors/effective-set.json` carries one set and its digest.

When a branch changes a rule unit (`core/instructions/**`, `components/*/instructions/**`, `domains/*/instructions/**`)
or another compile input, the unit changes only rule-unit sources — never `.fgos/instructions/effective/rules.json`
(which units cannot write and which stays skip-worktree in worker worktrees). Before the land, the pre-land
verification runs `verify.regenerate.run` in the branch's worktree; its `npm run build:skills` step recompiles
`.fgos/instructions/effective/rules.json` from that tree, and `verify.regenerate.files` keeps
`.fgos/instructions/effective/rules.json`, so the branch commits the compiled file and the land carries it onto trunk.
The same compile re-renders the managed block of `AGENTS.md`, which `verify.regenerate.files` also keeps (config patch
`plans/261201-1240-land-judges-only-what-it-writes/reports/land-regenerate-agents.yaml`, when the key was
`land.regenerate`). The land door itself runs no regenerate step (plan `261215-1220-land-trunk-transaction-only`).

## 8. Read path

A reader (ASC) opens one JSON file. It needs no pkm and no embedding model. It recomputes the digest and refuses with
`rule-set-digest-mismatch`, or with `rule-set-version-unsupported` when `schemaVersion` or `whenKeysVersion` is not
supported. A reader never re-checks rules; checking is the writer's job.

**Shipped core rules.** `npm run build:skills` also writes
[core-rules.json](../../../packages/agent-context-engine/shipped/core-rules.json): the `owner: core`, non-outside
rules of the set just compiled, with their own digest, built into the release's host binary. A project compiles only
its own tree, so this is how fgOS's core rules reach other projects. How they merge with a project's set is ASC's
([agent-start-context spec](../agent-start-context/spec.md), section 3.2).

## 9. Outside units

An outside unit is text in a file an agent CLI reads whole that fgOS did not render: a marker block another tool
wrote, or a whole file such as AgentKit's `.claude/rules/*.md`. Which files a CLI reads is data
(`distribution/instruction-readers.v1`); the scan and the cut are packaging-distribution's (its spec, section 9.1).
ACE holds what the cut hands over. The unit is never edited: held bytes are the unit in canonical form (trailing blank
lines trimmed, one final newline) and nothing else. The project's own unmarked text is not outside text.
Contract: [outside-unit.v1.json](../../../packages/agent-context-engine/contracts/outside-unit.v1.json), vectors
`contracts/vectors/outside/`.

**Store.** `.fgos/instructions/outside/`, the third input of the compile beside the three rule roots (no new port:
`RuleStore` reads it):

| File | Holds |
|---|---|
| `<toolDir>/<unit>.md` | the unit byte-exact in canonical form; `toolDir` is the tool id, with `unknown:` written as `unknown-` |
| `<toolDir>/<unit>.label.json` | the label of the unit's current digest |
| `held.json` | one entry per unit: tool (the tool's row, else `unknown:<marker name slug>`), unit, version (null when the probe fails), digest (over the tool's comparison form, passed in by capture), textDigest (over the held text, which ACE recomputes on every read), bytes, `heldPath`, sources (project files it was read from; one digest read from two files is held once with two sources) |

Tool and unit names are slugs (`^[a-z0-9][a-z0-9._-]{0,63}$`); any other name gets a digest-derived slug and the raw
text stays data, so a name read from outside bytes never becomes a path. The digest is sha256 of the comparison form:
canonical form, the tool's volatile lines removed, its equivalent rewrites applied (`distribution/outside-tools.v1`),
so a re-index or a rewrite of `/ak:` to `/ak-` reads as unchanged and a folder copy and a block copy of one text are
one unit.

**Label.** Written by an agent beside the unit, once per digest: `job` (one line), `kind` (`always-on`, `how-to`,
`reference` or `clash`), `clashesWith` (the in-force rule id a `clash` unit states differently, found with the
nearest-rule search of section 6.1 and the `conflicts_with` edges), `requiresTool`, `when:` over the key registry,
`load` (`inline`, `skill` or `off`; unsure is `skill`, a `clash` is `off`), `forDigest` (the held digest the label was
written for) and `writer` (`agent` or `owner`). A unit with no label whose `forDigest` equals its held digest is
`pending`; it is placed as a skill line and is never standing. A label is standing when its kind is `always-on`, its
load `inline`, its `when:` empty and it names no tool; only the owner may store one, so injected text cannot make
itself standing. An owner label is kept across relabels while the digest is unchanged; a new digest makes the unit
pending.

**The label door** validates a submitted label in this order and refuses by name: `outside-label-invalid` (a body that
does not match the schema, `writer` in the body included: the door takes `writer` from the channel, `label --as owner`
from the owner's own command, stdin from an agent being `agent`, never from the JSON), `outside-label-digest-stale`,
`rule-when-key-unknown`, `rule-when-value-invalid` (the existing codes), `outside-label-clash-target-unknown` (the
named rule is not in force) and `outside-label-standing-needs-owner`. The check of a label already stored also accepts a clash target that was replaced, when following `superseded_by` (one step or a chain) ends at a rule in force; a chain that ends elsewhere or loops is refused, and the door stays strict for a new label. The four `outside-label-*` codes join
`refusals.v1.json` and `RefusalCode::ALL`.

**Where the store is read.** From the project root's own `.fgos/instructions/outside/`; a linked worktree that holds no `held.json` (the worktree door strips the tracked `.fgos/`) reads the one of its main checkout, so a compile there carries the same outside rules and `AGENTS.md` keeps its `Outside tools` section. Writing a unit still goes to the root the command runs in.

**Compile.** Each held unit becomes one rule of the effective set beside the fgOS rules: id `outside:<toolDir>/<unit>`,
owner `outside`, kind `preference`, `body` the held text, `sources` the held path, `when:` the label's (empty while
pending), and an `origin` object (`tool`, `version`, `digest`, `load`, `job`, `heldPath`, plus `kind`, `clashesWith`
and `requiresTool` from the label), which an fgOS rule never has. The set digest covers `origin` like any other field.
ASC applies the placement rules (its spec, section 3.1); ACE only compiles.

## 10. Lịch sử quyết định

| Topic | Decision | Date | Source |
|---|---|---|---|
| One place for rules and one for start context | ACE is the one place that organizes, stores and manages every rule and keeps them free of duplicates and conflicts; ASC is the one place that sets an agent's context at start. Two components joined by a contract. | 2026-11-25 | [ds-e26zcar63f](../../../plans/discussions/ds-e26zcar63f-agent-context-engine/DISCUSSION.md) |
| Three roles | Three roles: ACE owns the store, ASC owns selection, packaging-distribution owns writing files. Order ACE ← ASC ← packaging-distribution. | 2026-11-25 | same |
| Own component | ACE becomes its own component with its own spec and authority row; the registry and checks leave packaging-distribution. | 2026-11-25 | same |
| Conflicts resolved at gathering | The 14 measured conflicts are resolved when the rules are gathered, not one by one now. | 2026-11-25 | same |
| Checked effective set and key registry | ACE hands ASC one checked effective set with a digest; refuses bad rules when written; owns the `when:` key registry. | 2026-11-25 | same; the start-door decision in [ds-2d55ty37zz](../../../plans/discussions/ds-2d55ty37zz-agent-start-door-and-context-seam/DISCUSSION.md) |
| pkm as rule-store engine | pkm is the engine of the rule store (typed graph, lifecycle classes, effective set, search); ACE links it directly and keeps its own schema; readers need no pkm. | 2026-11-25 | same |
| Semantic part of the write-time check is advisory below the threshold | `rule-near-duplicate` refuses at 0.93 and above (pkm's default); between 0.84 and the threshold the top three hits are printed as candidates and never refuse; without the embedding model the check refuses with `rule-search-unavailable` and the model-fetch fix, never skipping silently. The probe found paraphrase recall weak (one of seven pairs at 0.93, four of seven in the top three), so the contract does not promise paraphrase detection. | 2026-11-26 | `plans/261125-1631-agent-context-engine/reports/pkm-fit.md` |
| Search through `semantic-search` spaces | ACE no longer links pkm. The rule check asks the search space `rules` and the backlog near-duplicate search asks the space `rows`, both through `semantic-search`, which owns the index paths, the waits and the engine. Each space has its own threshold in `packages/semantic-search/spaces.v1.json` (the rows search no longer borrows the rules profile's number, and the rule profile declares none); the rule profile and pack are compiled into the crate; the model fix is `semantic-search-model-fetch`. Succeeds "ACE links it directly" of the row above; pkm stays the engine underneath. | 2026-12-15 | [ds-gp3bqjquhs](../../../plans/discussions/ds-gp3bqjquhs-semantic-search-space/DISCUSSION.md) (decisions 4, 8 and 9 of section 13 of `docs/platform/semantic-search/spec.md`); `plans/261210-1810-semantic-search-space/phase-04-context-engine-spaces.md` |
| Hook gate for rule units | The pre-commit hook checks staged rule units through the host door and fails closed when the host lacks it. | 2026-11-26 | same |
| RUL102 (composition belongs to ACE, delivery stays in packaging-distribution) | Composition belongs to ACE, delivery stays in packaging-distribution, with a weight guard: the seed moves to its own module when the first budget or tiering slice lands. The own-component decision of 2026-11-25 is that move; a successor decision is recorded when the component is registered. | 2026-10-17 | [packaging-distribution spec](../packaging-distribution/spec.md) |
| fgOS-owned text only (2026-11-22, owner 17:15; kept in the ASC history) | Scope was fgOS-owned rule text only; AgentKit, GitNexus and MDView text was outside it. **Superseded by the next row.** | 2026-11-22 | [ds-2d55ty37zz](../../../plans/discussions/ds-2d55ty37zz-agent-start-door-and-context-seam/DISCUSSION.md) |
| Outside text held and labelled by ACE | ACE holds the text other tools write into files a CLI reads whole, unchanged and with tool, version and digest, labels it once per digest and compiles it into the effective set beside the fgOS rules; it still never edits that text. Supersedes "fgOS-owned text only" (2026-11-22). | 2026-12-01 | [ds-2la64d7syu](../../../plans/discussions/ds-2la64d7syu-outside-tool-instructions-held-and-loaded-by-context/DISCUSSION.md); owner answer `q-ih7l4xeldo` = A |
| when-key registry v2 | The registry has three groups. `workType`, `sessionType`, `agentFamily`, `agentCli` and `agentLifecycle` are added; `kind` and `cli` are removed (`setup` and `hook` are deliveries, not moments). `role` narrows to the part in a workflow step, from the domain `roleGraph`. `agentCli` values are the agent-protocol adapter ids, `agentFamily` is a static list extended by editing data. A set compiled with registry v1 is refused until recompiled. | 2026-11-26 | [ds-k435vz65l2](../../../plans/discussions/ds-k435vz65l2-when-key-rename/DISCUSSION.md) |
| `language` key added to registry v2 without a bump | The `language` key joins `when-keys.v2.json` and the version stays 2. The v1 -> v2 bump removed and renamed keys; this adds one. `EffectiveSet::read` checks only the versions, never a rule's keys, so an older release reading a set that holds a `language` rule fails safe: the fact is absent and the rule is never placed. A bump would refuse every project's compiled set until recompiled, for no safety gain. | 2026-12-19 | [plan 261219-2224-coding-toolchain-port-rust-first](../../../plans/261219-2224-coding-toolchain-port-rust-first/plan.md); D-ADR0100 (one language marker table; a language when-key added to registry v2 with no bump) |
| `seatWrites` key added to registry v2 without a bump | Values `read-only`, `runner-committed`, `open`: what a worker may write, so worker conduct can be a rule unit. Additive, as `language` was. | 2026-12-25 | owner decision 2026-12-25 |
| Core rules ship with the release | The compiled core rules are built into the host binary and merged under the set of a project at start. | 2026-12-25 | owner decision A, 2026-12-25 |
