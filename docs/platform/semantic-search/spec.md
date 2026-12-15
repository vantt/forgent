# Semantic Search Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Define the one component that links the search engine pkm and opens index databases, the search spaces it declares, and the one lifecycle door of every index
Design status: Accepted. Discussion ds-gp3bqjquhs settled on 2026-12-10 (SS-D1 to SS-D9); the owner moved the engine pin to v0.9.0 on 2026-12-15. Amendments go through "Lịch sử quyết định"
Implementation: Not on main yet. Plan 261210-1810-semantic-search-space builds it on one integration branch and lands once; until that land this document describes the accepted design, not running code
Canonical: No, until the plan's integration phase lands the component and sets this field to Yes
Owner: Semantic-search component (layer T0-native, kernel, platform scope)
Source: packages/semantic-search
Contracts: packages/semantic-search/spaces.v1.json (the space declaration file)
Provenance: First written 2026-12-15 from discussion ds-gp3bqjquhs and plan 261210-1810-semantic-search-space (phase 9)
Writer type: Agent draft writer
Canonical for: What a search space is and its fields, the two corpus kinds, the two worker kinds, index freshness, the one-space query rule, the search-space lifecycle door, the pkm pin rule and licence copies, the model source key
Use this when: Adding or changing a search space, a threshold, the index lifecycle door, the pinned engine tag, or the model source
Do not use this for: What `fgos doc locate` does around its search (document identity), the rule checks and the backlog near-duplicate check (agent context engine), authority locate's text ranking (component authority)
Last reviewed: 2026-12-15
Related:
- docs/platform/documentation/subcomponents/document-identity/spec.md
- docs/platform/agent-context-engine/spec.md
- docs/platform/component-authority/spec.md
- docs/platform/packaging-distribution/spec.md
- docs/platform/component-boundary.md
- docs/platform/platform-foundations.md
- plans/discussions/ds-gp3bqjquhs-semantic-search-space/DISCUSSION.md
- plans/261210-1810-semantic-search-space/plan.md
```

Read with: [document identity spec](../documentation/subcomponents/document-identity/spec.md) (the door `fgos doc locate`),
[agent context engine spec](../agent-context-engine/spec.md) (the rules check and the backlog near-duplicate check),
[component boundary](../component-boundary.md), and the settled discussion
[ds-gp3bqjquhs](../../../plans/discussions/ds-gp3bqjquhs-semantic-search-space/DISCUSSION.md).

## 1. Purpose

Semantic search answers one question for a component that owns a body of text: which entries of this body are nearest
in meaning to this text or to this entry. fgOS does not build a search engine. It links one, pkm, and this component is
the only place in fgOS that links it and the only place that opens an index database.

Before this component, two components each linked pkm and each carried their own copy of the same glue: how a search
session is opened, how long to wait for an index, how an engine error is named, where the model lives. One raise of the
engine tag had to be made in two places, and the backlog near-duplicate check borrowed a threshold that was measured on
a different body of text. A third consumer was on its way. The owner chose to make "search space" a first-class
concept: each purpose of searching is declared once, and the purposes never blur into each other.

The rule this component exists to keep: **code is gathered, data is not.** There is one copy of the glue and one index
per space. A similarity score has meaning only inside the body of text it was measured on, so two bodies are never put
in one index and two spaces are never ranked together.

## 2. Ownership boundary

| Owns | Does not own |
|---|---|
| The only link to pkm and to the embedding runtime; the one pinned engine tag (section 10) | Any change inside pkm (made in pkm's own repository) |
| The space declaration file and the meaning of every field (section 3) | What an owning component does around its search: narrowing by area, exact-name mentions, canonical names, how a refusal is worded (the owning component) |
| Every index database and the directory of each space, including the path, which is derived from the space id | The corpus of a `tree` space: the files belong to the project and this component only reads them |
| The index lifecycle of every space through one door (section 8) | The order in which a caller asks several spaces (the asking skill or workflow) |
| Readiness, the bounded wait and the named states of an index (section 7) | Starting a process: an external worker is started by the host through a port this component declares (section 5) |
| The check and fetch of the shared embedding model, and the model source key (section 9) | Which doctor group shows the rows (packaging-distribution) |
| pkm's licence copies shipped in a release (section 10) | The text ranking of `fgos authority locate` (component authority) |

Layer: T0-native, a foundation leaf (hexagon `kernel`, no orchestration ring, platform scope). It knows no component
above it. Components above it adapt to it: they name a space, hand in what the space needs, and read the answer.

The engine and the embedding runtime sit behind a build switch. A consumer that does not turn the switch on links
neither, so a reader of rules or of the space catalogue stays small. A structure test keeps the boundary: no other
component names pkm as a dependency, and no other component's code names the index directory.

## 3. What a space is

A **search space** is one declared purpose of searching: one body of text, one question it answers, one index, one
threshold. A space is one row of the declaration file `packages/semantic-search/spaces.v1.json`. The file is a code
contract of this component, kept beside its code. It is not a user setting, so it is not a config key; only a knob a
user really turns becomes one (section 9). The owning component adds or changes its own row through review.

Every space declares all of these fields:

| Field | Meaning |
|---|---|
| `id` | The name of the space. Callers name a space only by this id. The index directory is derived from it: `.fgos/runtime/search-spaces/<id>/` under the project. No caller passes or holds an index path. An id that the file does not declare is refused before any path is built. |
| `owner` | The component that owns the purpose and the body of text. It owns the row and serves the question through its own door. |
| `question` | The question the space answers, in plain words, for a person or an agent choosing where to ask. |
| `door` | The verb that serves the question, or `internal` when only a write gate uses the space and nobody asks it directly. |
| `corpus` | Which body of text is indexed, as one of two kinds, `tree` or `mirror` (section 4). |
| `threshold` | The similarity score at which the owner's check acts, together with where the number was measured, or the label `provisional` when it has not been measured on this body of text yet. The declaration is the one source of the number: the component writes it into what it hands the engine, and no caller keeps a second copy. |
| `worker` | Which kind of index worker serves the space, `external` or `thread` (section 5). |
| `worker_idle` | How long a worker stays alive after its last use, in seconds. `0` means it does not outlive the call. |

The list of files already indexed lives inside the index of the space itself. There is no second ledger.

The spaces declared when the component lands:

| `id` | `owner` | Question it answers | `door` | `corpus` | `worker`, `worker_idle` | `threshold` |
|---|---|---|---|---|---|---|
| `doc-locate` | documentation | Which maintained document already carries this claim? | `fgos doc locate` | `tree` | `external`, 600 s | as the file states |
| `rules` | agent-context-engine | Which rule in force is nearest in meaning to this rule unit? | `internal` (the rules check at write time) | `tree` | `thread`, 0 | 0.93, measured on the rule corpus |
| `rows` | agent-context-engine | Which open backlog row is nearest in meaning to this row? | `internal` (the near-duplicate check when a row is opened) | `mirror` | `thread`, 0 | 0.93, `provisional` |

The file is the truth; this table is orientation and is checked against the file when the plan integrates. A fourth
space, `authority` (component rows of the authority model, found by meaning), is added only when its recall measure is
positive (SS-D2, SS-D6).

## 4. Corpus kinds and who may delete where

A space's corpus is one of two kinds.

| Kind | What the caller hands in | What this component does | Who may delete |
|---|---|---|---|
| `tree` | A directory it names, with include and exclude rules | Reads it. Never writes, moves or deletes inside it. | Only the project's own writers. This component deletes nothing in the tree. |
| `mirror` | A list of files, on each call | Copies them into a tree it owns under the space directory, and removes from that tree what the list no longer names | Only this component, and only inside the mirror tree of that space. No other code deletes there. |

Everything this component writes for a space is under that space's directory: the profile and packs it was handed, the
mirror tree, the index databases and the worker log. A caller hands in texts and lists, never a path to write to.

Three deletions exist, and each has one owner:

1. **Mirror entries.** A file the caller no longer lists is removed from the mirror tree (above).
2. **The space's own index databases.** The component keeps a digest of the profile and packs it was handed. When the
   digest differs, the index no longer matches its declaration: the component removes its own database files, which
   have fixed names inside the space directory, and rebuilds.
3. **Nothing else.** No lifecycle verb deletes an index (section 8), and no consumer deletes inside a space directory.

An index is a view, not a truth (platform law L3). Losing a space directory costs one rebuild and loses no fact.

## 5. Worker kinds

Indexing is done by a worker. A space declares which of two kinds it uses.

| Kind | Where it runs | Lifetime | Fits |
|---|---|---|---|
| `external` | A separate, detached process, one per corpus | Lives `worker_idle` seconds after its last use, then exits by itself | A large corpus whose first index takes longer than one command lives. `doc-locate` on the fgOS corpus takes about 20 minutes to build. |
| `thread` | Inside the calling process | Dies with the call (`worker_idle` 0) | A small corpus whose index is ready within a bounded wait. `rules` takes about 5 seconds. |

Rules that follow from the kinds:

- **The component never starts a process.** For an `external` space the host starts the worker, through a port this
  component declares and the host implements once. The worker's entry is the lifecycle verb `run` (section 8).
- **A short-lived call cannot finish a first index on a `thread` worker unless it waits.** The worker dies with the
  call, so a caller of a `thread` space that returns at once never reaches a ready index. Such a caller waits for
  ready with a bound, and gets a named refusal when the bound passes.
- **A caller of an `external` space does not wait for the first build.** It gets an answer marked as partial, with the
  index state and the command that shows progress. The worker goes on after the call ends.
- One component serves both kinds; the kind is data of the space, not a choice of the caller.

## 6. Freshness

An index is checked and updated **only when someone asks** (SS-D8). Nobody keeps a worker alive. There is no daemon,
no standing watcher, and no warming of an index after a land.

- On each question the engine compares the corpus with what the index holds, by file time and size. That pass costs
  tens of milliseconds for a few thousand files. Only changed files are read again, and a text whose content did not
  change keeps its stored vector.
- An `external` worker watches the corpus while it lives, that is, for `worker_idle` seconds after its last use.
  Outside that window, and on every call of a `thread` space, the comparison above runs first.
- A full rebuild happens only when the index is missing, when the model changes, when the profile or packs of the
  space change (section 4), or when a raised engine tag changes the index format.
- Moving an index to a new place is never migrated: the space rebuilds once at its path.

## 7. Queries and readiness

**One query names exactly one space** (SS-D4). A caller that needs several spaces asks them one after another. No
function takes several spaces, and scores of two spaces are never merged or ranked together.

- A query asks **by text** or **by an entry of the corpus** (a note the space already holds), with a limit. Asking by
  entry keeps the score in the measure the threshold was taken in; a text query is rescored for language and does not.
- **The asking side keeps the order** (SS-D5). A skill or workflow that looks in several places decides which space
  comes first, for example authority before documents at the write door. This component holds no such order.
- **Agents do not call this component directly.** They ask through the door of the owning component, which adds its
  own work around the answer. To learn what can be asked, a person or an agent reads the catalogue (section 8).
- An index reports one of the states `starting`, `indexing`, `ready` or `broken`, or a not-ready refusal when no index
  exists yet. A caller may wait for `ready` with a bound.
- When the embedding model is missing, search by meaning cannot run. The owning door says so and names the fix
  (section 9); it never skips the search silently.

Beside ranking by meaning, the component carries what its consumers used from the engine directly: the locate request
of `fgos doc locate` and its recall evaluation over a gold file, and, for the rules space, a graph-only opening with
the in-force selection and the validation rules over rule units. These are served through this component so that no
consumer links the engine. Their meaning stays with the owning component's spec.

## 8. The lifecycle door

One door serves the index lifecycle of every space (SS-D7):

```txt
fgos search-space status|stop|reset|run [--space <id>]
```

It replaces the `doc index` verb group of the documentation door, which is removed in the same change with no alias.

| Verb | Does | Reads | Writes | Deletes |
|---|---|---|---|---|
| `status` | With `--space`: reports that space's index state. Without `--space`: lists the catalogue, one line per declared space with id, question, door and index state. | The declaration file; the state of each index | Nothing | Nothing |
| `stop` | Stops the running worker of the space. A `thread` space has no worker outside a call. | Whether a worker runs | Nothing in the index | Nothing |
| `reset` | Clears the crash history of the space's worker, so a worker that gave up after repeated failures may start again. | The crash history | The cleared crash history | Nothing. The index, the mirror and the log stay. |
| `run` | Runs the index worker of an `external` space in this process until it is idle for `worker_idle`. This is the entry the host starts detached; a person rarely calls it. On a `thread` space it is refused by name. | The declaration, the corpus, the profile and packs, the model | The index databases and the worker log, inside the space directory only | Index entries of files that left the corpus; nothing outside the space directory |

The catalogue comes from the declaration file and nowhere else, so a space that is declared is listed and a space that
is listed is declared.

Doctor carries one read-only pointer row for every space, `semantic-search-index`: it counts the spaces that are not
built and names `fgos search-space status`. It warns, never repairs and never fails. Repair of an index is this door's
job, on its normal path.

## 9. The embedding model and its source key

All spaces share one embedding model. It is the only thing they share.

- The model is stored once per machine, in the machine model folder, for every project and every linked worktree.
- It is a runtime dependency, so it has a doctor row, `semantic-search-model`, and a fix,
  `semantic-search-model-fetch`, which downloads it and refuses a file with the wrong checksum.
- The config key `semanticSearch.modelSource` says where the fix fetches from: the default public source, a mirror, or
  an offline folder. It is the one user knob of this component, so it is registered in the config standard and schema
  like every key.
- The earlier key `docLocate.modelSource` is **refused by name**. When the old key is set and the new one is not, the
  fix stops and says which key to set. It never falls back silently to the default source: a project that pointed at a
  mirror or an offline folder must not start downloading from a public site because a key was renamed.

## 10. The pin rule and licence copies

- **One tag, one crate.** pkm is pinned by one tag, written in one build manifest, that of this component. The pin is
  tag `v0.9.0`, commit `8a4cefd18a6cdcdf75db0d297ed5aff53d2786ac`. The commit is recorded so that the lock file can be
  checked against it, not only against the tag's name.
- **A raise is its own change.** It is made once, here, for every part of pkm at once, and it reruns the recall gate of
  `fgos doc locate` on the pinned corpus (91.7% / 95.8% and 67.0% / 92.0% at top 3 / 10, the numbers to hold or beat).
  A drop is a deviation, not a tuning question.
- **Licence copies ship with every release.** pkm's licence, with its grant to fgOS, and pkm's third-party list are
  kept as byte copies under `packages/semantic-search/third-party/pkm/` and are part of the shipped file list. They
  are copied again from the new tag at each raise. A test of this component compares the copies with what the pinned
  engine reports.

## 11. Known limits

- The first question after an upgrade that moves or reformats an index pays one rebuild (about 20 minutes for
  `doc-locate` on the fgOS corpus). A worker started by the previous release exits by itself after its idle time.
- A `provisional` threshold is a carried-over number, not a measured one. The `rows` threshold stays `provisional`
  until it is measured on the real backlog.
- Search by meaning is a recall aid. The owning component's spec says what its check promises; this component
  promises a ranked answer inside one space, nothing across spaces.
- The model source key is project-scoped but steers a machine-wide download. That is unchanged from the earlier key
  and is left to its own backlog row.

## 12. Measured

Named slots, filled by the plan's integration phase from its measure reports. An empty slot means "not measured yet",
never zero.

| Measure | Value | Measured on | Source |
|---|---|---|---|
| First-query time, `doc-locate` (index absent, until the first complete answer) | _empty_ | _empty_ | _empty_ |
| First-query time, `rules` | _empty_ | _empty_ | _empty_ |
| First-query time, `rows` | _empty_ | _empty_ | _empty_ |
| Index size on disk, per space | _empty_ | _empty_ | _empty_ |
| Per-worktree index: does each linked worktree build its own index of a space? | _empty_ | _empty_ | _empty_ |
| `rows` threshold measured on the real backlog (replaces `provisional`) | _empty_ | _empty_ | _empty_ |

## 13. Lịch sử quyết định

Decisions SS-D1 to SS-D9 were settled in discussion
[ds-gp3bqjquhs](../../../plans/discussions/ds-gp3bqjquhs-semantic-search-space/DISCUSSION.md), section 4 (decision
table) and section 6 (design), on 2026-12-10. The owner's answers are in the question store under the ids named below.

| ID | Decision | Date | Source |
|---|---|---|---|
| SS-D1 | The space declaration does not live in component authority, which has another job, nor in the config standard. Semantic search keeps one declaration file beside its code; an owning component adds its row through review. It is a code contract; only a knob a user really turns becomes a config key. | 2026-12-10 | ds-gp3bqjquhs section 4; owner round 2; `q-lt67lzxqcw` (option C with text: a file beside the code) |
| SS-D2 | Recall of authority rows, text against hybrid, is measured first and outside the repository tree. The `authority` space is built only on a positive measure. | 2026-12-10 | ds-gp3bqjquhs section 4; `q-yi4a7tdsmv` = A |
| SS-D3 | A new component at layer T0-native, id `semantic-search`, is the only one that links pkm and opens index databases. A structure test keeps it so. | 2026-12-10 | ds-gp3bqjquhs section 4; `q-ptc7phxteh` = A |
| SS-D4 | A query takes exactly one space. Searching several spaces is asking them in turn. Scores of two spaces are never ranked together. | 2026-12-10 | ds-gp3bqjquhs section 4; owner round 3 |
| SS-D5 | The asking side (skill or workflow) keeps the order of spaces. Each space declares `question` and `door` (`internal` when only a write gate uses it). The lifecycle door without `--space` lists the catalogue from the same file. Agents ask through the owning component's door, not this component. | 2026-12-10 | ds-gp3bqjquhs section 4; owner round 5; `q-vng5yaupnx` |
| SS-D6 | No Markdown notes are generated and no file is split from YAML. The `authority` space indexes the model file as it is, once pkm (in its own repository) reads list entries as units and searches at unit granularity. Wording corrected on 2026-12-14 (owner direction A). Its clause "raising the pin belongs to the authority task alone" is replaced by the 2026-12-15 entry below. | 2026-12-10, amended 2026-12-14 | ds-gp3bqjquhs section 4 and round 11; `q-ol56udorsr` |
| SS-D7 | Semantic search owns the index lifecycle of every space through one door, `status`, `stop`, `reset`, `run` with `--space`. It replaces the documentation door's index verbs, which are removed with a changelog entry. Doctor has one pointer row for every space. | 2026-12-10 | ds-gp3bqjquhs section 4; owner round 10; `q-mblyimhf4s` = A |
| SS-D8 | An index is checked and updated only when someone asks. No daemon, no standing watcher, no warming after a land. Each space declares its worker kind and `worker_idle`. | 2026-12-10 | ds-gp3bqjquhs section 4; owner round 9; `q-gz42sjjjhf` = A |
| SS-D9 | Each space declares its own threshold with its measure evidence, or the label `provisional`. The rows check stops borrowing the rules threshold (`provisional` 0.93 until measured). | 2026-12-10 | ds-gp3bqjquhs section 4; `q-3pvpogzsq3` = A |

Later directions:

- **2026-12-14: the authority space waits for per-entry units, not for split files.** pkm `v0.8.0` read a YAML file as
  one note, so a list of rows could not be ranked row by row. The owner refused one file per row and allowed a request
  to pkm to grow its existing concepts. This is the SS-D6 amendment above. Source: ds-gp3bqjquhs, round 11.
- **2026-12-15: the pin moves to `v0.9.0` for every crate at once.** Owner direction in the planning session: pin the
  newest pkm tag that carries per-entry units and unit-granularity search (`v0.9.0`, commit
  `8a4cefd18a6cdcdf75db0d297ed5aff53d2786ac`, released 2026-12-14), raise it once for every crate that linked pkm, and
  leave it held by semantic search alone when the plan closes. This replaces the earlier wording "the pin does not
  change outside the authority task" (the discussion's constraint line and SS-D6). The raise crosses two pkm releases,
  so the recall gate of `fgos doc locate` runs on the pin alone before any glue moves. The direction was given in chat
  and has no question id; it is confirmed when the owner sets the plan ready. Source:
  [plan](../../../plans/261210-1810-semantic-search-space/plan.md), "Owner questions".
- **2026-12-15: decided by the planner inside that direction, reported, not asked.** The plan lands once from one
  integration branch, so main never holds a half-moved state. The model source key moves to
  `semanticSearch.modelSource` and the old key is refused by name (section 9). No index is migrated: each space
  rebuilds once at its new path. Source: the same plan, "Owner questions" and "Non-goals".

## 14. Related files

| Relationship | File |
|---|---|
| settled design | [ds-gp3bqjquhs discussion](../../../plans/discussions/ds-gp3bqjquhs-semantic-search-space/DISCUSSION.md) |
| builds it | [plan 261210-1810-semantic-search-space](../../../plans/261210-1810-semantic-search-space/plan.md) |
| consumer: `doc-locate` | [document identity spec](../documentation/subcomponents/document-identity/spec.md) |
| consumer: `rules`, `rows` | [agent context engine spec](../agent-context-engine/spec.md) |
| consumer, conditional: `authority` | [component authority spec](../component-authority/spec.md) |
| doctor rows and the install story | [packaging-distribution spec](../packaging-distribution/spec.md) |
| layer and boundary | [component boundary](../component-boundary.md) |
| law: an index is a view | [platform foundations](../platform-foundations.md) |
