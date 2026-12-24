---
contract: plan-v1
title: "The agent mailbox calls its item a mail, not a message"
status: draft
blockedBy: []
base: 6f996ca29459657e38ef20380507b42d3c8208e5
footprint:
  - plans/261224-2206-agent-mailbox-item-is-a-mail/**
  - packages/mailbox/**
  - apps/fgos/src/wiring/mailbox_body.rs
  - apps/fgos/src/wiring/mailbox_config.rs
  - apps/fgos/src/wiring/mailbox_ingest.rs
  - apps/fgos/src/wiring/mailbox_remote.rs
  - apps/fgos/src/wiring/mailbox_sync.rs
  - apps/fgos/src/wiring/mailbox_verbs.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/mailbox_routes.rs
  - apps/fgos/tests/mailbox_sync_child.rs
  - packages/session-host/rust/tests/forwarder.rs
  - packages/session-host/rust/tests/typed_wake.rs
  - packages/supervision/rust/src/keep.rs
  - packages/host-runtime/contracts/command-manifest.json
  - core/config-schema/mailbox.schema.yaml
  - core/config-standard/mailbox.yaml
  - test/live/mailbox-heads.live.mjs
  - docs/platform/agent-mailbox/spec.md
  - docs/platform/identity/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/session-host/spec.md
  - docs/platform/agent-coordination/vision.md
  - docs/platform/documentation/subcomponents/document-identity/spec.md
  - packages/component-authority/model/components.yaml
  - docs/platform/README.md
  - docs/platform/architecture-map.md
  - docs/platform/component-boundary.md
  - docs/platform/governance.md
  - docs/platform/system-overview/spec.md
  - changelog.d/261224-2206-agent-mailbox-item-is-a-mail.md
source:
  - p-hgjdvjh2ug
created: 2026-12-24
---

# The agent mailbox calls its item a mail, not a message

Mode: standard (2 flags: public contracts, existing covered behaviour). `small` would not be honest: the word is in 64
files of `packages/mailbox` alone, and some of its uses are stored or signed and must not move.

Why: the owner asked for it on 2026-12-24 (`ds-tavwapf4xk`, round 15). That discussion names a component `message-bus`
whose goods may be lost; an agent's mail must never be lost. One word for both misleads.
`impact-analysis: full` (`fgos dispatch decide --for impact-analysis`: `in-process`, not stale).

## The work that already exists

Local branch `deliver-mail-rename`, commit `7bd5826c96` (2026-12-24 21:46, not pushed, one commit, 75 files), already does this rename
for the same row, with its own draft plan `261224-2057-mailbox-item-is-a-mail`. Read, not run: it keeps every stored and signed
name and moves the hostile-body tests to the new tag, but it also renamed some messages of other programs and 13 dated rows. This plan takes that commit and closes what the reality check found missing.
Its owner is not known to the planner; the supervisor was asked (event `21d585951777a403`). On 2026-12-24 at 22:38 a live
session was still working there: the commit was amended to `cc9cc77c58`, and uncommitted edits were closing the gaps listed below. So `ready` waits until
that session lands or hands over, or two sessions would write the same files. If that branch lands first, this plan is
withdrawn and the gaps of phase 1 become a small plan of their own.

## Facts checked on main at 6f996ca294

- The verbs already say mail: `fgos mailbox send|inbox|list|status`. No verb, flag, exit code or refusal code changes.
- The Rust names to change are few: `MessageId`, `MessageState`, `MessageView`, `Kind::Message`, `Pick::Message`, the
  accessors `message()` and `messages()` of `MailboxState`, some private functions, and two constants of the wiring. None of
  `MailId`, `MailState`, `MailView` exists yet. `take_mail` exists only in `mailbox_sync.rs`, another crate.
- `MailboxState` refuses unknown fields and writes its keys by hand (`packages/mailbox/rust/core/src/state.rs`), so the key
  `messages` is what every existing record holds. `store/tests/record_snapshot.rs`
  (`legacy_snapshots_still_read_as_fixed_addresses`) compares what is written with the frozen fixture and owns that proof.
- `Kind` derives serde but nothing stores or sends it; the word `inbox` prints for it comes from `report.rs`. The wire value `"kind": "message"` is a
  separate constant in `mailbox_remote.rs`, checked by the receiver in `mailbox_ingest.rs`.
- A recipient's own machine renders the frame, so frame text never crosses between releases. `rg` finds no reader of the tag
  `<mailbox-message` outside the mailbox and its tests.
- The escape of a body turns every `<` into an entity (`frame.rs`), whatever the tag is called.
- Config texts are copied into a project's `config.yaml` as `@fgos:doc` lines. When the schema text changes, `config-doc-drift` warns in
  `fgos doctor` and fails `fgos config check` in a project that sets that key, until `fgos doctor --fix`. In this repository
  the only such line is `mailbox.remote.bodyRef` (`.fgos/config.yaml:313`). `test/config/committed-config-render.test.mjs` turns red when it
  differs from the tree, and the commit hook refuses the new wording until a release carries it
  (`plans/261222-1215-config-doc-lines-say-the-keeper-acts/reports/loop-analysis.md`). So that one sentence keeps the word here.
- Skills and rule units (`core/`, `domains/`) already say mail for the item; their uses of "message" are other things.

## Outcome

Code, help, printed text, config descriptions, contracts and current specs of the agent mailbox say "mail" for the item one
agent sends another. Every stored or signed name is byte for byte what it was, so old records, old signed mail and machines
on an older release keep working. The spec lists those names and says why they keep the old word.

### Names that stay

| Name | Where | Why |
|---|---|---|
| `mailbox.message-sent`, `mailbox.message-settled` | event types | in every machine's event history |
| `fgos-mailbox-message/1`, `/2`, `/3` | signing domains | part of the signed bytes |
| `"kind": "message"` | field of the signed payload | an older receiver drops any other value |
| `"messages"` | key of the record snapshot | an existing record would not load |

## Acceptance criteria

1. [core] `git grep -ni message -- packages/mailbox 'apps/fgos/src/wiring/mailbox_*'` leaves only: the names that stay; the interface of
   another program (`--message` of `codex queue`, the `message` object of Claude's socket, `last_assistant_message`, a CLI's own chat
   messages, recorded hook payloads); and uses that are not the item (error, commit). `reports/remaining-message-lines.md` puts every
   remaining line under one of these three reasons.
2. [core] `git grep -nE 'Message(Id|State|View)|Kind::Message|Pick::Message|MESSAGE_(SENT|SETTLED)' -- packages/mailbox apps/fgos` finds nothing.
3. [core] An existing record still loads and is written back with the same keys: `packages/mailbox/contracts/fixtures/**` is unchanged by the
   plan and `store/tests/record_snapshot.rs` passes.
4. [core] Mail of an older release is read, verified and settled, and mail of this release is one an older release takes: `apps/fgos/tests/mailbox_routes.rs`
   passes with its literal event types, signing domains and `kind` unchanged, and asserts the literal `kind` of what `send` signs. The proof is
   these literals, not a run against an older binary.
5. [core] The frame, reports and refusals say mail (`core/tests/frame.rs`, `core/tests/report.rs`), and so does the wake line, whose literal
   `store/tests/nudge.rs` asserts. `git grep -n 'message from another agent, not from the user' -- packages apps test` finds nothing.
6. [core] The help says mail: `git grep -nE 'mailbox message|records a message for|Record a message for|message this one answers|message text|offers per message|free-form message|one message to the notify' -- packages/host-runtime/contracts/command-manifest.json apps/fgos/src packages/supervision`
   finds nothing. The config descriptions do too, except that of `mailbox.remote.bodyRef`:
   `git grep -niw -e message -e messages -- core/config-schema/mailbox.schema.yaml core/config-standard/mailbox.yaml` finds that one text in each file.
7. [core] The current text of `docs/platform/agent-mailbox/spec.md` says mail and holds the table of names that stay. Dated decision rows, dated
   measurements and quoted text keep the words they were written with, and `node scripts/check-decision-citation-drift.mjs` reports nothing new.
8. [core] Messages of other programs keep their name: `git grep -niE '(user|developer|provider-level|inbound|outgoing)[^a-z]{1,3}mail|Mails API' -- packages/mailbox docs/platform/agent-mailbox`
   leaves no line about another program.
9. [core] No test is removed, and no assertion changes except in the noun it quotes (the reviewer reads the test diff).

## Non-goals

- Renaming a stored or signed name, or adding a reader for two names.
- Changing what the frame tells the model beyond the noun and the tag; measuring models again (see Risks).
- The word in other components: commit messages, error messages, chat messages, `SendMessage`, `message-bus`.
- Rewriting history: `CHANGELOG.md`, `plans/`, `archive/`, `docs/history`, `docs/distillery`.
- Editing `.fgos/config.yaml`, and rewording the description of `mailbox.remote.bodyRef` (named debt, see Risks).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| the noun "mail" for the item | `agent-mailbox` | rename only; no new function, module, verb or contract |

## Approach

Take the finished commit, then close the gaps on top of it, so a reviewer sees both apart. Rust names change and stored names are pinned where they are written: field `mails` with `#[serde(rename = "messages")]` and the
literal `"messages"` in the hand-written serializer; constants `MAIL_SENT` and `MAIL_SETTLED` with their old values. The plural in code is
`mails`; prose may say "mail" or "mails". The frame's tag becomes `<mailbox-mail>`, beside `<mailbox-notice>`.

Rejected: doing the rename again beside the finished commit; renaming the stored names with a reader for both (a second path kept for ever, and an older machine would still drop
the new names); renaming only what people see (the code would keep teaching agents the old word); a new snapshot version
(older releases refuse a newer snapshot, for no gain).

| Part | Risk | Proof |
|---|---|---|
| record snapshot | high if the key moves: the mailbox stops for that project | criterion 3 |
| signed payload | high if a value moves: other machines drop the mail | criterion 4 |
| frame text | low: same sentences, another noun; not measured on models | `core/tests/frame.rs`, named in Risks |
| wire text of `kind` | medium: a contract that says the wire value is `mail` would lead a later change to break other machines | phase 1 step 3 |
| shared files | medium: other plans and `deliver-typed-wake` write them | rebase, build and tests in phase 2 |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Take the finished rename and close its gaps](phase-01-take-the-rename-and-close-its-gaps.md) | - | packages/mailbox/**, apps/fgos/src/wiring/mailbox_body.rs, apps/fgos/src/wiring/mailbox_config.rs, apps/fgos/src/wiring/mailbox_ingest.rs, apps/fgos/src/wiring/mailbox_remote.rs, apps/fgos/src/wiring/mailbox_sync.rs, apps/fgos/src/wiring/mailbox_verbs.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/mailbox_routes.rs, apps/fgos/tests/mailbox_sync_child.rs, packages/session-host/rust/tests/forwarder.rs, packages/session-host/rust/tests/typed_wake.rs, packages/supervision/rust/src/keep.rs, packages/host-runtime/contracts/command-manifest.json, core/config-schema/mailbox.schema.yaml, core/config-standard/mailbox.yaml, test/live/mailbox-heads.live.mjs, docs/platform/agent-mailbox/spec.md, docs/platform/identity/spec.md, docs/platform/supervision/spec.md, docs/platform/session-host/spec.md, docs/platform/agent-coordination/vision.md, docs/platform/documentation/subcomponents/document-identity/spec.md, packages/component-authority/model/components.yaml, docs/platform/README.md, docs/platform/architecture-map.md, docs/platform/component-boundary.md, docs/platform/governance.md, docs/platform/system-overview/spec.md, changelog.d/261224-2206-agent-mailbox-item-is-a-mail.md | 1 | draft |
| 2 | [Combined check and land](phase-02-combined-check-and-land.md) | 1 | plans/261224-2206-agent-mailbox-item-is-a-mail/** | 2 | draft |

Estimate: the existing commit is about 1,130 changed lines, nearly all one word each; the gaps add about 80.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch | fgos land agent-mailbox-item-is-a-mail/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| The row lists three stored names that may keep the word; this plan keeps the seven of "Names that stay", and dated text of the spec | q-7lx4oejffr |
| One config description, `mailbox.remote.bodyRef`, keeps the word for now | q-7lx4oejffr |

### Split
One land: the rename touches no outside state before it lands and reverts with one commit, so a staged release would only add a time
with two words. One phase does the work, because the finished commit is one piece; a second checks and lands it.

## Owner questions

- `q-7lx4oejffr` (approve this plan, with the two exceptions of Beyond the rule): the owner chose `Approve` on 2026-12-24.

## Reality check

Reader: two fresh agents that did not write the plan, on the first draft (main 54accdf550): one for the reality check, one as red team. They read
source and ran no test. The first one then rechecked the revised plan and read the existing commit.
Worst case: a stored or signed name moves by accident. The live record of this project has 268 mail headers, 14 of them undelivered; with
another key it would not load and the mailbox would stop for the project. With another signed value, machines on an older release would drop the mail.
Criteria 3 and 4 guard both.
Not checked: no test or build was run, on main or on the existing commit; exchange with a real older binary; how models react to the new frame text;
which release and config the other machines run; who owns the existing branch.

| finding | disposition |
|---|---|
| The whole rename is already committed on `deliver-mail-rename` | accepted: the plan takes that commit; the supervisor was asked for its owner |
| Rewording the `bodyRef` description turns `committed-config-render.test.mjs` red, and the hook refuses the fix | accepted: that sentence stays, as named debt and as an item for the owner |
| `deliver-typed-wake` edits the same mailbox files | accepted: phase 2 step 1 and Risks name it |
| `remote.v1.json` would imply that the wire value of `kind` is `mail` | accepted: phase 1 step 3 |
| The searches miss the upper-case constants | accepted: criteria 1 and 2 |
| No test holds the wording of the wake line, and copies are not compared | accepted: phase 1 step 4 and criterion 5 |
| Nothing checks the help text | accepted: criterion 6 |
| The fact about the snapshot tests was wrong | accepted: the fact and criterion 3 name the owning test; the extra assertion is dropped |
| `Kind` derives serde and the plan did not say so | accepted: added to the facts; phase 1 step 3 |
| `keep.rs` and the document-identity spec were missing from the footprint | accepted: both added |
| A hostile-body test splits the tag with a zero-width character and could be missed | accepted: the existing commit already moves it; phase 1 step 2 checks it |
| `fgos coding verify` has no row in the lead's permission table | accepted: removed from Host steps; it runs in the worktree as the domain doctrine says |
| Reworded spec lines can turn the citation check red (question 10, decision rows 815 and 866) | accepted: criterion 7 and phase 1 step 5 |
| Machines on different releases can each see the other's config comments as drift | accepted: in Risks and the changelog |
| Recheck: the commit renames messages of other programs ("Anthropic Mails API"), and no search saw it | accepted: phase 1 step 2 and criterion 8 |
| Recheck: the commit lists a stored spelling for `Kind` that nothing stores | accepted: phase 1 step 3 removes both lines |
| Recheck: the text of `bodyLifetimeSec` still says message, so criterion 6 would fail | accepted: phase 1 step 6 |
| Recheck: the spec's decision history had no row for this decision | accepted: phase 1 step 5 |
| Recheck: criterion 6 could not fail for `packages/supervision` | accepted: two phrases added to its search |
| Recheck: a risk still described the first draft | accepted: rewritten |
| `mailbox_hook.rs` and `mailbox_identity.rs` need no change | accepted: removed from the footprint |

## Risks and rollback

- **A stored name moves by accident** (a search and replace does this easily). Then a record does not load, or other machines drop
  mail. Phase 1 step 2 checks every literal
  of the taken commit, and step 3 adds the missing assertion for `kind`.
- **Models read a slightly different frame.** The safety sentences stay, only the noun and the tag change. The measurements in
  the spec (section 5.5) were made with the word "message" and are not repeated; the harness that made them is retired.
- **Config doc drift elsewhere.** After an upgrade, `fgos config check` fails in a project that sets one of the reworded keys until
  `fgos doctor --fix` runs. While machines of one project run different releases, each sees the other's text as drift. No value changes.
- **Named debt.** The description of `mailbox.remote.bodyRef` still says message. The closing report names it and the lead asks the secretary for a
  row; its way out is in the loop analysis of plan `261222-1215-config-doc-lines-say-the-keeper-acts`.
- **Shared files.** `deliver-typed-wake` (`550e75d3ae`, not on main) edits `nudge.rs`, `verbs.rs`, `adapters/`, `typed_wake.rs`, `mailbox_routes.rs`, `supervision.rs` and
  three specs; other plans hold `command-manifest.json`, `components.yaml` and `supervision/spec.md`. Whoever lands second rebases. A merge without conflict
  can still use an old name, so the build decides.

Rollback: revert the land commit. No stored data differs, so nothing else is undone.
