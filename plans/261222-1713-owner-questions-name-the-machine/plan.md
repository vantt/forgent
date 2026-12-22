---
contract: plan-v1
title: "Owner questions name the machine they come from, and requested commands name the machine they must run on"
status: running
blockedBy: []
lead: head:lead-forgent-261222-1713-owner-792b7
host: fg-server2-jdp2bv
base: 1f08a52a0ad256cf764043a361773978295d423d
source:
  - p-hecwym7yp7
footprint:
  - plans/261222-1713-owner-questions-name-the-machine/**
  - packages/questions/contracts/questions-input.v1.json
  - packages/questions/contracts/refusals.v1.json
  - packages/questions/rust/src/facts.rs
  - packages/questions/rust/src/shape.rs
  - packages/questions/rust/tests/store_support.rs
  - packages/questions/rust/tests/store_usecases.rs
  - packages/human-gate/rust/tests/cross_store.rs
  - apps/fgos/src/wiring/questions.rs
  - apps/fgos/tests/questions_verb.rs
  - docs/platform/questions/spec.md
  - core/skills/_shared/owner-communication.md
  - core/skills/fgos-secretary/SKILL.md
  - .agents/skills/_shared/owner-communication.md
  - .agents/skills/fgos-secretary/SKILL.md
  - plugins/fgOS/skills/_shared/owner-communication.md
  - plugins/fgOS/skills/fgos-secretary/SKILL.md
  - packages/git/contracts/mutation-census.v1.json
  - changelog.d/261222-1713-owner-questions-name-the-machine.md
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/tests/backlog_checkpoint.rs
  - apps/fgos-gateway/web/src/api/types.ts
  - apps/fgos-gateway/web/src/screens/NeedsAnswer.tsx
  - apps/fgos-gateway/web/src/screens/NeedsAnswer.test.tsx
  - docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml
  - docs/platform/ui-spec/architecture/screens/S04-questions-needing-answer.md
created: 2026-12-22
---

# Owner questions name the machine

## Outcome

When the owner reads a question, the machine it was asked on is on the line, taken from the record. When a question
asks the owner to run a command, the text says on which machine; `fgos questions ask` refuses an option that does not.

Origin: backlog row `p-hecwym7yp7` (owner, 2026-12-22). A fast-lane plan for this row,
`261222-1356-fast-p-hecwym7yp7`, was withdrawn before any code because the change edits a contract and more than 6
files; its report `reports/lead-261222-1405-question-machine-scope.md` is prior art for this plan.

## Facts checked at the base commit

- The machine is already recorded: `Asker.machine` (`packages/questions/rust/src/record.rs`), an Identity machine id
  such as `fg-server2-jdp2bv`, filled by the door from the caller.
- `apps/fgos/src/wiring/questions.rs` drops it: `question_row` emits only the asker's handle and roles,
  `question_line` prints no asker, `show_text` prints the handle but not the machine. The dashboard shows no asker.
- An open Workflow gate in the list comes from this machine's own case directory (`records::open_gate_questions`), and
  its answer command (`fgos workflow answer ...`) works only here. The line does not say so.
- `packages/questions/rust/src/shape.rs` has no rule about commands. It reads its limits from
  `questions-input.v1.json`.
- `fgos_identity::presence::known_machines` lists this machine and every pinned one; `fgos_identity::machine::handle`
  gives the short name (`fg-server2`). On fg-server2 the pins include `fg-server-sqs7es`.
- Three program-written questions leave work to the owner without naming a machine: `ask_owner` twice in
  `packages/run-supervisor/rust/src/head_request.rs`, and `owner_question_input` in
  `apps/fgos/src/wiring/backlog_checkpoint.rs`.
- **Replay.** The rule below, prototyped over the 736 questions in this machine's view, matched 238 options: 19
  already name a machine, 219 do not. Among the 60 newest unnamed ones, one clearly asks for no command
  (`q-l45atkvat3`, "The port carries test select/run only (cargo and Node adapters)"). The three questions the row
  cites (`q-ldsbvej2cn`, `q-r2q6omyomd`, `q-udi7prtqbc`) match unnamed; `q-d27ivr34tp` matches named.
- Impact analysis is available (`fgos dispatch decide --for impact-analysis`: in-process, not stale). No impact run was
  made while planning; the references here come from `rg`. Each phase runs it on the symbols it edits.

## Design choices

1. **Refuse, do not fill.** The row allows either. The target is often not the asker's machine: `q-acv3hfhzhc` and
   `q-h7urbr5rfo` were asked from fg-server2 and ask for commands on fg-server. A filled-in name would be wrong there,
   and a command on the wrong machine costs more than one retry by the asker.
2. **Text rule, no new field.** A structured command field would change the `questions.asked` payload, and an older
   release skips events with unknown fields (questions spec, section 5.1), so a question could disappear on a machine
   not yet upgraded. An agent could also still write the command in prose. The payload stays as it is.
3. **The rule.** In one option, read `label`, `does`, `gain`, `harm`, `cost` as one text. It asks for a command when an
   ask word (`run`, `terminal`, `shell`, `paste`, `chạy`, `gõ`, `dán`) is followed later in the text by a program word
   (`fgos`, `git`, `cargo`, ...) that has an argument. Then the text must hold the id or the short name of a machine
   Identity knows here. Words and names match whole: `fg-server` inside `fg-server2` does not count, nor `run` in
   `rerun`. Both word lists are data in `questions-input.v1.json`.
4. **The refusal repairs in one step.** `question-unclear`, field `parts.options[<i>]`, and a rule text listing the known
   machine names.
5. **Known limits, accepted.** A command written with no ask word passes. An option with two commands and one machine
   name passes. An option that uses the words without asking for a command is refused once, and naming a machine or
   rewording clears it.
6. **What the owner sees** is the short name (`asked on: fg-server2`); JSON carries the id and the short name.

**JSON shape shared by phases 1 and 2.** Each row of `questions` has
`asker: {handle, roles, machine, machineHandle}`; each gate in `work.gates` has `machine` and `machineHandle`.
`machine` is the id, `machineHandle` the short name. A gate lacks both only when this machine has no readable id.

## Acceptance criteria

1. [core] `fgos questions` prints `asked on: <short name>` on every question line, and `show` prints it beside the asker.
   The value comes from the recorded `asker.machine`. (`cargo test -p fgos --test questions_verb`, plus the in-file
   tests of `apps/fgos/src/wiring/questions.rs`)
2. [core] `fgos questions --json` carries the shape above, and a gate line names this machine. (same tests)
3. [core] `questions ask` refuses `question-unclear` for an option that asks for a command and names no known machine,
   and accepts it once an id or short name is there. The vectors include the option texts of the four cited questions.
   (`cargo test -p fgos-questions --test store_usecases`)
4. [core] Questions recorded before this change still fold, list and show; the event payload contract is unchanged.
   (`git diff <base> -- packages/questions/contracts/question-event-payloads.v1.json` is empty; the existing fold tests)
5. [core] The program-written questions that leave a command to the owner name the machine.
   (`cargo test -p fgos-run-supervisor --test all head_request`, `cargo test -p fgos --test backlog_checkpoint`)
6. [core] The dashboard shows the machine on each question and each gate. (`npm test` in `apps/fgos-gateway/web`)
7. [core] The communication standard says that a chat message asking for a command names the machine, and that a
   relayed question keeps the machine `fgos questions` prints. (`rg -n "asked on" core/skills/_shared/owner-communication.md`)
8. [core] The closing gate shows no new red. (`fgos release check --worktree <path>`)

## Non-goals

- A structured command field, or any change to an event payload.
- A machine rule for `parts.what`, `parts.default` or the `AskUserQuestion` hook: `what` often reports a command an
  agent already ran, and chat is covered by the standard.
- Checking that the command would work on the named machine, or editing questions already stored.
- `packages/herdr-fgos-common` (`NeedAnswerRow`): no screen in this repository renders it today.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The rule that a requested command names its machine, and its word lists | `questions/questions-input.v1` | extends the existing shape check; at: packages/questions/rust/src/shape.rs |
| `Facts::machine_names`, a port method | `questions` | extends the existing port; the host fills it from Identity; at: packages/questions/rust/src/facts.rs |
| The machine on list, show and gate lines | `questions` | rendering only, in the host wiring |
| The machine in program-written questions | `run-supervisor` | text only; at: packages/run-supervisor/rust/src/head_request.rs |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The door shows and requires the machine](phase-01-door-shows-and-requires-machine.md) | - | packages/questions/contracts/questions-input.v1.json, packages/questions/contracts/refusals.v1.json, packages/questions/rust/src/facts.rs, packages/questions/rust/src/shape.rs, packages/questions/rust/tests/store_support.rs, packages/questions/rust/tests/store_usecases.rs, packages/human-gate/rust/tests/cross_store.rs, apps/fgos/src/wiring/questions.rs, apps/fgos/tests/questions_verb.rs, docs/platform/questions/spec.md, core/skills/_shared/owner-communication.md, core/skills/fgos-secretary/SKILL.md, .agents/skills/_shared/owner-communication.md, .agents/skills/fgos-secretary/SKILL.md, plugins/fgOS/skills/_shared/owner-communication.md, plugins/fgOS/skills/fgos-secretary/SKILL.md, changelog.d/261222-1713-owner-questions-name-the-machine.md | 1 | draft |
| 2 | [Program-written questions and the dashboard](phase-02-program-questions-and-dashboard.md) | - | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/tests/backlog_checkpoint.rs, apps/fgos-gateway/web/src/api/types.ts, apps/fgos-gateway/web/src/screens/NeedsAnswer.tsx, apps/fgos-gateway/web/src/screens/NeedsAnswer.test.tsx, docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml, docs/platform/ui-spec/architecture/screens/S04-questions-needing-answer.md | 1 | draft |
| 3 | [Integration and close](phase-03-integration-and-close.md) | 1, 2 | packages/git/contracts/mutation-census.v1.json, plans/261222-1713-owner-questions-name-the-machine/reports/** | 2 | draft |

`packages/git/contracts/mutation-census.v1.json` is generated and records source positions, so both code phases may
move it. A phase leaves it out of its merge; phase 3 regenerates it on the combined tree.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| verify the combined tree | fgos coding verify --base main | lead |
| closing gate on the plan's own change | fgos release check --worktree <plan worktree> | lead |
| land the plan branch | fgos land owner-questions-name-the-machine/plan | lead |

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

Two independent file sets run in parallel, then one integration phase and one land; reverting the land undoes
everything, so there is no staged release.

## Owner questions

None. The row leaves "refuse or fill" open, and the recorded questions settle it (design choice 1).

## Outstanding questions

None.

## Risks and rollback

| Risk | Level | Guard |
|---|---|---|
| The rule refuses a question that asks for no command | medium | The refusal names the field, the rule and the machine names; a program that writes questions is covered by its own tests |
| A machine that is real but not pinned here is not recognised | low | The refusal lists the known names; the id of this machine is always one of them |
| Unreadable pins stop every question | low | `machine_names` falls back to this machine's own names |
| Overlap at land: `backlog_checkpoint.rs` with `261222-1141-fast-p-pabnpvvakr` and `261222-1138-value-facts-intake-discover`, `head_request.rs` with `261222-1404-fast-lane-writes-code-unattended` | medium | The edits here are a few lines each; rebase before land |

Rollback: revert the plan's land commit. No event, config or activation state changes shape.
