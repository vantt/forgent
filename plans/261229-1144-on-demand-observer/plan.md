---
contract: plan-v1
title: "An on-demand observer watches running agents, records what goes wrong and never touches their work"
status: running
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
  - core/skills/fgos-supervisor/SKILL.md
  - core/skills/fgos-supervisor/references/answers-and-help.md
  - core/skills/fgos-supervisor/references/plans-and-releases.md
  - core/skills/fgos-secretary/SKILL.md
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - core/config-standard/runner.yaml
  - packages/config/contracts/fixtures/**
  - docs/platform/session-host/spec.md
  - docs/platform/agent-confinement/spec.md
  - docs/platform/supervision/spec.md
  - docs/reading-map.md
  - changelog.d/261229-1144-on-demand-observer.md
  - packages/config/rust/tests/golden_standard.rs
  - docs/platform/observe/spec.md
  - packages/config/rust/Cargo.toml
  - Cargo.lock
source:
  - plans/discussions/ds-avdi52hegu-on-demand-observer/DISCUSSION.md
  - p-xtoff5w3za
created: 2026-12-29
base: d0018d8b8b6e6c6d06ff9cc404495ca7abc9e6e4
lead: head:lead-forgent-261229-1144-on-demand
host: fg-server-sqs7es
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
minutes, for as long as its session lives, on any CLI whose session the mailbox can address (all but `agy` today). It writes each problem to a ledger on disk the moment it sees it, turns
clear problems into one tidy report, shows only grave ones on its own screen, touches nobody's work, and ends when the watch is
over. With no observer open, no model runs.

## Facts found while planning

- **The wake cap does not apply.** §3 point 22 expects the clock to stop after 50 wakes (about 12 hours). That cap counts per
  sender *head*. A scheduler job is a sender with no head, which `effective_wake` exempts
  (`packages/mailbox/rust/core/src/wake.rs`, "owner decision Q3"). No test covers the exemption past the cap; phase 1 adds it.
  The 10-minute rule stays: five wakes per exchange, and a silence of 600 s starts a new one, so 900 s always gets a fresh allowance.
- **An unread mail blocks the next wake.** While an earlier wake is unread no new line is typed (`head-mail.md`,
  `local-next-tool-call`), and the keeper retries only after 30 minutes. So the first *and* the last act of every turn is
  `fgos mailbox inbox --claim`, on every CLI.
- **`agy` (Gemini) cannot be woken.** Its mailbox hook is deferred ("agy: deferred, so no head",
  `packages/mailbox/rust/adapters/src/hook/resolve.rs`), and both the role address and the typed wake need a bound CLI session. §3 point 1
  of the discussion counts it as covered; it is not.
- **After a long outage nothing types again.** The keeper nudges twice, then raises one `needs-judgement` event (step `idle-nudge`) and leaves
  the head alone (`idle_nudge_step`). No skill answers that event today; phase 2 makes the supervisor do so.
- **With no live observer the job is refused, quietly.** Mail is held for a role's next holder only if an earlier holder ever *sent*
  mail as that role (`ended_binding_of_role`, `packages/mailbox/rust/core/src/policy.rs`). An observer may not send, so there is no
  pile of stale mail (§3 point 24). The scheduler records only the start of a job, not its exit, and no doctor row reads it. The cost
  is one log line per 15 minutes in `.fgos/runtime/scheduler/observer-clock.log`.
- **Two machines.** The config row is shared, so each machine of the project sends. A machine that has no observer finds the one on the
  other machine and may send it cross-machine mail: at most 4 small synced events and up to 4 extra model turns an hour, only while an
  observer lives. Accepted; not tried.
- **Nothing puts it to sleep.** The keeper sleeps a head only when scheduling records name it and all of them wait; no source names an observer.
- **A stop on purpose raises nothing.** A stopped head is `retired`, not `ended`, so `session-gone` and `head-gone` do not fire.
- **How a head's CLI is chosen.** `runner.personas.<name>.prefer`, else the `execute` pool, which starts with Gemini. The coach has no row of its
  own and its recorded runs sat on other CLIs than Claude Code, `agy` among them. Without a row the observer could land where it cannot be woken.
- **Receiving mail needs no grant.** `mailbox: true` (§3 point 10) binds the whole project's mail record writable
  (`docs/platform/agent-confinement/spec.md`, grant `mailbox-record`); a head receives its mail through the request socket without it, as leads
  and planners do. So the row says `false`: D18 (receive, never send) holds with less.
- **`session write` on a row file can change its status.** The write is reverse-loaded, and a legal status edit in the frontmatter is imported
  without asking the persona (`check` of `packages/work-item/rust/src/render/diff.rs`). A `backlog set` deny does not stop it.
- **`session read` knows no project.** `read_session` resolves any live fgOS session of the machine.
- **Role names are machine-wide.** `session start` fronts any live holder on the machine, so a fixed name would collide between projects.
- **No confined agent can land `.fgos/config.yaml`.** A `--paths` land checks the persona's `writes` (`in_grant`,
  `packages/run-supervisor/rust/src/head_relay.rs`); `can-i` judges the verb only.
- **Prior art.** The coach persona (`f271452d2b`, `261218-1003-coach-transcript-read-grant`) is the pattern: its row, its cage, its
  private drafts directory. `permissions.rs` derives the drafts name from the persona, so no Rust source changes.
- **Neighbours.** `261226-1826-allocator-ledger-and-board` and `261228-2356-shaper-self-serve-and-intent-router` run and list
  `head-permissions.v1.json`, the skills and the specs. Overlap does not hold admission; whoever lands second merges a few lines.

## Approach

**Chosen.** Declarations over the mechanisms that exist (D17): one permission row, one persona file, one skill, one scheduler row in
the project's config, one shipped seat preference, two more lines in two watcher definitions, and a few sentences in the supervisor and secretary skills.

- **Role and name.** `head:observer-<project handle>` (here `head:observer-forgent`), as the coach is named: one per project and machine. A
  second request is added to the running watch.
- **Seat.** `runner.personas.observer.prefer` in the shipped standard: Claude Code, then Codex, the two CLIs whose hooks also hand over mail at
  the end of a turn. A project may change it; `agy` stays out until the mailbox can address it.
- **A clock mail never opens a watch.** Only the first turn of a session or a request does (D1).
- **Scope of a watch.** `session start` takes no scope. The observer reads it from the owner's words in its pane or from mail; with
  neither it starts on "everything now running, 4 hours" (§3 point 17), says so in its first line, and corrects the header when told.
- **Ledger.** `.fgos/observe/private/observer/<yymmdd-hhmm>-<slug>/ledger.md`, append-only, ignored by git, header with scope, end
  and `state: open|closed`. The first act of any session is to look for an open one and go on with it (acceptance criterion 3).
- **Report.** `fgos convention path --kind report --type observer --slug <slug>`, in the shape of §6.
- **Ending.** Finish the report, open and link the backlog rows (its table names them), land it, set the ledger `closed`, then raise
  `coordination-help` asking only to be stopped (§3 point 23).
- **Backlog.** Open rows and link them; no prose edit of an existing row (narrows D14, see Beyond the rule). What an existing row lacks is said in
  the report, which names the row.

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
| The observer sits on a CLI that cannot be woken | medium | phase 2: the shipped seat preference; live proof |
| It reads the screen of another project's session | medium | skill rule only (sessions of this project's records); the machine does not stop it; told to the owner |
| A finished observer starts a watch nobody asked for | medium | phase 2 text: a clock mail never opens one |

## Acceptance criteria

Numbered as in the discussion's Hand-off, whose wording governs.

1. [core] With no observer open, no observer session runs and no model turn is spent. The only standing part is the config row, whose argv is `fgos mailbox send`; `git grep -n observer -- core/config-standard packages/*/rust/src apps/fgos/src` finds nothing that starts one.
2. [core] An observer that ends its turn with nothing scheduled is called again by fgOS's scheduler, for as long as the session lives. `cargo test -p fgos-mailbox-core wake` (the sender with no head) and `cargo test -p fgos-scheduler` (a due job starts again), plus `observer-clock.patch.yaml`, whose row the job table contract accepts at 900 s. That the row is live is read in the live proof.
3. [core] A successor, or a session reopened after the old one died, is called the same way and goes on in the same ledger. Mail goes to the role; `cargo test -p fgos-supervision --test all definitions` proves that an ended observer raises both rows; the skill's first step resumes an open ledger.
4. [core] A problem is in the ledger on disk before the observer looks further. `core/skills/fgos-observer/SKILL.md`, read by the phase 2 review.
5. [core] Permissions refuse it typing into another session, changing backlog status, claiming work and writing outside its place; they let it see other sessions' screens and the project's transcripts. `cargo test -p fgos-session-host --test permissions`.
6. [core] The report follows the shape of §6: repeats merged, checked kept apart from guessed, with evidence. `core/skills/fgos-observer/references/report-shape.md`.
7. [core] The skill fixes the order at the end: land the report, only then ask to be stopped. `core/skills/fgos-observer/SKILL.md`.
8. [core] Skill and persona live in core, name no domain, and no required step needs one CLI's own tool. `git grep -nEi 'coding|marketing|cargo|Monitor|ScheduleWakeup' -- core/skills/fgos-observer core/agents/observer.yaml` prints only lines marked optional.
9. [core][live-proof: supervisor] With the clock row in this project's config, on the activated release one real watch goes from opening to report, with the session stopped once on the way and one grave matter shown on the owner's screen; and a CLI other than Claude Code is woken at least two ticks in a row.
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
| Seat preference of the observer | `bind-a-seat` | one more entry of the existing `runner.personas` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The permission row and the proofs of the clock](phase-01-permission-row.md) | - | packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, packages/mailbox/rust/core/tests/wake.rs, packages/supervision/rust/tests/definitions.rs, core/watcher/definitions/session-gone.query.json, core/attention/definitions/head-gone.query.json, docs/platform/session-host/spec.md, docs/platform/agent-confinement/spec.md, `docs/platform/observe/spec.md` | 1 | running |
| 2 | [Persona, skill, seat and the words of the others](phase-02-persona-and-skill.md) | - | core/agents/observer.yaml, core/config-standard/runner.yaml, packages/config/contracts/fixtures/**, core/skills/fgos-observer/**, core/skills/fgos-supervisor/SKILL.md, core/skills/fgos-supervisor/references/answers-and-help.md, core/skills/fgos-supervisor/references/plans-and-releases.md, core/skills/fgos-secretary/SKILL.md, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/**, docs/platform/supervision/spec.md, docs/reading-map.md, changelog.d/261229-1144-on-demand-observer.md, `packages/config/rust/tests/golden_standard.rs`, `packages/config/rust/Cargo.toml`, `Cargo.lock` | 1 | running |
| 3 | [Integrate, land, close](phase-03-integrate-and-land.md) | 1, 2 | plans/261229-1144-on-demand-observer/** | 2 | draft |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan branch merged with main | fgos coding verify --base main --worktree <plan-branch worktree> | lead |
| the one land | fgos land on-demand-observer/plan | lead |
| add the clock row to this project's config | fgos config patch plans/261229-1144-on-demand-observer/observer-clock.patch.yaml --reason "wake the on-demand observer every 15 minutes" | owner |
| land that change at once, so the main checkout stays clean | fgos land --paths .fgos/config.yaml --message "chore(config): wake the on-demand observer every 15 minutes" | owner |

The two config steps run from the main checkout in a shell or session outside a sandbox: no confined agent may write or land that file. They
may run any time after the approval (with no observer the job is refused harmlessly), and neither the build nor `done` waits for them; only
criterion 9 does.

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| New grant: the observer sees other sessions' screens and reads this project's Claude transcripts, read-only, in its sandbox | q-sateqsc5jb |
| The machine does not limit the screens to this project; only the skill does | q-5ilo3ezstr |
| New grant: the observer writes `plans/reports` and its private drafts directory, opens and links backlog rows, and lands only by `--paths` | q-5ilo3ezstr |
| D14 narrowed: it does not edit the prose of existing rows, because that door also lets a status change through (criterion 5) | q-5ilo3ezstr |
| D18 narrowed: an observer cannot run on `agy` (Gemini), which the mailbox cannot address | q-5ilo3ezstr |
| Criterion 9: if nothing grave happens, a harmless event named beforehand stands in for the grave matter | q-5ilo3ezstr |
| A standing job in this project's config, added by the owner's two commands: one refused or delivered mail every 15 minutes, no model by itself | q-5ilo3ezstr |

### Split

One plan branch and one land; the config row stands apart and is harmless alone. The way back is one revert and removing the row.

## Owner questions

- `q-sateqsc5jb`: what may the observer read beyond what every session reads? Answered A on 2026-12-29 (D6).
- `q-5ilo3ezstr`: approve this plan, with the items of Beyond the rule and the two config commands? Answered `Approve` by the owner on 2026-12-29.
- `q-zyjkkxwsp4`, answered by the owner on 2026-12-29: open one more lead slot and run this plan first on fg-server. Set `supervisor.maxLeads` from 1 to 2, and back to 1 when this plan is done; the supervisor that closes this plan does that reset. The answer does not allow changing `supervisor.fastLaneLeads`, resuming plan `261224-0746-git-status-one-journal-scan`, or opening any other plan on purpose.
  To run first, no other ready plan may take the new fg-server slot. `261229-1157-resume-keeps-seat-across-drivers` and `261229-1159-each-worktree-builds-in-its-own-cargo-directory` had no host and are pinned to `fg-server2-jdp2bv` since 2026-12-29 13:10; clear them with `fgos backlog set plan:<dir> --no-host` once this plan is `running`. `261127-1003-h2-step2-core-write-door` and `261226-1819-land-gate-causes-live-remeasure` are pinned to `fg-server-sqs7es` on purpose: right before `maxLeads` becomes 2, move both to `fg-server2-jdp2bv`, and set both back to `fg-server-sqs7es` (never `--no-host`) once this plan is `running`.

## Reality check

Reader: a fresh agent that did not write the plan, and a second fresh agent as red team, 2026-12-29. Neither read the corrected text.
Worst case: the longest delivery delay of a wake in this project's mail record was about 4 hours (of 117 delivered wakes: median 4.7 s, p90 26 s, four over
15 minutes, and eleven more expired unread). Such a delay swallows a whole default watch of 16 wakes; the ledger then shows the gap. An outage of about 90
minutes leaves the observer still until the supervisor restarts it. A normal 4-hour watch costs 16 wakes, up to twice that with a second machine.
Not checked: no build or test was run; a live wake on any CLI but Claude Code; whether the scheduler of a second machine can mail across machines; tokens per
turn; the status import through `session write` was read in code, not run.

| finding | disposition |
|---|---|
| The supervisor cannot land `.fgos/config.yaml` (`path-outside-grant`) | accepted: checked in `head_relay.rs`; the two steps are the owner's, outside a sandbox, and nothing before the live proof waits for them |
| After a watch ends the next clock mail opens a new, unrequested one | accepted: a clock mail never opens a watch (phase 2 step 2) |
| After an outage of about 90 minutes nothing wakes it again | accepted: the supervisor answers the `idle-nudge` event by stop and start (phase 2 step 4) |
| `session write` lets a status change through | accepted: `session write` and the row files leave the row; D14 narrowed, put to the owner |
| `ticket` is not granted, so `land` and every look would file owner questions | accepted: a `ticket` row as the planner's; other heads' tickets are read from their files |
| The name `watch` collides between projects of one machine | accepted: `head:observer-<project handle>` |
| `mailbox: true` opens the whole mail record and is not needed to receive | accepted: `false` |
| The observer can land on `agy`, which cannot be woken; the plan said a persona has no seat choice | accepted: fact corrected, shipped seat preference added, told to the owner |
| `session read` is not limited to this project | accepted: skill rule, told to the owner; a limit in code is outside D17 |
| `can-i` inside a head answers for the caller's own persona, so the check of phase 3 proves nothing | accepted: every verb the skill calls is a case of the permission test (phase 1) |
| A wake during a busy turn can cost two ticks | accepted: mail is claimed first and last in a turn |
| An empty turn leaves nothing, so gaps, the 2-hour rule and the wake count cannot be computed | accepted: one ledger line per turn |
| The report lands before the rows it must name are opened | accepted: rows first, then the land |
| `raise` needs `--ref`, `--attention` needs `--since` | accepted: full commands in phase 2 |
| `session-gone` is not in the supervisor's table of events; the supervision spec lists the prefixes | accepted: both files named in phase 2 |
| The reason given for "nothing puts it to sleep" was wrong | accepted: corrected |
| A harmless event standing in for a grave one narrows criterion 9 | accepted: put to the owner |
| Two machines can double the model turns | accepted: stated above and in Facts |

## Risks and rollback

- **Failure modes.** The clock is refused or dropped: the keeper types again for an idle head with unread mail (after 30 minutes here), then raises an event that the supervisor answers by a restart. The session
  dies: `session-gone` wakes the supervisor, who reopens it; the ledger is on disk. The supervisor is down too: nobody reopens it (accepted, §3 point 11).
- **Rollback.** Revert the land commit; remove the `observer-clock` row the way it was added; `fgos session stop observer --name forgent` if one lives. Ledgers stay on disk.
