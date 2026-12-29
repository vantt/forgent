---
contract: plan-v1
title: "An on-demand observer watches running agents, records what goes wrong and never touches their work"
status: draft
blockedBy: []
footprint:
  - plans/261229-1144-on-demand-observer/**
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/tests/permissions.rs
  - packages/mailbox/rust/core/tests/wake.rs
  - packages/supervision/rust/tests/definitions.rs
  - core/watcher/definitions/session-gone.query.json
  - core/attention/definitions/head-gone.query.json
  - core/agents/observer.yaml
  - core/skills/fgos-observer/**
  - core/skills/fgos-supervisor/references/answers-and-help.md
  - core/skills/fgos-supervisor/references/plans-and-releases.md
  - core/skills/fgos-secretary/SKILL.md
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - docs/platform/session-host/spec.md
  - docs/platform/agent-confinement/spec.md
  - docs/platform/supervision/spec.md
  - docs/reading-map.md
  - changelog.d/261229-1144-on-demand-observer.md
  - .fgos/config.yaml
source:
  - plans/discussions/ds-avdi52hegu-on-demand-observer/DISCUSSION.md
  - p-xtoff5w3za
created: 2026-12-29
---

# On-demand observer

Mode: high-risk. Flags: authorization (a new persona that reads other sessions' screens and the project's transcripts: a
hard-gate flag), existing covered behavior (the permission tests). No smaller lane is honest although the change is small in
lines. `impact-analysis: full` by the gate, not used: no Rust symbol outside tests changes; the readers of each changed data file were found
with grep.

"The discussion" is `plans/discussions/ds-avdi52hegu-on-demand-observer/DISCUSSION.md`. D1 to D18 are its decisions, §6 its
design; D4, D12, D13 and D16 are replaced there.

## Outcome

The owner opens an observer, or asks the secretary to, and says what to watch and until when. fgOS itself wakes it every 15
minutes, on any CLI, for as long as its session lives. It writes each problem to a ledger on disk the moment it sees it, turns
clear problems into one tidy report, shows only grave ones on its own screen, touches nobody's work, and ends when the watch is
over. With no observer open, no model runs.

## Facts found while planning

- **The wake cap does not apply.** §3 point 22 expects the clock to stop after 50 wakes (about 12 hours). That cap counts per
  sender *head*. A scheduler job is a sender with no head, which `effective_wake` exempts
  (`packages/mailbox/rust/core/src/wake.rs`, "owner decision Q3"). No test covers the exemption past the cap; phase 1 adds it.
  The 10-minute rule stays: five wakes per exchange, and a silence of 600 s starts a new one, so 900 s always gets a fresh allowance.
- **An unread mail blocks the next wake.** While an earlier wake is unread no new line is typed (`head-mail.md`,
  `local-next-tool-call`). Claude Code and Codex drain mail by hook; agy, pi and omp get only the typed line. So the first act of
  every turn is `fgos mailbox inbox --claim`, on every CLI.
- **With no live observer the job is refused, quietly.** Mail is held for a role's next holder only if an earlier holder ever *sent*
  mail as that role (`ended_binding_of_role`, `packages/mailbox/rust/core/src/policy.rs`). An observer may not send, so there is no
  pile of stale mail (§3 point 24). The scheduler records only the start of a job, not its exit, and no doctor row reads it. The cost
  is one log line per 15 minutes in `.fgos/runtime/scheduler/observer-clock.log`.
- **Two machines.** The config row is shared, so each machine of the project sends. A machine that has no observer finds the one on the
  other machine and sends it cross-machine mail: at most 4 small synced events an hour, only while an observer lives. Accepted.
- **Nothing puts it to sleep.** The keeper sleeps only personas in `watcher.conversationPersonas`; `observer` is not added.
- **A stop on purpose raises nothing.** A stopped head is `retired`, not `ended`, so `session-gone` and `head-gone` do not fire.
- **How a head's CLI is chosen.** A head takes a seat of the `execute` pool; there is no per-persona choice. Of the head records on this
  machine 394 ran on Claude accounts and 8 on Gemini (`agy`).
- **Prior art.** The coach persona (`f271452d2b`, `261218-1003-coach-transcript-read-grant`) is the pattern: its row, its cage, its
  private drafts directory. `permissions.rs` derives the drafts name from the persona, so no Rust source changes.
- **Neighbours.** `261226-1826-allocator-ledger-and-board` and `261228-2356-shaper-self-serve-and-intent-router` run and list
  `head-permissions.v1.json`, the skills and the specs. Overlap does not hold admission; whoever lands second merges a few lines.

## Approach

**Chosen.** Declarations over the mechanisms that exist (D17): one permission row, one persona file, one skill, one scheduler row in
the project's config, two more lines in two watcher definitions, and a sentence each in the supervisor and secretary skills.

- **Role and name.** Always `head:observer-watch`: the clock's address is fixed in config, so there is one observer per project
  and machine. A second request is added to the running watch.
- **Scope of a watch.** `session start` takes no scope. The observer reads it from the owner's words in its pane or from mail; with
  neither it starts on "everything now running, 4 hours" (§3 point 17), says so in its first line, and corrects the header when told.
- **Ledger.** `.fgos/observe/private/observer/<yymmdd-hhmm>-<slug>/ledger.md`, append-only, ignored by git, header with scope, end
  and `state: open|closed`. The first act of any session is to look for an open one and go on with it (acceptance criterion 3).
- **Report.** `fgos convention path --kind report --type observer --slug <slug>`, in the shape of §6.
- **Ending.** Finish the report, land it, open the backlog rows (D14), set the ledger `closed`, then
  `fgos supervisor raise --kind coordination-help` asking only to be stopped (§3 point 23).

**Rejected.** A built-in scheduler row (every project would run a job it never asked for; the discussion chose a project row). A
switch key for the job (a second thing to turn on and forget; the live session is the switch, D17). `Monitor` or `ScheduleWakeup` as the clock
(D18; allowed as an extra). Letting the observer finish its own session (`session finish` knows only planner and shaper; it needs code).

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| The observer can do more than read | high | phase 1: a table test over every denied verb and the cage |
| Private words reach a tracked file | high | skill rule and phase 2 review; the machine does not stop it (stated to the owner in `q-sateqsc5jb`) |
| The clock stops during a long watch | medium | phase 1: 60 wakes at 900 s from a sender with no head all take effect; live proof |
| A CLI other than Claude Code never takes the typed line | medium | live proof only; the discussion lists it as untried |
| The supervisor reopens an observer whose watch is over | low | the ledger's `state`; phase 2 text |
| Row files are writable in the cage | low | same as every head that holds `plans/backlog/*`; facts go through the door, which refuses |

## Acceptance criteria

Numbered as in the discussion's Hand-off, whose wording governs.

1. [core] With no observer open, no observer session runs and no model turn is spent. The only standing part is the config row, whose argv is `fgos mailbox send`; `git grep -n observer -- core/config-standard packages/*/rust/src apps/fgos/src` finds nothing that starts one.
2. [core] An observer that ends its turn with nothing scheduled is called again by fgOS's scheduler, for as long as the session lives. `cargo test -p fgos-mailbox-core wake` (the sender with no head) and `cargo test -p fgos-scheduler` (a due job starts again), plus `fgos scheduler jobs --json` listing `observer-clock` at 900 s.
3. [core] A successor, or a session reopened after the old one died, is called the same way and goes on in the same ledger. Mail goes to the role; `cargo test -p fgos-supervision --test all definitions` proves that an ended observer raises both rows; the skill's first step resumes an open ledger.
4. [core] A problem is in the ledger on disk before the observer looks further. `core/skills/fgos-observer/SKILL.md`, read by the phase 2 review.
5. [core] Permissions refuse it typing into another session, changing backlog status, claiming work and writing outside its place; they let it see other sessions' screens and the project's transcripts. `cargo test -p fgos-session-host --test permissions`.
6. [core] The report follows the shape of §6: repeats merged, checked kept apart from guessed, with evidence. `core/skills/fgos-observer/references/report-shape.md`.
7. [core] The skill fixes the order at the end: land the report, only then ask to be stopped. `core/skills/fgos-observer/SKILL.md`.
8. [core] Skill and persona live in core, name no domain, and no required step needs one CLI's own tool. `git grep -nEi 'coding|marketing|cargo|Monitor|ScheduleWakeup' -- core/skills/fgos-observer core/agents/observer.yaml` prints only lines marked optional.
9. [core][live-proof: supervisor] On the activated release one real watch goes from opening to report, with the session stopped once on the way and one grave matter shown on the owner's screen; and a CLI other than Claude Code is woken at least two ticks in a row.
10. [debt-ok] The report states the tokens and the number of wakes of the watch.

## Non-goals

- Fixing, unblocking, typing into other sessions, or proposing fixes (D7).
- A standing observer, other projects, other machines' agents.
- Any change to the code of the keeper, scheduler, mailbox or `--attention` (Hand-off).
- The gaps the discussion accepts in §3 points 11 to 15.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Persona `observer` in the head permission table | `session-host/head-permissions.v1` | a row of the existing table, after the coach's |
| Persona file and skill | `session-host` | declarations `core/agents/observer.yaml`, `core/skills/fgos-observer`; survivor: fgos-coach stays, it learns from past friction and does not watch |
| Clock of the observer | `scheduler/job-table.v1` | a project row under `scheduler.jobs`, no new key |
| Observer named in two gone-head definitions | `supervision` | rows of existing queries |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The permission row and the proofs of the clock](phase-01-permission-row.md) | - | packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, packages/mailbox/rust/core/tests/wake.rs, packages/supervision/rust/tests/definitions.rs, core/watcher/definitions/session-gone.query.json, core/attention/definitions/head-gone.query.json, docs/platform/session-host/spec.md, docs/platform/agent-confinement/spec.md | 1 | draft |
| 2 | [Persona, skill and the words of the others](phase-02-persona-and-skill.md) | - | core/agents/observer.yaml, core/skills/fgos-observer/**, core/skills/fgos-supervisor/references/answers-and-help.md, core/skills/fgos-supervisor/references/plans-and-releases.md, core/skills/fgos-secretary/SKILL.md, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/**, docs/platform/supervision/spec.md, docs/reading-map.md, changelog.d/261229-1144-on-demand-observer.md | 1 | draft |
| 3 | [Integrate, land, set the clock, close](phase-03-integrate-and-land.md) | 1, 2 | plans/261229-1144-on-demand-observer/**, .fgos/config.yaml | 2 | draft |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan branch merged with main | fgos coding verify --base main --worktree <plan-branch worktree> | lead |
| the one land | fgos land on-demand-observer/plan | lead |
| add the clock row to this project's config | fgos config patch plans/261229-1144-on-demand-observer/observer-clock.patch.yaml --reason "wake the on-demand observer every 15 minutes" | supervisor |
| land that change at once, so the main checkout stays clean | fgos land --paths .fgos/config.yaml --message "chore(config): wake the on-demand observer every 15 minutes" | supervisor |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| New grant: the observer sees the screen of every session of this project and reads its Claude transcripts, read-only, in its sandbox | q-sateqsc5jb |
| New grant: the observer writes `plans/reports`, its private drafts directory and backlog rows (open, link, edit prose), and lands only by `--paths` | pending |
| A standing job in this project's config: one refused or delivered mail every 15 minutes, no model | pending |

### Split

One plan branch and one land, then one config row. No outside state is touched before the land; the way back is one revert and
removing the row.

## Owner questions

- `q-sateqsc5jb`: what may the observer read beyond what every session reads? Answered A on 2026-12-29 (D6).
- Approval of this plan: to be asked after the reality check.

## Reality check

Reader: pending.
Worst case: pending.
Not checked: pending.

## Risks and rollback

- **Failure modes.** The clock is refused or dropped: the keeper types again for an idle head with unread mail (after 30 minutes here), then raises an event. The session
  dies: `session-gone` wakes the supervisor, who reopens it; the ledger is on disk. The supervisor is down too: nobody reopens it (accepted, §3 point 11).
- **Rollback.** Revert the land commit; remove the `observer-clock` row with the same two supervisor steps; `fgos session stop observer --name watch` if one lives. Ledgers stay on disk.
