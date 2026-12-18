---
contract: plan-v1
title: "One verb answers a question; gate grant keeps only the subject form"
status: draft
priority: P3
blockedBy: []
base: e1caac2c56157bbba54bf73510d6aa3a097b6c47
footprint:
  - plans/261218-1049-questions-gate-answer-boundary/**
  - docs/platform/questions/spec.md
  - docs/platform/human-gate/spec.md
  - docs/how-to/measure-a-real-case.md
  - packages/component-authority/model/components.yaml
  - packages/human-gate/rust/src/ops.rs
  - packages/human-gate/rust/tests/require.rs
  - packages/human-gate/rust/tests/cross_store.rs
  - test/rust-host/fixtures/store-declaration-vectors.json
  - packages/human-gate/contracts/refusals.v1.json
  - apps/fgos/src/wiring/human_gate.rs
  - apps/fgos/tests/human_gate_verb.rs
  - packages/host-runtime/contracts/command-routes.json
  - packages/host-runtime/contracts/command-manifest.json
  - core/skills/fgos-routing/SKILL.md
  - domains/coding/skills/fgos-coding-exploring/references/gate-mechanics.md
  - domains/coding/skills/fgos-coding-validating/references/gate-auto-approve-mechanics.md
  - changelog.d/261218-1049-gate-grant-subject-only.md
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - docs/platform/component-boundary.md
  - docs/platform/architecture-map.md
  - docs/platform/README.md
  - docs/platform/governance.md
  - docs/platform/system-overview/spec.md
  - packages/git/contracts/mutation-census.v1.json
source:
  - p-pdnsgsjkl7
created: 2026-12-18
---

# One verb answers a question; gate grant keeps only the subject form

## Outcome

An owner or an agent reads one boundary, stated the same way in both specs and both component rows:
**the questions door records every answer to a question, a gate's ask included; the human gate door never records an
answer, it only judges whether a recorded answer grants a gate, and grants a subject that has no question yet.**
Each spec carries the same table of which verb an owner and an agent use for which act.

`fgos gate grant --ask <q-id>` is removed. It answered a gate ask exactly as `fgos questions answer <q-id>` does
(the same owner check, the same record), so owners read two verbs for one act. Every caller moves to
`fgos questions answer <q-id> --option <approving label>` in the same change (L10). `fgos gate grant --subject` stays,
with its reason stated: it is the one way to approve a gate subject for which no question has been asked yet, and
`fgos workflow answer --approve` grants through it in process (`grant_of_approval`, `apps/fgos/src/wiring/workflow.rs`).
Its `--source` flag goes too: no caller passes it (the dashboard answers through `fgos questions answer --source
gateway:<caller>`, `apps/fgos-gateway`), so `source-not-allowed` retires with it.

## Facts this plan rests on

| Fact | Evidence |
|---|---|
| `grant --ask` looks up the door's ask, then calls the same owner answer the questions door records (`answer_as_owner`); `questions answer` on the same q- id writes the same `questions.answered` event and the gate fold grants from it. | `packages/human-gate/rust/src/ops.rs`, `Door::grant`; `docs/platform/human-gate/spec.md` section 7, "CLI from a non-agent session" row |
| What `grant --ask` adds: it defaults to the approving option (the input's first option, which is not always letter A, since `questions` lists the recommended option first) and refuses a q- id the door did not ask (`ask-unknown`). Neither is needed once the refusal and ask messages print the exact `questions answer` command with the approving label. | `ops.rs` `approve_option`; `docs/platform/questions/spec.md` section 4, "The letters are one order" |
| The MCP refusal `agent-channel-cannot-grant` is not lost: MCP binds no answer at all, and `Door::grant` keeps the check for the subject form. | `apps/fgos-gateway/src/mcp.rs` (no bound function answers a question); `ops.rs` |
| Production callers of `grant --ask`: none in code. It is named in two refusal texts (`human_gate.rs` ask output, `ops.rs` merge-consent text), two skill references, the routing skill, the how-to, the command manifest and the human-gate spec. | `rg "gate grant"` over the tree, 2026-12-18 |
| `grant --subject` callers: `grant_subject` (in process, from `workflow answer --approve`) and the test helper `grantAsOwner` (`test/helpers/owner-and-agent-callers.mjs`, used by `test/git/e2e-consumer-noncoding.test.mjs`). Both stay unchanged. | `rg grant_subject`, `rg grantAsOwner` |
| Two more uses of the ask form, found at the refresh on `e1caac2c56`: `packages/human-gate/rust/tests/cross_store.rs` grants a synced ask with `GrantTarget::Ask` (the cross-machine proof; it moves to the subject form, which answers the same pending ask), and `test/rust-host/fixtures/store-declaration-vectors.json` declares `gate grant --ask q-1` as a store-writing argv (it moves to `grant --subject -`). Neither changes behaviour or needs an owner decision. | `rg GrantTarget packages`; `rg -- "--ask" test` |
| `--source` on `grant`: no caller in code or skills; only the verb test exercises its refusal. | `apps/fgos/tests/human_gate_verb.rs`; `rg "gate grant"` |
| The component rows `questions` and `human-gate` in `components.yaml` say only `mustNotOwn: workflow gates` and `mustNotOwn: the question record`; the four docs tables are rendered from them by `fgos coding authority render`. | `packages/component-authority/model/components.yaml`; `docs/platform/component-boundary.md` line 64 |

Prior art: `fgos answer <id> --approve` and `fgos gate-approve` were earlier answer paths beside the questions door; both
were removed (`7c71fc5633`, Work layer retirement), leaving `gate grant --ask` as the last duplicate. Nothing earlier
stated the boundary in one sentence.

Impact analysis: GitNexus is registered (`fgos dispatch decide --for impact-analysis`: in-process, not stale), but its
MCP tools were not loaded in the planning session; the blast radius above comes from `rg` over symbols and verb text.
The phase reruns impact on `Door::grant` and `GrantTarget` before editing.

## Choices

| Choice | Chosen | Rejected, and why |
|---|---|---|
| What happens to `gate grant` | keep `--subject`, remove `--ask` and `--source` | Keep both forms with a stated reason: leaves the two-verbs-for-one-act problem the row names. Remove `gate grant` entirely: loses the owner's one way to approve a subject with no ask (used by the e2e helper and the documented owner flow), and `grant_subject` stays in process anyway, so nothing gets simpler. |
| Where the boundary sentence lives | the same sentence in each spec's section 1 and in each component row's `owns`/`mustNotOwn`, seen from its side | A new shared doc: adds a file (RUL104). |
| Who decides | this planner, per the standing law `ready-plan-runs-unattended` ("everything else is decided by the agent and reported") and product priority 2. The row's note "decide with the owner before code" was written by an agent; a verb retirement is none of the beyond-the-rule triggers, the reverse path is one revert, and the owner-facing loss is one alias whose replacement every message prints. | Asking the owner: a question whose answer the analysis already settles (owner-communication, When to ask). |

## Acceptance criteria

1. [core] `docs/platform/questions/spec.md` section 1 and `docs/platform/human-gate/spec.md` section 1 each carry the
   boundary sentence of the Outcome word for word, and each carries the same "who uses which verb for which act" table
   (check: `diff` of the two tables, extracted between the markers the phase names, is empty).
2. [core] The component rows `questions` and `human-gate` in `packages/component-authority/model/components.yaml` state
   the boundary from each side (questions owns "every answer to a question, a gate's ask included", mustNotOwn "whether
   an answer grants a gate"; human-gate owns "whether a recorded answer grants a gate; granting a subject with no ask",
   mustNotOwn "recording an answer"), and `fgos coding authority render` leaves the rendered tables in step
   (`fgos coding authority check` passes).
3. [core] `fgos gate grant --ask q-x` and `fgos gate grant --subject s.json --source gateway:a` are refused as unknown
   flags by the host route (`packages/host-runtime/contracts/command-routes.json`), and
   `GrantTarget`, `ask-unknown` and `source-not-allowed` are gone from code and `packages/human-gate/contracts/refusals.v1.json`
   (check: `rg -n "GrantTarget|source-not-allowed|ask-unknown" apps packages` and
   `rg -n "gate grant --ask" apps packages core domains docs/how-to` print nothing; spec history entries and the
   changelog may name the removed form).
4. [core] The owner's approval of a gate ask through `fgos questions answer <q-id> --option <approving label>` grants it,
   proved in the test that owned the `grant --ask` case (`apps/fgos/tests/human_gate_verb.rs`, the grant scene), with an
   agent caller still refused `answer-not-owner`: `cargo test -p fgos --test human_gate_verb`.
5. [core] `grant --subject` behaves as before, owner and agent cases and the MCP refusal included:
   `cargo test -p fgos-human-gate` and `node scripts/run-tests.mjs test/git/e2e-consumer-noncoding.test.mjs`.
6. [core] Every refusal and ask text that named `gate grant --ask` names
   `fgos questions answer <q-id> --option <approving label>` with the real label (`human_gate.rs` ask output,
   `ops.rs` merge-consent text), covered by the existing assertions on those texts.
7. [core] The closing gate shows no new red against the branch point: `fgos release check --worktree <path>`.
8. [debt-ok] A changelog fragment `changelog.d/261218-1049-gate-grant-subject-only.md` says `gate grant --ask` and
   `--source` were removed and what to type instead.

## Non-goals

- Changing who may answer, the channel rule or what grants (`docs/platform/human-gate/spec.md` section 7 rows stay,
  except the CLI row names `fgos questions answer` and `fgos gate grant --subject`).
- `fgos workflow answer --approve`: a Workflow verb for a Workflow gate, listed in the table, not changed.
- The secretary and shaper relay routes, the external-answer route, the Claude hook route.
- Retired-verb mentions in history sections (`fgos answer --approve`, `fgos gate-approve`) stay as history.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| boundary sentence and verb table, questions side | questions | grows section 1 of `docs/platform/questions/spec.md` and the row's `owns`/`mustNotOwn` |
| boundary sentence and verb table, human-gate side | human-gate | grows section 1 of `docs/platform/human-gate/spec.md` and the row's `owns`/`mustNotOwn` |
| answering a gate ask | questions | overlaps the retired form; survivor: questions; retired: `fgos gate grant --ask` and `--source` in `apps/fgos/src/wiring/human_gate.rs`, `GrantTarget::Ask` in `packages/human-gate/rust/src/ops.rs` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [State the boundary and retire gate grant --ask](phase-01-boundary-and-retire-grant-ask.md) | - | docs/platform/questions/spec.md, docs/platform/human-gate/spec.md, docs/how-to/measure-a-real-case.md, packages/component-authority/model/components.yaml, packages/human-gate/rust/src/ops.rs, packages/human-gate/rust/tests/require.rs, packages/human-gate/rust/tests/cross_store.rs, test/rust-host/fixtures/store-declaration-vectors.json, packages/human-gate/contracts/refusals.v1.json, apps/fgos/src/wiring/human_gate.rs, apps/fgos/tests/human_gate_verb.rs, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, core/skills/fgos-routing/SKILL.md, domains/coding/skills/fgos-coding-exploring/references/gate-mechanics.md, domains/coding/skills/fgos-coding-validating/references/gate-auto-approve-mechanics.md, changelog.d/261218-1049-gate-grant-subject-only.md | 1 | draft |

One phase; the regenerated files of `verify.regenerate.files` (skill renders, the four rendered docs tables, the
mutation census) are rebuilt by the pre-land verification and are in the plan footprint, not edited by hand.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch | fgos land questions-gate-answer-boundary/plan | lead |

The branch touches `packages/human-gate/**` and `packages/*/contracts/**`, both `high` risk classes in
`.fgos/config.yaml`, so the land asks the owner's merge consent on its real diff (`merge-consent-missing` naming a
`q-` id). That is the standing land flow, not a beyond-the-rule item; the lead reports the q- id and waits.

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

One phase on one branch: the spec text and the verb retirement touch the same sections of the human-gate spec and
must land together (L10), and the whole change is about a day of work.

## Owner questions

None. The keep-or-remove choice is settled by the analysis above (Choices, "Who decides").

## Risks and rollback

- **An owner habit.** An owner who types `fgos gate grant --ask` gets an unknown-flag refusal. Every ask and refusal
  text prints the replacement command, and the changelog fragment names it.
- **The approving option is not always letter A.** The replacement text must print the approving option's label, not
  a letter; criterion 6 checks it.
- **High-risk land.** Merge consent is asked at land (Host steps).
- Rollback: revert the land commit. No stored event changes shape; `questions.answered` already carries every gate
  answer, so asks granted before or after the change fold the same way.
