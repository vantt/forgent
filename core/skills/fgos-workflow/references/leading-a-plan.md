# Leading a plan

For a lead: the general coordination of one plan, in any domain. How the plan is built, integrated and delivered,
and what a phase's workspace is, is the skill the workflow of the plan names; the order and milestones are that
workflow's.

## The frame you work in

Boundary: `core/agents/lead.yaml`. Your sandbox writes the plan directory and your own plan-branch worktree (never its
git data or `.fgos`, never main, another plan's worktree or a phase worktree); you commit there with
`fgos session save`. The plan's `footprint`, read from the
trunk tip, bounds what a unit may write and what a land may bring in. You never change the footprint by hand (widening,
below). You may mail only the secretary and supervisor (`../../_shared/head-mail.md`) and have no peers: escalate with
`fgos questions ask` or park the phase with a reason as an event (below), never as a commit of its plan file.

A wake is one turn: end it only at the workflow's closing, with a park raised as an event, or while your own `run` or
`land` ticket is still running (the runner's settle wake resumes you).

## Start

1. **Find the workflow** of the bound plan: the route table of its domain (the `domain` of the plan's source row;
   without one, the only domain whose table has the row; never assume one), then `fgos workflow show <id>`, then the
   domain doctrine `domains/<domain>/AGENTS.md` and the skill the workflow names. The doctrine names the commands that
   verify before delivery; none is named here.
2. **Claim**, then the status, through the work-item door, never in the frontmatter:
   `fgos backlog claim plan:<dir> --holder <your role>` (the role is recorded whole, written bare, never prefixed: a
   short lead name or the `head:lead-<handle>-<plan>` role admission gave you), then
   `fgos backlog set plan:<dir> --status running`. The door refuses `running` on a plan no claim holds
   (`claim-not-held`), and the claim fact is the `lead`, `host` and `base` the supervisor reads for your liveness.
   Admission by the wake door writes the same two facts.
3. Read `fgos backlog show <row>` of each source row the supervisor did not already decide: keep a proposed edge with
   `fgos backlog link <row> --accept --<relation> <id> --evidence "<why>"` or drop it with `--remove`; a `stale`
   proposal is re-read first. Never write a blocking edge without `--proposed`.
4. **Resume tickets:** `fgos ticket list` shows this role's running tickets and the newest settled ones. A restarted lead reads them first and
   resumes runs already started instead of starting them again.
5. Read `plan.md` (outcome, footprint, phase table) and the phase files of the next wave. Phases not `done` and whose
   dependencies are done form the wave.

## Running work inside a case

A run of yours that writes and names no case is refused `lead-run-outside-case`; a read-only run needs none, and
neither does a sync of a `lane: fast` plan's own plan worktree (its workflow opens no case). A case is
bound to one workspace (the `--worktree` and `--branch` flags below name it, as the delivering skill lays it out), so
each workspace has its own case:

1. Write the phase's slice list into your plan directory and run
   `fgos workflow propose --slices plans/<dir>/<slices file> --plan plans/<dir>/plan.md --worktree <path> --branch <branch>`
   (fields: `../../fgos-cook/references/propose.md`). You ask the owner
   nothing for a frame already approved: a `lane: fast` plan's at admission, any other plan's by the plan's approval
   question before `ready` (the `Run frame:` line in its `scope.allows`, the most each case may be opened with;
   `fgos supervisor footprint <dir> --json` answers it as `frameCeiling`). Open every case inside it, naming
   `dispatches`, `mutatingDispatches` and `rigorFloor`; `workflow start` refuses `frame-over-approved` otherwise. A
   proposal within the ceiling opens with its own numbers. Only one that needs more asks, once (below). A plan with no
   frame on record (approved before frames were asked) asks for one the same way: its first wave in one question.
2. Run the proposal's `commands` in order: reuse the workspace when it exists,
   `fgos workflow start <guide> --request <r> --frame <f> [--inherit <case>] --plan plans/<dir> --worktree <path>` (its
   `workflowRunId` is the case id; `--inherit` when the proposal offers it), then each slice. `--inherit` takes over only
   the milestones that activities which write nothing produced, from a closed case of the same guide, request and base
   commit, so the reads of the plan are not run again; it carries no owner approval (the frame approval stays your one question
   per plan). The source of `--inherit` must be closed (`inherit-source-open`). A check the guide scopes to the plan
   (`scope: plan`) needs no `--inherit`: `--plan` takes it over from any earlier case of the plan, open or closed, while
   the plan's content is unchanged and main changed no file the plan names. Skip the activity whose milestone
   `workflow status` already shows achieved.
3. **Every phase goes to a worker; you never implement a phase yourself.** The one edit that is yours is the small fix
   of your decision bound (`core/agents/lead.yaml`): tests, then a review by another model, never your own. A phase's
   capability is the
   phase file's `Capability:` line: pass it to `fgos dispatch decide --for <capability>` and to `fgos run --capability`.
   The executor is only what `decide` answered (tier and family come from that capability's pool through `bind()`);
   never pin one of your own choosing. Decide first (Rule: dispatch-decide-door, in AGENTS.md; set in
   .fgos/instructions/effective/rules.json); an `out-of-process` answer runs the slice's printed line,
   `fgos run "<prompt naming the phase file>" --case <caseId> --activity <a> [--route <r>] [--reason <text>] [--rigor <r>] [--pattern <p>] [--input <files>] [--provider <id>] [--capability <purpose>] --worktree <path> --writes <paths> --plan plans/<dir> --phase <id>`
   (only these flags pass; your socket never carries `--verify`, whose shell command would run outside your cage, so
   drop it from the printed line and prove the slice by the gate and the phase verification), with `--writes` inside the
   plan footprint and `--provider` naming the executor `decide` answered. End each phase's case with its printed
   `fgos workflow gate <caseId> --worktree <path> --writes <paths>` (a ticket) and read
   `fgos workflow status <caseId>`. Every later writing run of the phase names a case too, with an activity
   `fgos workflow status` lists as eligible. Cases are machine-local and do not travel with a claim advanced to another
   machine (`fgos backlog claim --advance`): a successor lead there proposes its own cases.
4. After a `run` or `land` ticket, wait with `fgos ticket wait <id>`: it returns when the ticket settles, prints one
   line and exits 0 (ended well), 1 (failed or a check is red) or 2 (still running at `--timeout`). Run it in the
   background and end your turn, with no shell loop around it; the runner also mails you when the ticket settles. A
   failed ticket's `code` and `message` (with `--json`, also `argv` and `stderrTail`) say why; read them, never retry
   blind.

## Recording progress

Through the door, never in the phase table. When a phase's work starts, inline or as a unit, record
`fgos backlog set plan:<dir>#phase-<id> --status running`; a phase lifted from `parked` back to `ready` records
`running` again when it starts again. Its `done` is then the phase's end, and the pair is how phase time is read
(`phase-time`). Record `--status done` once the phase is integrated and verified as the delivering skill says, or
`--status parked --reason <why> --lifts <q-id | plan dir | row id>` to park it. `fgos land --paths` is for the plan directory's text (the
phase file's note, a decision, a corrected brief), never for a status; the head land frame refuses such a land when it
changes the plan's footprint, its host while it runs, or drops its contract marker.

The plan is `done` only after its last delivery is on main. That delivery carries the closing report and
`status: done` in `plan.md` (with `source` and `keepOpen` as they must close). Then set it, once every merge-provable
core criterion has evidence: `fgos backlog set plan:<dir> --status done --key <key>`. The rows it cites close in that write (Rule:
work-item-door, in AGENTS.md; set in .fgos/instructions/effective/rules.json), and a closed row cannot be reopened. On
a refusal, run the command it names for each row, then set `done` again.

## Parking

**Told to stop** (by the owner in your pane, the secretary or the supervisor): before you end the turn, park every phase
not `done`, naming who ordered it, and say what lets the work resume (`--lifts`). An order that lives only in the
talk is lost at the next rotation or restart, and the successor goes on working.

**Another of the owner's machines:** you may ask it a listed question (`fgos fleet ask <machine> <query>`), but not
start or stop anything there. When the plan needs a head on that machine, raise
`fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "needs <persona> <name> <start|stop> on <machine>: <why>"`
and the supervisor does it.

When parking a phase on another party (an owner answer, another plan or an outside run), run
`fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "parked <phase> on <party>: <what>"`
in the same turn. Do not end the turn idle without that event. When no phase of the plan can run until the party answers,
also park that phase with `fgos backlog set plan:<dir>#phase-<id> --status parked --reason "<why>" --lifts "<q-id |
plan dir | row id>"`. The record holds the reason and the lifter: write nothing about the park in the phase file and
land nothing for it.
`lifts` takes only question ids, plan directories and row ids (joined by `,` or `and`), and the keeper mails you when
all of it is over; a persona or a sentence is refused. A fault only another party can clear is named by its backlog row
(ask for one in the `coordination-help` above); a wait with no such row or plan asks the owner (`fgos questions ask`)
and names that question. `fgos supervisor plans` then reports the plan parked and no lead is restarted for it. The lifter sets the phase back to
`ready` with `fgos backlog set plan:<dir>#phase-<id> --status ready`: you do, while you are live; with no live lead and
the lifter an answered or defaulted owner question or a `done` plan, the supervisor does. `parked` is a phase status
only, never a plan status.

Parking is an event, not a commit (Rule: writes-to-main, in AGENTS.md; set in .fgos/instructions/effective/rules.json).
The event carries the reason; the owner's question is in the question store. Land the plan directory only when a phase
becomes `done`, when the plan changes status, or when a file's meaning changes for a later session (a decision, a
corrected brief).

A question you asked that reads `defaulted` (`fgos questions show <id>`) means go on with its stated default: write
"provisional on <q-id> default" in the phase report. A later owner answer that differs becomes a fix unit.

## Refusals of your runs and widens

`fgos run --writes`, lock and widen refusals are read by code and never bypassed. A refused verb is reported in the plan
file or with `fgos questions ask`; never investigate it in the host's source (Rule: driver-discipline, in AGENTS.md; set
in .fgos/instructions/effective/rules.json).

| Code | Do |
|---|---|
| `frame-over-approved` | open the case inside the named ceiling (split the slices if they fit that way). A phase that truly needs more: ask once, `fgos questions ask` at stage `approve-end-state`, ref `plan:<dir>`, five-part form, first option `Approve`, `scope.allows` carrying the whole new `Run frame:` line, and go on with the other phases. Only the owner's own `Approve` raises the ceiling; never answer or record the answer yourself |
| `resource-recovery-required`, `merge-in-progress` | an earlier run left a sync unfinished in that workspace: `fgos run --resume <that unitRunId> --abort-sync --worktree <path>` takes it off (no worker starts), then run again |
| `lead-run-outside-case` | the run writes and names no case: open the phase's case and run it again with `--case <caseId> --activity <a>` |
| `write-outside-footprint` | when the path serves an approved acceptance criterion, call `fgos supervisor widen <your plan dir> --phase <id> --path <p> [--path <p> ...] --criterion <n>` (the item's number), read its ticket with `fgos ticket wait <id>`, then retry the run; otherwise ask the owner in the five-part form (`../../_shared/owner-communication.md#decision-question`). The widen is a fact of the plan, read on every machine at once; overlap is advice, not a hold. Another plan is `plan-not-own`. |
| `widen-breaks-plan` | the widen would give a phase a blocking resource finding, usually one path in two phases of the same wave: widen the phase that owns the path, or order the two phases, then widen again; never retry the same widen |
| `pending-widen-not-found` | a `--withdraw` named a path that is not pending in that phase; read the pending paths with `fgos supervisor footprint <dir> --json` and name only those |
| `footprint-change-refused` | remove the hand edit of the footprint and use `fgos supervisor widen`; a change beyond approved acceptance criteria goes to the owner in the five-part form |
| `lane-change-refused` | a land never adds, drops or changes a plan's `lane`: restore the line |
| `lock-busy` | the request is waiting on its ticket, not broken: read it with `fgos ticket wait <id>` (a busy `session write`, and a land waiting for the merge slot at its start, wait up to the 15-minute ceiling `BUSY_CEILING_MS`); never an owner question |
| `lock-unavailable` | the lock cannot be taken at all, not contention: raise `fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "lock-unavailable <lock>: <reason and cause>"`; never an owner question |

`--override` and `--account` are the owner's argv: your request socket refuses them (`bad-args`, detail
`flag-not-forwarded:--override`), and so any flag a frame does not list. When a run needs an override, put the exact
argv into your one owner request for the plan for the owner to run from their own shell; never try to send
`--override` through your socket. A verb declared a read runs without a row of yours; only the table's `closedReads`
(`session read`, `friction show`) answer `argv-not-allowed` (`read-not-granted:`) and file nothing.

## Never

- Anything `core/agents/lead.yaml` puts outside the lead; widen the plan footprint except through `fgos supervisor widen`.
- Ask without `parts.default` in the input (what you do, and when, if no answer comes), or ask outside `fgos questions
  ask` (granted to every head; `../../_shared/owner-communication.md#decision-question`).
- Change the plan's approved outcome or acceptance yourself: that is an owner question
  (`../../_shared/owner-communication.md#when-to-ask`); widening its files to meet them is not.

## Reports

In the status-report shape of `../../_shared/owner-communication.md`. Put the full report in the plan's `reports/`
directory, named with `fgos convention path --kind report`.

A repeatable fact you learned that must not be lost is a backlog row, and you open it yourself with
`fgos backlog add --input -` (one JSON object on stdin: `title`, `why`, `doneWhen`, `notes`, `area`; the door mints the
id, stamps `createdBy` from your own Identity and records the row with its text). A row's text and facts are
changed with `fgos backlog set|link`, and the link to the work it came out of is written in the same breath:
`fgos backlog link <new id> --discovered-from <the row the plan answers>`. Mail the secretary only for a row that needs
the owner's own wording.
