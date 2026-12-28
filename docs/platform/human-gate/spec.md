# Human Gate Component Specification

```txt
Document type: BA-grade area specification
Audience: Owner, maintainer, implementation agent
Purpose: One authority that decides whether a guarded step needs a human, asks, turns a human answer into a grant and refuses a guarded step without one
Design status: Owner decisions 55 and 56 (plans/261021-1118-harden-low-layers-bottom-up/plan.md); built by plans/261030-1029-harden-gate-door-two-levels; one owner question open (section 11)
Implementation: `packages/human-gate/rust` (crate fgos-human-gate, pure domain) holds decide, ask, grant, require, show, risk and merge consent; the host serves `fgos gate` (apps/fgos/src/wiring/human_gate.rs) and the level (apps/fgos/src/wiring/gate_level.rs, verb `fgos gate-bypass`); every guarded step calls the door
Canonical: Yes for the scope below
Owner: Human gate component
Source: packages/human-gate/rust (crate fgos-human-gate); host wiring apps/fgos/src/wiring/human_gate.rs and gate_level.rs
Contracts: packages/human-gate/contracts/ (refusals.v1.json, human-gate-event-streams.v1.json, human-gate-event-payloads.v1.json); packages/host-runtime/rust/src/catalog.rs (`gate.read`, `gate.write`, `gate.level.show`)
Provenance: plans/261030-1029-harden-gate-door-two-levels/plan.md (revision of 2026-12-14) and its phase deviations
Writer type: Agent draft writer
Canonical for: The gate-bypass level, the gate decision, the gate grant, merge consent and enforcement at guarded steps
Use this when: Changing when a step needs a human, how a human approves it, or what a step without approval does
Do not use this for: The question record and its answer (questions), Work item status (work-item), the path-class table's schema (config)
Last reviewed: 2026-12-15
Related:
- docs/platform/questions/spec.md
- docs/platform/config/spec.md
- docs/platform/workflow/spec.md
- docs/platform/runner/subcomponents/h-6979005beaf7/spec.md
- plans/261030-1029-harden-gate-door-two-levels/plan.md
```

## 1. Purpose and owned decisions

Some steps must not run without a human: accepting the plan of an item, merging its work, a
Workflow step marked for consent. The decision whether such a step needs a human, and the proof that a human agreed,
live in one place that an agent cannot write for itself by typing a flag.

This component owns:

| Decision | Owner here |
|---|---|
| The gate-bypass level names (`off`, `light`, `standard`, `heavy`) and what each lets pass | the decision; the host reads a project's level (section 3) |
| Whether a guarded step runs without a human (`auto`), asks (`ask`) or is refused because its facts cannot be read (`deny`) | `decide` (section 5) |
| The risk class of an action, from its facts | `risk` (section 6) |
| What counts as a grant | a policy grant, or an approving answer through a human channel (section 7) |
| Refusing a guarded step that holds no grant | `require`, called by the guarded verb (section 8) |
| Consent to a merge on its real diff | `merge_consent` (section 8) |

It does not own: the question record, its answer and who may answer (questions); the status of a Work item, including
`awaiting-human` (work-item); the schema of the `riskPaths` section (config, read here); failing-test-first, which is
doctrine of the implement skill and no gate reads ("Failing test first", since
D-ADR0096 (the Iron Law refusal leaves the land)).

**One boundary, one verb per act.** The questions door records every answer to a question, a gate's ask included; the human gate door never records an answer, it only judges whether a recorded answer grants a gate, and grants a subject that has no question yet. Who uses which verb for which act (the same table stands in `docs/platform/questions/spec.md section 1`):

<!-- answer-boundary:table -->
| Act | Owner uses | Agent uses |
|---|---|---|
| Ask a question | `fgos questions ask` | `fgos questions ask` |
| Answer any question, a gate's ask included | `fgos questions answer <q-id> --option <label>`, the dashboard, the Claude `AskUserQuestion` prompt | an agent CLI is refused `on-word-of-required` unless it names `--on-word-of`; a secretary, shaper or agent relay is recorded and never grants a gate |
| Approve a gate subject that has no ask yet | `fgos gate grant --subject <file\|->` | refused `answer-not-owner` (`agent-channel-cannot-grant` over MCP) |
| Decide whether a step needs a human | — | `fgos gate check` |
| Ask for a gate | — | `fgos gate ask` |
| Approve a Workflow gate step | `fgos workflow answer --approve` | refused (owner channels only) |
| Ack or cancel a question | `fgos questions ack\|cancel` | `fgos questions ack\|cancel` (the asker; cancel also a supervisor or secretary) |
<!-- /answer-boundary:table -->

**Two levels.** The door decides and enforces; Work and the dashboard only show gate state. No code decides from the
Work view (`fgos show` (retired before 468c61e7a6), `fgos list`), the dashboard or the scorecard.

## 2. Shared entities

| Entity | Meaning |
|---|---|
| Subject | What a gate is about: its kind (`plan`, `merge`, `workflow-step`; `context` is retired and only read from recorded grants), its ref, the facts of the action (`writes`, `deletes`, `capabilities`, `outsideReach`, `sizeLines`), an optional digest and the reasons a caller raised. A text hint (the Work item's size, the plan, the cost verdict, a merge's approved scope) feeds `decide` only and is never recorded |
| Approved scope | For a merge: path globs a host says were approved before the change, and the text naming their source (`plan:<dir>@<base>` from the land). The door never reads where they came from; a grant on them records `approved-scope:<source>` |
| Ref | `work:<id>#validateApprove` (kind `plan`), `work:<id>` (kind `merge`), `case:<run>#<step>` (kind `workflow-step`). A grant is matched by kind and exact ref |
| Frame | What a grant allows, fixed when the door asks or the policy grants: the paths and capabilities the subject may touch, the highest risk class it may carry, and for a digest-bound subject the exact digest |
| Digest | For a merge: `git patch-id --stable` of the diff from the merge base to the branch tip, read through the Git door's `Inspect::patch_id` (a binary edit changes it too; an empty diff is `empty`). A clean rebase keeps it; any content change changes it. For a Workflow step: the step subject's digest (`stepSubjectDigest`) |
| Ask | One owner question asked through the questions door for a subject (its ref set to the subject's), with the option that approves (the input's first option) |
| Grant | A policy grant (`human-gate.auto`) or an approving answer to the door's own question given through a human channel |
| Level | The project's `gateBypass.level`; each higher level lets larger work pass without asking |

## 3. Level

- The level is read from the effective config of the project the caller acts on (project file, then the machine's
  global file, then the bundled standard). It fails closed: a refused config, an unknown value or no `HOME` reads as
  `off`. A directory with no project answers the default and creates nothing.
- The standalone `.fgos/gate-bypass.json` of the old shape is not read (owner answer Q1 (a), decision 56). Set the
  level with `fgos config set gateBypass.level <value>`.
- Read operation `gate.level.show` (provider `gate.level.show.builtin`, contracts `gate.level.show.request` and
  `gate.level.show.outcome` 1.0.0), served natively by `fgos gate-bypass`; envelope `data.level`.
- The crate reads no file: the level is an input of the decision. The host's adapter
  (`apps/fgos/src/wiring/gate_level.rs`) reads it through the effective config (`fgos-config`) and the project root
  resolver (`fgos-git` `invocation_root`), and serves `gate.level.show`. The component has no infrastructure
  exception.
- The level never applies to a merge or a Workflow step (section 5).

## 4. Verb and ports

`fgos gate <sub>`, native, two operations as the questions door has: `gate.read` (`show`, `require`, `risk`) and
`gate.write` (`check`, `ask`, `grant`).

| Sub-command | What it does |
|---|---|
| `check <id> --gate validateApprove --plan <f> [--children <json>] --cost <v>` | `decide` for a skill gate of a Work item; answers `{decision: auto\|ask\|deny, reasons}` (a skill continues on `auto`, asks through `ask` and a channel on `ask`, stops and reports on `deny`). An `auto` is recorded as `human-gate.auto`; when the clone has no store or Identity names no caller the answer stands, `recorded: false` is set and a warning names why. An unknown item is refused `work-item-unknown` |
| `check --subject <file\|->` | `merge_consent` for a merge subject (section 8); answers `{consent: {by: policy\|grant\|caller, ...}}` |
| `ask --subject <file\|-> --input <file>` | asks the owner through the questions door and records `human-gate.asked`; prints the `[q-<id>]` marker and the option labels to copy into a Claude `AskUserQuestion` prompt |
| `grant --subject <file\|-> [--option <label>]` | grants a subject as the owner: answers its pending ask (default: its approving option), or, for a subject with no pending ask, asks a fixed question (options `approve`/`decline`) and answers it. An ask already put is answered through the questions door, `fgos questions answer <q-id> --option <approving label>`, which `ask` and `merge-consent-missing` print with the ask's approving label |
| `require --subject <file\|->` | the grant that covers the subject, or the refusal by name (section 8) |
| `show [--work <id> \| --case <run>] [--pending]` | display only: per subject, the pending asks, the grants and the declines |
| `risk --paths <file\|->` | the risk class of a list of paths and the classes they matched (section 6) |

Ports of the crate: `log::GateLog` (the door's Store stream, wired to the store log adapter `StoreLogDoor`),
`ops::Asker` (the owner-question store, reached only through the questions door, caller from Identity),
`ops::Clock`, and `ops::Policy` (the project's level and `riskPaths` classes). A `work:` ref is checked against the
work-item record (the backlog row of that id) before `ask`, `grant --subject` and `check`
(`work-item-unknown`); the row's facts are the gate's Work facts, and a row carries no size or footprint, so a
plan gate on it asks a person.

There is no context gate: `--gate contextApprove` is refused as an unknown gate, and a new subject of kind `context` is
refused `subject-invalid`. A grant of kind `context` recorded before still reads in `show`.

A fast-lane plan (`lane: fast`) takes no `validateApprove` grant: its admission approved the case frame
([supervision spec](../supervision/spec.md), Fast lane; owner answer q-wwwuhluzns, option A). `check` itself is unchanged.

**Node budget: none.** No Node module calls `fgos gate`; the Node adapter `src/native/human-gate-door.mjs` (deleted in 4b667b497c) went with
`approve` and `sync-root` (harden-next-round phase 5f).

## 5. Decide

`decide(subject, level, classes)` returns `auto`, `ask` or `deny` with every reason, in check order:

- A Workflow step always asks (`kind-always-asks`).
- A merge is decided on the facts of its real diff alone, whatever the level: it asks only when they are `high`, then
  for each raised reason. Size, open items, cost and the level do not enter; the earlier gates asked about the
  declared work, and the merge asks late only about what that did not show.
- **A high merge inside its approved scope runs alone.** When the hint carries an approved scope, the diff deletes no
  tracked file and reaches nothing outside the worktree, the caller raised no reason, every written path lies inside
  a scope entry, and every write of a `high` class lies inside an entry that **names** each `high` class the write is
  in, the verdict is `auto` with the one reason `approved-scope:<source>`. Any other case keeps exactly the reasons
  above. An entry names a class when it is a concrete path the class matches, when it equals one of the class's
  patterns, or when it is a glob whose leading literal segments match, segment by segment, the part `Q` of a class
  pattern `Q/**` that holds no `**` (`packages/human-gate/rust/src/**` names `packages/human-gate/**`;
  `packages/x/contracts/**` names `packages/*/contracts/**`). `packages/**` and `**` name nothing, and a class whose
  patterns start with `**` (`**/migrations/**`, `**/*.sql`, the secrets patterns) is named only by a concrete entry.
  One listed file of a class does not open the rest of the class through a wide glob. A merge below `high` runs alone
  as before, with no reason.
- A plan gate without the Work item's facts is denied (`work-facts-missing`).
- Otherwise: `risk:<class>` (with `deletes-tracked-files`, `outside-reach` and `risk-path:<name>` naming why) for a
  class above `low`, `size-not-covered` when the level does not cover the item's size (`off` covers nothing; any
  other level covers its own size and every lighter one), `open-items` when the plan has a real
  `TODO:`/`FIXME(` marker or no `## Outstanding questions` section starting with `None`, `cost-not-reversible` (plan
  gate) for any cost verdict but exactly `REVERSIBLE`, then `raised:<reason>` for each reason the caller raised.
- The plan gate's writes include its children's footprints (`child_footprints`), as facts.

Decide reads no words: no title, description or heavy-keyword list reaches it
(D-ADR0091 (keywords leave every gate; risk from facts)).

## 6. Risk from facts

- A subject is `high` when it deletes tracked files, reaches outside its worktree, or writes or deletes a path of a
  `high` class; `medium` for a path of a `medium` class; else `low`. High wins over medium over low.
- The classes are the effective config's `riskPaths.classes`: a **map keyed by class name**, each class
  `{risk: high|medium, patterns: [glob]}`, merged deep across levels (`x-fgos-merge: deep`). A project
  adds a class or changes one by its name in `.fgos/config.yaml`, and switches a standard class off with `null`. A
  list would not merge across levels and a project's rows would drop the bundled ones, which is why it is a map.
- Patterns match through `packages/write-scope` (the same glob dialect as frames and write scopes); a glob the
  grammar refuses matches nothing, so a malformed class never widens a grant.
- **The generic standard set** (owner answer Q4 (a), `core/config-standard/riskPaths.yaml`), all `high`:
  `migrations` (`**/migrations/**`, `**/*.sql`), `ci` (`.github/workflows/**`), `secrets` (`**/.env*`,
  `**/*secret*`, `**/*.pem`, `**/*.key`).
- **This repository's rows** (`.fgos/config.yaml`), all `high`: `iron-law` (the execution crates and the host's
  composition root: `packages/execution/rust/src/**`, `packages/execution/engine/src/**`, `apps/fgos/src/main.rs`,
  `apps/fgos/src/wiring/backlog_door.rs`, `packages/work-item/rust/src/model/transition.rs`,
  `packages/work-item/rust/src/model/stage.rs`, `packages/workflow/rust/src/propose/classify.rs`,
  `packages/workflow/rust/src/definition/catalog.rs`, `packages/distribution/rust/src/bin_cache.rs`), `cores`
  (`packages/git/**`, `packages/holder-lock/**`, `packages/store/**`), `human-gate` (`packages/human-gate/**`),
  `contracts` (`packages/*/contracts/**`) and `config-schema` (`core/config-schema/**`).
- **No class carries a second verdict.** The `iron-law` class is only a `high` class: the Iron Law refusal and the
  class field `ironLaw` were retired (D-ADR0096 (the Iron Law refusal leaves the land)); a config that still holds
  `ironLaw` or a class field `ironLaw` is warned `config-unknown-key` `retired` and keeps working.

## 7. Channels: what grants and what does not

A grant is either a policy grant (`human-gate.auto`, written when `decide` answered `auto`) or an approving answer to
the door's own question given through one of three human channels:

| Channel | How the answer is recorded | Grants |
|---|---|---|
| Claude Code `AskUserQuestion` | the questions receipt hook's `post-tool-use` event (matcher `AskUserQuestion`) reads the real tool result; an answer whose question text carries the `[q-<id>]` marker answers that question, only if that session or a `head:` role of it asked it, with one of its options; `via` `hook:claude`. A confined head's hook forwards it to the host, `via` `hook:claude-forwarded[-unchecked]`; a confined agent can forge that one on its own question ([questions/spec.md §5](../questions/spec.md#5-who-may-answer-ack-and-cancel), owner decision 2026-12-26), so it never grants a merge: the click door refuses it (`click-cannot-grant-merge`) and the projection declines it `not-human-channel` (owner decision 2026-12-27) | yes, except a merge for a forwarded click |
| Dashboard (gateway) | the gateway answers with `--source gateway:<caller>`; `via` `gateway:<caller>`, and the answer event records the writer (`src`) and the machine (`origin`) | yes |
| CLI from a non-agent session | `fgos questions answer`, `fgos gate grant --subject`, `fgos answer <id> --approve` (retired before 468c61e7a6) or `fgos workflow answer --approve` from a terminal with no agent CLI among its process ancestors (the questions owner check); no route | yes |
| Secretary or shaper relay (`via` `secretary`, `shaper`) | recorded by the questions door | no: decline `not-human-channel` |
| Externally attested answer (`answerer` set) | recorded by the questions door | no: decline `not-human-channel` |
| A cancelled ask | — | no: decline `cancelled` |
| MCP | every verb an MCP script runs carries `FGOS_CALLER_CHANNEL=mcp` (set by the gateway's one MCP chokepoint through `VerbGateway::run_verb_for_channel`); `grant` refuses `agent-channel-cannot-grant` before anything is written, and a merge run over MCP is never the caller's own consent | no |
| An agent CLI session | the questions owner check refuses `answer-not-owner`; nothing is written | no |

`grant` takes no `--source`: the dashboard answers through `fgos questions answer --source gateway:<caller>`. The channel marker can only
lower privilege: no value of `FGOS_CALLER_CHANNEL` lets a caller do more. MCP binds no answer and no
merge function; merge consent is asked by `fgos land` at the trunk. A plain chat answer
is not a grant: the agent asks again through a channel. A confined head's merge consent is answered on the dashboard or a terminal. On Codex and agy, which have no `AskUserQuestion` result hook,
the owner answers on the dashboard or a terminal.

**The same-user limit (owner answer Q3 (a), decision 56).** The channel checks raise the bar from typing a flag to a
deliberate forge; they are not a security boundary against a process of the same OS user. Two forge routes remain
open on purpose: such a process can pipe a made-up `PostToolUse` payload into the hook, and it can call the dashboard
with the gateway token it can read from disk. A detached terminal with no agent ancestor also passes the owner check.
What stops silent abuse is the record: every grant carries its channel (the answer's `via`), its writer (`src`) and
its machine (`origin`); a policy grant carries the `human-gate.auto` envelope's `src` and `origin`.

## 8. Require, merge consent and the guarded steps

`require(subject)` folds the door's stream with the answers of its own asks and returns the covering grant, or
refuses by name:

| Refusal | When |
|---|---|
| `consent-subject-unknown` | a digest-bound subject (merge, Workflow step) carries no digest |
| `consent-stale` | a grant exists for the ref and kind, but for another digest |
| `grant-outside-frame` | a grant exists, but the subject writes or deletes a path outside its frame, needs a capability the frame lacks, or carries a higher risk class |
| `consent-missing` | no grant; names the pending `q-` id when the door asked and nobody has answered yet |

A change inside the approved frame does not ask again; a write outside the frame or in a higher class does. A
digest-bound subject is covered only by an equal digest.

`merge_consent(subject)` runs the whole merge procedure in the door: `decide` (an `auto` is recorded and runs; an
`auto` on an approved scope records its `approved-scope:<source>` reason, which the projection copies onto the policy
grant so `gate show` displays it), then
`require` for the same digest, then the caller's own call when it is the owner on a human channel (running the merge
is the consent; the door asks and answers at once), else one ask (or the ask already waiting for that digest) and the
refusal `merge-consent-missing` naming that `q-` id. The owner then answers on a terminal, the dashboard or the Claude
hook.

| Guarded step | Subject | Door call |
|---|---|---|
| Discovery advance out of the context gate (`src/intake/discovery.mjs`): the locked-context path and a clear verdict out of the exploring-phase step | `context`, `work:<id>#contextApprove`, writes = the item's footprint | `require` (removed in `471aa547aa`) |
| Materialize of a plan's children (`resolvePlan` in `src/intake/plan.mjs`), before any child is written | `plan`, `work:<id>#validateApprove`, writes = footprint plus each child's | `require`, then one `ask` and an `awaiting-human` park carrying `askId`; a `need-human` verdict always asks (removed in `471aa547aa`) |
| Workflow admission of a step guarded by `human-consent` (`src/workflow/case-admission.mjs` (retired; last at `3fda0e6433`)) and the drain that folds an approved round | `workflow-step`, `case:<run>#<step>`, the step digest | `require` through the `requireConsent` port |
| `fgos land` of a branch onto the trunk, at the start of every attempt before a candidate is built (the consent port of `packages/land/rust/src/land.rs`, wired in `apps/fgos/src/wiring/human_gate.rs`). A land onto another branch and a paths land are not asked | `merge`, `work:<branch>` (a character a ref segment does not take reads `-`), facts and digest of the branch's own real diff from its merge base with the trunk; the approved scope is the footprint of the running plan the branch serves, as its `plan.md` stood at the plan's claim base (`docs/platform/land/spec.md`) | `merge_consent` in process |

At the land merge consent is the only gate, and a path of the `iron-law` class asks as any other `high` path: the
Iron Law refusal is gone (D-ADR0096 (the Iron Law refusal leaves the land)). A policy answer the store cannot record
still lets the land through, with a warning, as a skill gate's does.

A grant recorded by a skill's `fgos gate check` (`auto`) or by a human answer covers the same subject at the guarded
step; the skill prose no longer asks the agent to obey anything. `merge next` reports a `merge-consent-missing` as
`{picked, blocked: 'merge-consent'}` and goes on to the next candidate. A pass-through verdict and the tiny/small skip
write no child and are not gated at materialize; the merge check on the real diff covers them.

**Work and Workflow callers.** `fgos answer <id> --approve` (retired before 468c61e7a6) grants each pending ask of the item through the door
(`gateGrantPendingOf`) and answers `granted: [q-...]`, or warns `no-pending-gate`; it no longer writes an `approved`
flag. `fgos move --approve` and `fgos gate-approve` are removed (`7c71fc5633`). `fgos workflow answer --approve` cites a grant that
already covers the step at the current digest, or grants (owner channels only); the round keeps `approved` as the
record of a grant and adds `grant` (the `q-` id); only the door's grant is the authority.

## 9. Stream and projection

- Store consumer `human-gate` (`packages/human-gate/contracts/human-gate-event-streams.v1.json`), project scope, no Node
  cache. The door is the only writer of its two types: `human-gate.asked {askId, subject, frame,
  approveOption, askedAt}` and `human-gate.auto {subject, frame, reasons, at}`. The question and its answer live once,
  in the owner-question store; the door never copies them.
- The projection is a pure fold of the stream and the answers of its own asks. The Store keeps the folded `subjects`
  rows (Store spec §9, D-ADR0105 (events in the Store are the truth)); there is no cache file. It holds, per subject (ref and kind), the pending asks, the grants and the declines. A human-answer grant shows no writer
  or origin (they are on the answer event in the questions store); a policy grant shows the envelope's `src` and
  `origin`.
- **Across machines.** A grant written on one machine is honoured by `require` on another once its events have
  arrived, over the link or by `fgos events sync` (D-ADR0105 (events in the Store are the truth)); until then `require` names the pending `q-` id.
- **Display.** `fgos show` (retired before 468c61e7a6) always carries `gate: {pending[{ref, askId}], granted[{ref, source, via?, askId?, at}]}`;
  `fgos list` (retired before 468c61e7a6) adds it only to items with gate state. A door that cannot answer (no host, no repository) leaves the field
  out. The dashboard's task detail (pending q- ids open S04) and S04 read the same state; the scorecard counts, per
  item, gate answers on a human channel from the questions record source (attr `fgos.question.human_channel`).
- Measured (phase 3, machine under load): `require` over 1000 events had a p95 of about 98 ms; a cache is a later
  item, not built.

## 10. Refusals, config and doctor

- Refusals: `packages/human-gate/contracts/refusals.v1.json`, each with an exit category of
  `packages/host-runtime/contracts/exit-codes.v1.json`: `consent-missing`, `consent-stale`,
  `consent-subject-unknown`, `grant-outside-frame`, `merge-consent-missing`, `ask-pending`,
  `approve-option-missing`, `subject-invalid`, `agent-channel-cannot-grant`, and, passed through,
  `answer-not-owner`, `question-already-answered`, `question-not-open` (questions) and the Store's
  `store-unsupported-platform`, `store-no-repository`, `store-lock-timeout`,
  `store-integrity`, `store-io`. The host adds `work-item-unknown` for a `work:` ref the work-item record lacks.
- Config keys: `gateBypass.level` (section 3) and `riskPaths.classes` (section 6), both through the config door
  (standard, schema, bundle). An older release reading `riskPaths` warns `config-unknown-key`; it does not refuse.
- Doctor coverage: none new. The `AskUserQuestion` hook row is a row of the agent hook table
  (`packages/distribution/rust/src/agent_hooks.rs`), judged by the existing hook-wired rows.

## 11. A gated Workflow outside a repository

**Option A, confirmed by the owner (q-dwutzjmlz6, 2026-12-15).** Owner decision 2026-10-18 (Git plan Q1, `docs/platform/git/spec.md` section 18 item 8) lets a read-only
Workflow run in a directory that is not a repository. The door's stream and the questions store both need a
repository, and no store outside a repository exists (the Store refuses one with `store-no-repository`
and adds no second storage form), so a gate there could never be approved.

**Behaviour.** `workflow start` outside a repository refuses a Workflow whose definition can stop at a human gate (a
step with `gate.kind: human`, or a guide row guarded `human-consent`) before any run exists, with code
`store-no-repository` and a message that says to run `git init` (`src/workflow/case-start.mjs` (retired; last at `3fda0e6433`)). A read-only
Workflow with no human gate still runs there. Proof: `test/git/e2e-consumer-noncoding.test.mjs`, "outside a repository
a gated Workflow is refused at start, naming git init, and a gate-less read-only one completes". No fallback store was
built: an unguarded consent outside a repository would be a second consent source.

| Option | What it does | Cost |
|---|---|---|
| A (built, default) | refuse a Workflow that has a gate at `workflow start` outside a repository, naming the fix (`git init`) | narrows the 2026-10-18 decision to ungated Workflows |
| B | a per-machine consent store outside a repository | a new storage mechanism the Store spec rules out; a second consent source |
| C | create a repository for the run | contradicts "nothing creates one" of the same decision |

## 12. Lịch sử quyết định

- **2026-12-23 — the context gate is removed.** `fgos gate check --gate contextApprove` and its `--artifact` input are
  gone, and no new subject of kind `context` is accepted. Its guarded step left with the Node discovery path
  (`471aa547aa`), so nothing enforced a grant of it. Recorded grants are not rewritten and still read. `validateApprove`
  is unchanged.

- **2026-10-30 — owner decision 55** (`plans/261021-1118-harden-low-layers-bottom-up/plan.md` item 55, «1a, 2a, 3a,
  4a»): human gates in two levels: one Rust gate door decides and enforces at the guarded step, Work only shows; a
  human answer counts only from a channel the agent cannot forge by a flag (the hook on the real `AskUserQuestion`
  result, the dashboard, the CLI from a non-agent session); risk from facts of the action, never keywords; the keyword
  list leaves every gate, the Iron Law included, by superseding
  RUL35 (one shared heavy-keyword list for intake and the Iron Law). HARDEN's own challenge adjusted the shape in five points (shape report
  `plans/reports/brainstorm-261029-1743-harden-gate-two-levels-shape.md`): one log with two roles, not two stores; gate
  events on the Event Store so approvals cross machines and outlive agents; a grant bound to an approved frame (scope,
  budget, risk class) rather than a byte digest, except at merge; the hook is one channel of three, and a plain-chat
  answer is not a grant; the merge-time check on the real diff stays mandatory and may ask late.
- **2026-10-30 — owner decision 56** («1a 2a 3a 4a»): Q1 (a) the legacy `.fgos/gate-bypass.json` fallback is deleted;
  Q2 (a) the heavy word list moves into `src/intake/classify.mjs` as a size hint that blocks nothing and (removed in `471aa547aa`)
  src/intake/risk-keywords.mjs is deleted (`29b49ae11f`); Q3 (a) the same-OS-user limit is accepted, every grant records its channel
  and session, and this spec states the limit (section 7); Q4 (a) a small generic `riskPaths` set ships in the bundled
  standard. As built, the merge check asks on deletions, reach outside the worktree and `high` classes; size does not
  ask at merge (section 5).
- **2026-12-14 — the plan was revised and built at once** (`reports/validate-redteam-261214.md` of the plan): the door
  asks through the questions door instead of keeping its own question record, dashboard route or channel check; MCP is
  told apart from the dashboard by an environment marker set by the MCP adapter, because both share one process and
  token; the Workflow round keeps `approved` as the record and adds `grant`, so the ledger format does not change and
  admission decides from the door; the merge digest is the patch-id against the merge base, not the tree id, so a
  clean rebase does not ask again; Node calls the door before the Work state lock.
- **2026-12-14 — q-3fdusgenyz**, owner answer (a) «G-a»: approve declaring the `human-gate` component. Declared after
  phase 3. The first layout failed the authority check (the domain crate read config and Git); option A moved the level
  reader to the host adapter `gate_level.rs`, and the crate dropped `fgos-config` and `fgos-git`.
- **2026-12-14 — `riskPaths.classes` is a map keyed by class name**, not a list, because a config list does not merge
  across levels and a project's rows would silently drop the bundled ones. `decide` gained the verdict `deny` for facts
  that cannot be read.
- **2026-12-15 — D-ADR0091 (keywords leave every gate; risk from facts)** supersedes
  RUL35 (one shared heavy-keyword list for intake and the Iron Law). The narrative is in
  `docs/platform/runner/decisions/h-36d872fbb0e5.md`; the rule text in
  `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md`.
- **2026-12-15 — merge policy.** A merge asks only when the facts of its real diff are `high`; consent lives in the
  door (`merge_consent`), so moving merge consent into `fgos land` later (q-wvjqtaxbze) is one Rust call, no logic to
  port.
- **2026-12-15 — merge consent and the Iron Law at `fgos land`** (owner answer q-wvjqtaxbze, option a). The land door
  asks `merge_consent` in process for a branch landing on the trunk, and the Iron Law verdict has its native owner
  (`risk::iron_law`); nothing was there before, the land checked neither. The subject keeps the `work:` ref form with
  the branch name, so the subject and question contracts did not change; a grant is bound to the diff's digest, so
  two branch names that read the same never share one. The Iron Law's acknowledge and `warn` records of the Work
  decision log are not ported: the land says both on stderr.
- **2026-12-18 — one verb answers a question; `gate grant` keeps only the subject form** (p-pdnsgsjkl7, plan
  `261218-1049-questions-gate-answer-boundary`). `fgos gate grant --ask <q-id>` answered a gate ask exactly as
  `fgos questions answer <q-id>` does (the same owner check, the same `questions.answered` record), so owners read two
  verbs for one act; it is removed with `ask-unknown`, and every ask and refusal text prints
  `fgos questions answer <q-id> --option "<approving label>"`. `--source` on `grant` had no caller (the dashboard
  answers through the questions door) and goes with `source-not-allowed`. `grant --subject` stays: it is the one way
  to approve a subject with no ask yet, and `fgos workflow answer --approve` grants through it in process. The
  boundary sentence and verb table of section 1 stand word for word in the questions spec.
- **2026-12-18 — merge consent asks only about what the admitted plan did not show** (row p-i3g5mef3w7, plan
  `261218-1049-merge-consent-plan-footprint`, owner answer q-jzlvzktpfh option A). 20 of 80 commits asked at the
  land, mostly for paths their plan had listed. The approved scope is the plan's footprint in its `plan.md` at the
  claim base, without widens: a widen recorded after admission is the lead's own judgment and was never shown, so a
  widened high path still asks; the effective footprint of `supervisor footprint` was rejected because a lead could
  widen and then be granted on its widen. A high class counts as shown only when an entry names it, and a write
  must lie inside the entry that names its class; wide globs and `**`-led classes name nothing, which only ever asks
  more. The land resolves the plan from the branch name, never from a flag: a gate must not open for a typed flag
  (section 1). A branch name can be chosen by anyone, so a branch named after another running plan is granted inside
  that plan's admitted footprint; the record names plan and base, and this is the same-user limit of section 7.
  The Iron Law stays its own refusal before consent: it is the caller's statement that a failing test came first, not
  an approval, and folding it into the plan grant would turn a test-first proof into an approval nobody gave; the
  bare `--acknowledge-iron-law` assertion is row p-mi3rofswm7. The door names no plan: it takes an approved scope
  (globs plus a source text); the host's land wiring is its first and only supplier.
- **2026-12-18 — D-ADR0096 (the Iron Law refusal leaves the land)** (owner answer A on q-wb6tznw64v). The land no
  longer refuses `iron-law-unacknowledged` and its acknowledge flag is gone: nothing checked that a failing test came
  first, so a flag the caller typed for itself was the only way through (19 of 204 lands met it, 17 with a test of the
  same crate; `plans/261218-1217-iron-law-refusal-from-facts/reports/measure-261218-1217-iron-law-before.md`).
  `risk::iron_law` and the `iron_law` fields of `Risk`, `Match` and `PathClass` are deleted; the `iron-law` class
  stays `high`, so merge consent still asks on it. `ironLaw` and `riskPaths.classes.*.ironLaw` are retired config
  keys. Failing-test-first stays doctrine in the implement skill. The narrative is in
  `docs/platform/runner/decisions/h-36d872fbb0e5.md`.
