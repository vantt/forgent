# Agent Start Context Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Define the one composer of the text every fgOS-started agent receives: its owner, tier, ports, contracts, refusals and per-start record
Design status: Accepted
Implementation: Built: `packages/agent-start-context/rust` (crate fgos-agent-start-context), wired in `apps/fgos/src/wiring/start_context.rs`
Canonical: Yes
Owner: Agent-start-context component (tier 3)
Source: packages/agent-start-context
Contracts: packages/agent-start-context/contracts/
Provenance: First written 2026-11-27
Writer type: Human + agent coauthor
Canonical for: compose(StartRequest) -> StartContext | Refusal, start facts filled from live data, payload placement, delivery budgets, contributors, the per-start record, the one-producer rule
Use this when: Changing what an agent receives at start, adding a start trigger, a payload kind, a delivery or a contributor
Do not use this for: Storing or checking rules and the when: key registry (agent context engine); spawning an agent or typing text into it (run supervisor, agent protocol); writing host files (packaging-distribution)
Last reviewed: 2026-12-10
Related:
- docs/platform/agent-context-engine/spec.md
- docs/platform/agent-protocol/spec.md
- docs/platform/observe/spec.md
- plans/discussions/ds-2d55ty37zz-agent-start-door-and-context-seam/DISCUSSION.md
- plans/discussions/ds-e26zcar63f-agent-context-engine/DISCUSSION.md
- plans/discussions/ds-2la64d7syu-outside-tool-instructions-held-and-loaded-by-context/DISCUSSION.md
```

## 1. Purpose and scope

About thirteen trigger flows start an agent in fgOS: four for heads (a hand `fgos session start`, a head's socket
request, a supervisor wake, a rotation), six for workers (the `fgos run` prompt, a run relayed from a head,
`fgos run --unit` and `--resume`, `fgos workflow start`, the Work loop, the fanout batch), the `.claude/agents` files,
and sessions a person opens by hand. They converge on two engine entry ops and one shared seat-and-spawn step, so
spawning already has one door. The text such an agent receives at start had no owner: persona, ritual, on-wake and
opening text were built in about twelve places, in Node and in Rust.

Agent Start Context (ASC) is that owner. Every start, whatever its trigger, calls one function:

```text
compose(StartRequest { facts, payloads, delivery }) -> StartContext | Refusal
```

It returns ordered text blocks and writes one record of what it chose and what each block cost.

Scope is fgOS rule text plus the outside units ACE holds: text other tools (AgentKit, GitNexus, MDView, any other)
wrote into files an agent CLI reads whole, which ACE holds unchanged and labels (ACE spec, section 9) and which ASC
selects like an fgOS rule (section 3.1). The one selector places them; ASC never edits their text and never reads the
project files they were cut from.

ASC and the Agent Context Engine (ACE) are two components joined by one contract. The dependency order is
ACE ← ASC ← packaging-distribution:

- ACE stores every rule unit, checks it when it is written, owns the `when:` key registry
  ([when-keys.v2.json](../../../packages/agent-context-engine/contracts/when-keys.v2.json)) and compiles one checked
  effective rule set with a digest
  ([effective-rules.v1.json](../../../packages/agent-context-engine/contracts/effective-rules.v1.json),
  file `.fgos/instructions/effective/rules.json`).
- ASC reads that one set, verifies its digest and version, fills fact values from live data, matches each rule's
  `when:` against them, adds payloads and contributor blocks, and orders the result. ASC is
  the only selector. It never reads rule files, never needs pkm or an embedding model, and never edits rule text.
- packaging-distribution writes files at setup (the AGENTS.md block, `.claude/agents`) by calling `compose` with the
  standing facts and the `agent-file` delivery, and writes only the blocks it gets back.

The `when:` keys this contract names are the keys of ACE's registry, version 2. The key list was fixed in ACE phase 1
as version 1 and moved to version 2 on 2026-11-26 (plan `261126-1851-ace-when-keys-v2`: `kind` and `cli` became
`sessionType`, `agentCli`, `agentFamily`, `workType` and `agentLifecycle`). ASC follows the registry's current version;
it never keeps a copy of the key list.

## 2. Owner and tier

The owner is the agent-start-context component, a pure Rust crate at tier 3 (package `fgos-agent-start-context`, under packages/agent-start-context/rust once
phase 3 of plan `261122-1946` builds it). It may depend on components at tier 3 or below, ACE's reader included, and on
nothing above. Its callers sit above it or beside it at tier 3.

`fgos coding authority locate "compose the start text an agent receives"` (2026-11-27, 38 rows) matched `session-host`
first (score 2), then `agent-confinement`, `agent-context-engine`, `agent-coordination`, `agent-mailbox`,
`group-thinking`, `launch-gate`, `runner`, `seat-binding` and `write-door` (score 1 each); no row owns start text.
The overlap is `session-host`, which renders a head's opening today (`apps/fgos/src/wiring/head_session/start.rs`). It keeps
starting and stopping heads; the opening text moves to ASC (phase 5 of plan `261122-1946`). The survivor for start
text is ASC.

## 3. Callers

| Caller | Facts it supplies | Delivery |
|---|---|---|
| Head launch (`launch-session`, session-host) | `sessionType: head`, `persona`, `project`, `agentCli`, `agentLifecycle`, and `domain` when the bound item carries one | `opening` |
| Engine `render_prompt` host adapter (`apps/fgos/src/wiring/start_context/worker.rs`; every seat and worker trigger, a resume included) | `sessionType: worker`, `role`, `project`, `agentCli`, `seatWrites`, and `persona`, `domain`, `workflow`, `stage`, `language` when the unit carries them | `prompt-arg`, or `opening` for a pane |
| Agent-file projection (`.claude/agents`) | `persona`, `project` | `agent-file` |
| Setup projection (the AGENTS.md block) | `project` (the standing facts only) | `agent-file` |
| SessionStart hook for hand-opened sessions | `sessionType: hand-opened`, `agentCli`, `project`, and `persona`, defaulting to the project's entry persona | `hook-context` |

`start-request.v1.json` states, per start kind, which keys a caller must supply (`requiredFacts`).

Worker facts are read from what is about to run, so no worker is refused for a value the project's own lists do not
hold: `agentCli` is the adapter id of the launched invocation (its interactive-mode kind or command name), `generic`
for a program with no adapter; a worker's own `role`, `persona`, `agentCli`, `domain`, `stage` and `workflow` count
as values of their keys for its start, and the engine's seat names are `role` values in every project. `seatWrites`
is `read-only`, `runner-committed` (a unit run's mutating seat) or `open`.

A rule with no `when:` is standing: it is in AGENTS.md, which every agent CLI loads. Only the setup projection,
which writes AGENTS.md, places it; every other start places only the rules whose `when:` its facts match, so a start
never repeats AGENTS.md (`selects` in `rust/src/compose.rs`).

### 3.1 Placing outside units

A held outside unit arrives in the effective set as a rule with an `origin` object, and `compose` places it in one of
three ways, by the one selector of `selects`; there is no second selector.

| Placement | When |
|---|---|
| Inline | the unit's `origin.load` is `inline`, its `when:` matches the start's facts, the tool it needs is present (not asked at setup), and no twin is already read (below; not asked at setup). The block's `source` is `outside:<toolDir>/<unit>`. |
| Skill line | `origin.load` is `skill` (the label is unsure, or the unit is pending), under the same four gates (the tool and twin gates do not apply at setup). The block is one line naming the job and the held path, read on demand. A skill line is placed only by a `setup` start, into `AGENTS.md`, whatever its `when:`; every other start places inline units only, so the same line is never loaded twice. A skill line is never standing text. |
| Not placed | `origin.load` is `off`; or the `when:` does not match; or `ToolPresence` says the tool is absent (a start other than `setup`: the setup projection writes a tracked `AGENTS.md` and ignores which tools this machine has, so a clean checkout reproduces it); or a twin is already read (a start other than `setup`, for the same reason); or the clash rule below. |

**Standing.** A unit placed the way a standing fgOS rule is: with no `when:` it is placed only by the setup projection
into the managed block of `AGENTS.md`, attributed to its tool, and the scan then counts it as held, not as outside
text. Only an owner label makes a unit standing inline (ACE spec, section 9); an agent label never does, and an unsure
or pending unit with no `when:` goes into `AGENTS.md` as a skill line.

**Clash.** A `clash` unit (`origin.load` `off`) is placed only for a `hand-opened` start that carries no `persona`
fact (a project without fgOS personas keeps such units selectable). The gate is the start kind, not the missing fact:
a `setup`, `worker`, `head` or `agent-file` start never places one, since `selects` accepts any rule at setup and a
worker carries no persona.

**Unselectable twin.** An outside source ASC cannot select from (a file in an ancestor or global folder a CLI also
reads, named by `instruction-readers.v1`) makes a held unit not placed for that CLI when it holds a twin of it. A twin
is the same tool and unit name for a known tool, else the same digest after the tool's equivalent rewrites
(`outside-tools.v1`). The start's `agentCli` fact picks the reader row. No CLI then loads one unit twice in one session:
what it reads whole after capture, the unselectable sources, the composed start text and the standing and skill lines
written into `AGENTS.md` are counted together. The `setup` start does not look for twins: it writes the tracked
`AGENTS.md`, which must be the same on every machine, whatever sits above the project or in the account folder.

**Setup answer.** A setup start also answers `outsideBlocks[]` (start-context contract): the units the projection
places, inline text or the one skill line, rendered by `compose` and nowhere else, so the Node projection splices what
it gets and owns no second format.

### 3.2 The shipped core rules

The release carries the core rules of fgOS itself, so a project's agents get them whether or not it compiled a set.
The set is [core-rules.json](../../../packages/agent-context-engine/shipped/core-rules.json), in the effective-rules
contract: the `owner: core`, non-outside rules of this tree's compiled set, written by `npm run build:skills` and
built into the host binary. A test holds it equal to `core/instructions`. A session start (head, worker,
hand-opened) composes over the project's set with the shipped one merged under it:

- a project with no compiled set has an empty one; a set that is there and does not verify still refuses the start;
- an id in one set only is placed by its `when:`; an identical pair is placed once;
- where the two copies differ, the project's replaces the shipped text only as the platform's own (owner `core`, not
  outside text) with the same kind and `when:`; otherwise the shipped rule stays and the project's is left out. A
  narrower owner, a weaker kind or a narrower `when:` never drops a shipped rule.

The result is in kind order. The record carries both digests and the ids replaced or left out. The `setup` and
`agent-file` projections write files from the project's own set only and merge nothing.

### 3.3 The worker brief

A worker's brief is the composer's answer: the matching rules, then its persona, then the `assignment` payload, which
Execution renders from the assignment's data alone (ids, objective, task-spec and skill paths, the write-scope list,
result paths, the claim shape, the effective execution contract). Conduct is rule units
(`core/instructions/worker-*.md`), never engine text. What stays in the engine is the machine contract: the claim
schema and the discovered-work field, "the first line of `summary` is the commit subject", the report a read-only run
needs to count as done, and the terminal file protocol.

Under the assignment block of a unit run, under "Project commands and tools", the host lists what the project declares,
as data from the config the run pinned: the unit's verify command (its own `verify`, else its capability's
`unitVerify`, else `verify`) and each `kind: tool` executor with the capabilities it serves `for`. The rule
`worker-project-tools` says how a worker uses them. A project that declares neither gets no such lines.

**A project's own worker knowledge** (test framework, fixtures, traps) is a rule unit in the project, with no copy of a
workflow:

1. Write `components/<name>/instructions/<id>.md`; `<id>` is the file stem, `<name>` any directory the project
   chooses (`domains/<domain>/instructions/` with `scope: domain` for a domain's own). Frontmatter: `id`,
   `kind: procedure`, `owner: <name>`, `scope: component`, `mode: append`, `specificity: 10`, `title`, `lifecycle: live`,
   `valid_from: <date>`, `when: { sessionType: [worker] }`, narrowed by any other key (`language`, `seatWrites`,
   `stage`). The body is the text.
2. At the project root, compile: `echo '{"root":"<root>"}' | fgos internal context-engine compile --protocol 1`, and
   commit `.fgos/instructions/effective/rules.json`. Compile again after every edit: a start reads the compiled set only.

A unit run pins the set at its first worker start, so a change reaches the next unit run.

That file protocol (`packages/execution/engine/src/assignment/brief.rs`: the acknowledge file, `.tmp` then rename,
the report before the result file, the outbox, the deadline) is transport, not part of the composed brief: the pane
round wraps the brief in it each round, after composition, so the per-start record does not count its bytes.

The first start of a unit run (or of a lone assignment) pins the project's set and the shipped one in
`start-rules.json` beside it; every later start, a resume included, composes over the pinned sets, as a persona is
composed from its pinned text. A brief that cannot be composed starts no worker.

## 4. Ports

Each port has one adapter today, wired by the host. The crate itself does no I/O.

- **`RuleSet`**: ACE's compiled effective set, read through ACE's reader, which recomputes the digest and checks
  `schemaVersion` and `whenKeysVersion`.
- **`FactRegistry`**: the keys and value types of ACE's registry; the allowed values of a `live` key are read fresh
  from its source on every call (ACE's `ValueSource`), never hard-coded.
- **`ToolPresence`**: says whether the tool a held unit needs is present for the agent being started. The host adapter
  reads the tool's `presence` probes from `distribution/outside-tools.v1`; an unknown tool is present. The crate does no
  I/O, so the answer is passed in.
- **`RecordSink`**: appends the per-start record through Observe's record door.
- **`Contributor`**: the live door. A component implements `contribute(facts) -> Option<Block>` and registers it in
  `start-contributors.v1.json` with its `when:`, owner, byte budget and timeout. The host builds one adapter per
  registered row for each start, from what the request carries; a row the host has no adapter for fails the start as
  a host defect. The one row today is `rotation-handoff` (owner session-host): a head whose `agentLifecycle` is
  `rotate` gets the latest handoff of its lineage (persona and session name) as the last block of its opening. Its
  budget is 40000 bytes: the handoff is already cut to 10000 characters, and that is the most 10000 characters can
  take in UTF-8.

## 5. The contract

| Argument | Type | Schema | Owner of the values |
|---|---|---|---|
| `facts` | a map from fact key to a value: a string, or a non-empty list of strings for a fact a project has several of (`language`); a `when:` matches a list fact when any of its values is allowed | [start-request.v1.json](../../../packages/agent-start-context/contracts/start-request.v1.json), keys from ACE's `when-keys.v2.json` | the live sources named by each key |
| `payloads` | a list of a closed tagged union: `assignment`, `task`, `handoff`, `for-question` | the same schema | each variant's producer |
| `delivery` | one of `opening`, `prompt-arg`, `agent-file`, `hook-context` | the same schema | Agent Protocol (how the text reaches the agent) |

Payloads carry content their producer owns; `compose` places them and never rewrites them. `assignment` is
Execution's assignment block (objective, write scope, result claim), rendered by Execution. `task` is a head's bound
item path and kind, plus the workflow id when the route table of the item's domain gives the item one that the head's
persona runs; the task block then names `fgos workflow show <id>`. `handoff` is the rotation handoff for a successor head, and this is its one channel. `for-question`
is a question id.

The answer, [start-context.v1.json](../../../packages/agent-start-context/contracts/start-context.v1.json):
`blocks[]` in order, each with `id`, `source` (a rule id, a payload kind, a contributor id or `outside:<toolDir>/<unit>`), `text` and `bytes`;
`matched[]`, the rule ids chosen; `ruleSetDigest`; `record`, the id of the per-start record; `dropped[]`, blocks left
out by the budget or by a failed contributor; `outsideBlocks[]` for a setup start only (section 3.1).

### 5.1 Refusals

[refusals.v1.json](../../../packages/agent-start-context/contracts/refusals.v1.json). Every refusal is named and
fails closed:

| Code | When |
|---|---|
| `start-fact-unknown` | A fact key is not in ACE's registry. |
| `start-fact-value-invalid` | A fact value has the wrong type, or is not among the values its live source allows now. |
| `start-fact-missing` | A key the start kind requires (`requiredFacts`) is absent. |
| `start-payload-invalid` | A payload is not one of the four variants or does not match its variant's schema. |
| `start-rule-set-invalid` | The effective rule set is missing (a `setup` or `agent-file` start; a session start reads a missing one as empty), has an unsupported `schemaVersion` or `whenKeysVersion`, or its digest does not match its rules. It replaces `start-unit-invalid` of the first draft: a bad rule is refused by ACE when it is written. |
| `start-delivery-unsupported` | The delivery is not one of the four, or the caller's CLI cannot take it. |

## 6. Fail closed, fail open

The `language` fact is filled by the host's `start-context` route for every request that does not carry it, from
`startContext.languages` (set in config, else detected from the marker files at the project root), so head, worker and
hand-opened starts all get it with no change to their builders. Only ids of the marker table count; a config read
failure or no language leaves the fact out and never refuses a start.

A request that does not validate, and a rule set that does not verify, refuse the whole start: no partial text is
returned. A contributor that errors or exceeds its timeout is left out and listed in `dropped[]` with its reason: one
broken component cannot stop every start.

## 7. Budget and order

Each delivery has a byte budget. Rule blocks come in ACE's composition order (kind order, then scope breadth, then
specificity, then authority, then source path, then id). ASC then places payloads and contributor blocks after the
rules they serve: the matching rules first, then a worker's persona block (required, never dropped), then the payloads in
request order, then the contributor blocks in
registration order. Payloads and rules of kind `law` are required; other rules and contributor blocks are optional.
Optional blocks beyond the budget are dropped lowest priority first, contributors before rules and later before
earlier, and every dropped block is listed in the answer and the record, so growth shows as numbers rather than
silent bloat. A contributor's own block larger than its registered `budgetBytes` is dropped the same way.

## 8. The per-start record

Each `compose` call writes one Observe v2 record of a declared `start-context` kind through Observe's record door
(kinds declared at the place of use, `apps/fgos/src/wiring/observe_declarations.rs`). It carries the facts, the rule
set digest, the shipped set's digest and the ids replaced or left out in the merge, the matched rule ids, the bytes per block and the dropped blocks with their reasons. The record makes the
token cost of every start measurable.

The record is an Observe record (`apps/fgos/src/wiring/start_context.rs`), not a field of `start-context.v1`. Its outside
summary is declared as Observe attributes and measures in `packages/agent-start-context/rust/observe-kinds.json`, per
tool: `inlineBytes`, `skillBytes`, `skippedBytes` (units not placed) and `unselectableBytes` (twins read from ancestor or
global files), so outside text shows next to the fgOS rules in the same record.

A head's start request carries `launch`, the head key (`head-<persona>-<name>-<gen>`), which is the run's assignment id. It is not a fact and never reaches rule matching or the composed text; the record carries it as ref `start:<launch>` (`start` is a subject kind declared in `observe-kinds.json`), so a transcript's first-turn measure matches its composed bytes exactly. Hand-opened and setup starts name no launch and write no ref.

### 8.1 The table op

`fgos internal start-context table [--json]` answers what each start costs in outside text, without starting anything.
Inputs: the effective set, the held units, `instruction-readers.v1`, `outside-tools.v1` and the personas of
`core/agents/`. One row per start kind (`head`, `worker`, `hand-opened`, `setup`), persona or role, agent CLI and tool:

- **before**: the outside bytes the CLI reads whole when nothing is held, every copy counted (Claude Code in the main
  checkout reads AgentKit three times);
- **after**: the bytes `compose` places for that start (inline and skill lines), plus the standing and skill lines the
  setup projection writes into `AGENTS.md` counted once per CLI that reads it, plus the unselectable sources;
- **tokens** are bytes / 4.

A persona the host cannot resolve (`fgos-placeholder`) is skipped with a named reason, never counted as zero.

## 9. One producer

ASC is the only producer of persona, ritual, on-wake and opening text, and the one composer of a worker's brief.
Execution keeps rendering its assignment block and passes it as a payload. The door row
`packages/component-authority/model/doors/compose-start-text.yaml`, run by `test/architecture.test.mjs`, fails when a
second producer appears.

## 10. Lịch sử quyết định

| Topic | Decision | Date | Source |
|---|---|---|---|
| One owner of start text | One owning component, Agent Start Context (a tier-3 Rust crate), owns the text every fgOS-started agent receives at start; spawning and delivery keep their owners (run supervisor, Agent Protocol); the engine's `PromptPort` stays and its host side becomes an adapter of the crate. | 2026-11-22 | [discussion](../../../plans/discussions/ds-2d55ty37zz-agent-start-door-and-context-seam/DISCUSSION.md), owner 18:23 |
| fgOS-owned text only | Scope is fgOS-owned text only; the MDView, AgentKit and GitNexus blocks are external and not touched. **Superseded by the 2026-12-01 row "Outside text selected by the composer".** | 2026-11-22 | same discussion, owner 17:15 |
| Hand-opened sessions through a SessionStart hook | Sessions opened by hand go through the composer by a SessionStart hook (claude, codex, agy); with no role they get the project's entry persona. | 2026-11-22 | same discussion, owner 17:45 |
| Two topics leave this design | The decision component for fixed-option judgments and the entry-persona UX flow are separate items. | 2026-11-22 | same discussion, owner 17:30 and 17:50 |
| The compose contract | The contract is `compose(StartRequest{facts, payloads, delivery}) -> StartContext \| Refusal`, every argument typed by a v1 schema; payloads are a closed union; delivery is an enum; refusals are named. | 2026-11-22 | same discussion, owner 19:37 and 19:50 |
| Two doors in: static rules and live contributors | Two doors in: static rules selected by `when:` facts, and live context from registered contributors with a budget and a timeout that fail open; one matcher for setup and start. | 2026-11-22 | same discussion, owner 19:50 |
| Slice order | Slice order: delete the dead Node mirror first, then spec and crate with every producer moved at once and the one-producer test, then doctrine by facts and the handoff as a contributor, then the AGENTS.md cut and the hand-opened hook. | 2026-11-22 | same discussion, owner 19:50 |
| Rules from the agent context engine; ASC the only selector | Static rules come from the Agent Context Engine, the one rule store; ASC is the only selector and the setup step (`fgctl init`, `fgos doctor --fix`) writes AGENTS.md through `compose`. | 2026-11-25 | [ACE discussion](../../../plans/discussions/ds-e26zcar63f-agent-context-engine/DISCUSSION.md), owner 15:51 |
| The key registry belongs to the agent context engine | Amends the compose contract: the fact key registry belongs to the Agent Context Engine; ASC fills values from live data, matches, and reads one checked effective rule set with a digest. | 2026-11-25 | ACE discussion, owner 16:35 |
| Outside text selected by the composer | ASC selects the outside units ACE holds like an fgOS rule: inline, as one skill line, or not at all (clash units only for a hand-opened start without persona; a held unit is not placed where the CLI already reads a twin); a setup start answers `outsideBlocks[]`; the per-start outside summary is Observe attributes; op `table` shows before and after per persona and CLI. Supersedes "fgOS-owned text only" (2026-11-22). | 2026-12-01 | [ds-2la64d7syu](../../../plans/discussions/ds-2la64d7syu-outside-tool-instructions-held-and-loaded-by-context/DISCUSSION.md); owner answer `q-ih7l4xeldo` = A |
| Setup projection ignores twins above the project (D-ADR0084 (the tracked AGENTS.md is the same on every machine)) | The generated `AGENTS.md` is tracked, so it must be identical on every machine: the `setup` start never looks for a twin already read from a folder above the project or in the account folder, and always prints the one-line pointer for those outside-tool blocks (commit `2b190ea547`, included in `aa5fdaea`). Before it, the assembler omitted a block when the same rule file sat above the project, so `AGENTS.md` differed by five "Outside tools" lines between a developer machine and a clean CI checkout and the projection comparison failed. Consequence: the principle "no CLI loads a unit twice" has one small exception at setup, a one-line pointer, traded for a tracked file that is the same everywhere; every other start keeps the twin check. The outside text itself is unchanged and the scope of `q-ih7l4xeldo` still holds. Rejected: untracking the outside part of `AGENTS.md` (a much larger change to how the file is generated). Reversible by reverting `2b190ea547`. | 2026-12-11 | owner approval 2026-12-11; refines the 2026-12-01 row "Outside text selected by the composer" |
| Worker briefs through the composer | Every worker brief is composed by ASC: rules, persona, then Execution's data-only assignment block; worker conduct is rule units; the engine's own persona and conduct text is removed. The terminal file protocol stays transport. | 2026-12-25 | owner decision 2026-12-25 (analysis-261225-0824 §6.5c K2, K4; §6.5e X1) |
| Shipped core rules | The release ships the compiled core rules and ASC merges them with the project's set; a missing project set is empty, an invalid one refuses; a project never drops a shipped rule; both digests are recorded; a unit run pins both sets. | 2026-12-25 | owner decision A, 2026-12-25 |

The owner approval of 2026-11-22 that called ASC "the first slice of ACE"
([owner-approval-ace-boundary.md](../../../plans/261122-1946-agent-start-context/reports/owner-approval-ace-boundary.md))
is superseded by the 2026-11-25 decision that ACE and ASC are two components joined by a contract and kept as a record.
| List-valued start facts and the `language` fact | A fact value is a string or a list of strings (additive); matching is any-of on both sides. The host fills `language` from `startContext.languages` in one place, the `start-context` route. | 2026-12-19 | [plan 261219-2224-coding-toolchain-port-rust-first](../../../plans/261219-2224-coding-toolchain-port-rust-first/plan.md); D-ADR0100 (one language marker table; a list-valued start fact for the language when-key) |
