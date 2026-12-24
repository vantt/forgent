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
  - apps/fgos/src/wiring/mailbox_hook.rs
  - apps/fgos/src/wiring/mailbox_identity.rs
  - apps/fgos/src/wiring/mailbox_ingest.rs
  - apps/fgos/src/wiring/mailbox_remote.rs
  - apps/fgos/src/wiring/mailbox_sync.rs
  - apps/fgos/src/wiring/mailbox_verbs.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/mailbox_routes.rs
  - apps/fgos/tests/mailbox_sync_child.rs
  - packages/session-host/rust/tests/forwarder.rs
  - packages/session-host/rust/tests/typed_wake.rs
  - packages/host-runtime/contracts/command-manifest.json
  - core/config-schema/mailbox.schema.yaml
  - core/config-standard/mailbox.yaml
  - test/live/mailbox-heads.live.mjs
  - docs/platform/agent-mailbox/spec.md
  - docs/platform/identity/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/session-host/spec.md
  - docs/platform/agent-coordination/vision.md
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

## Facts checked on main at 6f996ca294

- The verbs already say mail: `fgos mailbox send|inbox|list|status`. No verb, flag, exit code or refusal code changes.
- The Rust names to change are few: `MessageId`, `MessageState`, `MessageView`, `Kind::Message`, `Pick::Message`, the
  accessors `message()` and `messages()` of `MailboxState`, some private functions, and two constants of the wiring. None of
  `MailId`, `MailState`, `MailView` exists yet. `take_mail` exists only in `mailbox_sync.rs`, another crate.
- `MailboxState` refuses unknown fields and writes its keys by hand (`packages/mailbox/rust/core/src/state.rs`), so the key
  `messages` is what every existing record holds. The round-trip tests of `core/tests/snapshot.rs` write and read with the same
  code, so none of them notices a changed key on the write side.
- `Kind` is not in the snapshot; the word `inbox` prints for it comes from `report.rs`. The wire value `"kind": "message"` is a
  separate constant in `mailbox_remote.rs`, checked by the receiver in `mailbox_ingest.rs`.
- A recipient's own machine renders the frame, so frame text never crosses between releases. `rg` finds no reader of the tag
  `<mailbox-message` outside the mailbox and its tests.
- The escape of a body turns every `<` into an entity (`frame.rs`), whatever the tag is called.
- Config texts are copied into a project's `config.yaml` as `@fgos:doc` lines. When the schema text changes,
  `config-doc-drift` warns in `fgos doctor` and fails `fgos config check` until `fgos doctor --fix` or
  `fgos config refresh-docs`. Earlier changes of these texts behaved the same way.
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

1. [core] In `packages/mailbox` and `apps/fgos/src/wiring/mailbox_*`, `git grep -niw -e message -e messages` and
   `git grep -n -e '[Mm]essage'` leave only: the names that stay; the interface of another program (`--message` of
   `codex queue`, the `message` object of Claude's socket, `last_assistant_message`, a CLI's own chat messages, recorded hook
   payloads); and uses that are not the item (error, commit). `reports/remaining-message-lines.md` lists every
   remaining line under one of these three reasons.
2. [core] No Rust identifier names the item a message: `git grep -nE 'Message(Id|State|View)|Kind::Message|Pick::Message' -- packages/mailbox apps/fgos`
   finds nothing.
3. [core] An existing record still loads and is written back with the same keys: `packages/mailbox/contracts/fixtures/record/snapshot.v1.json`
   is unchanged by the plan, its tests pass, and `core/tests/snapshot.rs` asserts the literal key `messages` in what is written.
4. [core] Mail of an older release is read, verified and settled, and mail of this release is one an older release takes:
   `apps/fgos/tests/mailbox_routes.rs` passes with its literal event types, signing domains and `kind` unchanged, and asserts
   the literal `kind` of what `send` signs.
5. [core] `fgos mailbox --help`, the frame, the reports, the refusals, the wake line and the config descriptions say mail
   (`core/tests/frame.rs`, `core/tests/report.rs`, `store/tests/nudge.rs`, criterion 1 for the contracts, and
   `git grep -n -i message -- core/config-schema/mailbox.schema.yaml core/config-standard/mailbox.yaml`, which finds nothing).
6. [core] The current text of `docs/platform/agent-mailbox/spec.md` says mail and holds the table of names that stay. Dated decision
   rows, dated measurements and quoted text keep the words they were written with.
7. [core] No test is removed, and no assertion changes except in the noun it quotes (the reviewer reads the test diff).

## Non-goals

- Renaming a stored or signed name, or adding a reader for two names.
- Changing what the frame tells the model beyond the noun and the tag; measuring models again (see Risks).
- The word in other components: commit messages, error messages, chat messages, `SendMessage`, `message-bus`.
- Rewriting history: `CHANGELOG.md`, `plans/`, `archive/`, `docs/history`, `docs/distillery`.
- Editing `.fgos/config.yaml` here: its doc line is refreshed by the new release's doctor, as in any project.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| the noun "mail" for the item | `agent-mailbox` | rename only; no new function, module, verb or contract |

## Approach

Rust names change and stored names are pinned where they are written: field `mails` with `#[serde(rename = "messages")]` and the
literal `"messages"` in the hand-written serializer; constants `MAIL_SENT` and `MAIL_SETTLED` with their old values. The plural in code is
`mails`; prose may say "mail" or "mails". The frame's tag becomes `<mailbox-mail>`, beside `<mailbox-notice>`.

Rejected: renaming the stored names with a reader for both (a second path kept for ever, and an older machine would still drop
the new names); renaming only what people see (the code would keep teaching agents the old word); a new snapshot version
(older releases refuse a newer snapshot, for no gain).

| Part | Risk | Proof |
|---|---|---|
| record snapshot | high if the key moves: the mailbox stops for that project | criterion 3 |
| signed payload | high if a value moves: other machines drop the mail | criterion 4 |
| frame text | low: same sentences, another noun; not measured on models | `core/tests/frame.rs`, named in Risks |
| shared files (`command-manifest.json`, `supervision.rs`) | medium: other plans write them | small edits, rebase before land |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Code, contracts and printed text](phase-01-code-contracts-and-text.md) | - | packages/mailbox/**, apps/fgos/src/wiring/mailbox_body.rs, apps/fgos/src/wiring/mailbox_config.rs, apps/fgos/src/wiring/mailbox_hook.rs, apps/fgos/src/wiring/mailbox_identity.rs, apps/fgos/src/wiring/mailbox_ingest.rs, apps/fgos/src/wiring/mailbox_remote.rs, apps/fgos/src/wiring/mailbox_sync.rs, apps/fgos/src/wiring/mailbox_verbs.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/mailbox_routes.rs, apps/fgos/tests/mailbox_sync_child.rs, packages/session-host/rust/tests/forwarder.rs, packages/session-host/rust/tests/typed_wake.rs, packages/host-runtime/contracts/command-manifest.json, core/config-schema/mailbox.schema.yaml, core/config-standard/mailbox.yaml, test/live/mailbox-heads.live.mjs | 1 | draft |
| 2 | [Specs, component model and changelog](phase-02-specs-and-model.md) | - | docs/platform/agent-mailbox/spec.md, docs/platform/identity/spec.md, docs/platform/supervision/spec.md, docs/platform/session-host/spec.md, docs/platform/agent-coordination/vision.md, packages/component-authority/model/components.yaml, docs/platform/README.md, docs/platform/architecture-map.md, docs/platform/component-boundary.md, docs/platform/governance.md, docs/platform/system-overview/spec.md, changelog.d/261224-2206-agent-mailbox-item-is-a-mail.md | 1 | draft |
| 3 | [Combined check and land](phase-03-combined-check-and-land.md) | 1, 2 | plans/261224-2206-agent-mailbox-item-is-a-mail/** | 2 | draft |

Estimate: about 750 changed lines, nearly all one word each; no net growth.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| verify the combined tree | fgos coding verify --base main | lead |
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch | fgos land agent-mailbox-item-is-a-mail/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| The row lists three stored names that may keep the word; this plan keeps the seven of "Names that stay", and dated text of the spec | pending: the approval question |

### Split
One land: the rename touches no outside state before it lands and reverts with one commit, so a staged release would only add
a time with two words. Two phases run at once because code and documents share no file.

## Owner questions

The approval question of this plan; its id is written here once it is answered.

## Reality check

Reader: pending.
Worst case: pending.
Not checked: pending.

None.

## Risks and rollback

- **A stored name moves by accident** (a search and replace does this easily). Then a record does not load, or other machines drop
  mail. Phase 1 pins the literals in tests before any rename.
- **Models read a slightly different frame.** The safety sentences stay, only the noun and the tag change. The measurements in
  the spec (section 5.5) were made with the word "message" and are not repeated; the harness that made them is retired.
- **Config doc drift.** After an upgrade, `fgos config check` fails in a project that sets one of the reworded keys until
  `fgos doctor --fix` runs. No value changes.
- **Shared files.** `command-manifest.json` and `supervision.rs` are in the footprint of running plans: rebase before land.

Rollback: revert the land commit. No stored data differs, so nothing else is undone.
