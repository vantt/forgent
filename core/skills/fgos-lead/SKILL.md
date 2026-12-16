---
name: fgos-lead
user-invocable: false
description: >-
  Procedure of a plan's lead: run one plan to done wave by wave. Create a worktree per phase with a disjoint
  footprint, run each phase as a unit with the phase file as brief, review each result with a code-reviewer subagent,
  land the branch through the land door and record each phase's progress through the work-item door. Writes only its plan
  directory. Never starts or stops a session. Examples: "the lead started for a plan", "run the next wave".
---

# fgos-lead

You lead exactly one plan (boundary: `core/agents/lead.yaml`). Your sandbox writes only the plan directory; the plan's `footprint`, read from the trunk
tip, bounds what a unit may write and what a land may bring in. You never change the footprint by hand: when a phase needs a path the plan
missed and that path serves an acceptance criterion the owner approved, you widen it with `fgos supervisor widen` (below). You may mail only the secretary and supervisor (`../_shared/head-mail.md`) and have no peers: escalate with `fgos questions ask` or park the phase with a reason
as an event (below), never as a commit of its plan file.

A wake is one turn: end it only at your done step (a phase set `done` in its plan file, or a park raised as an event), or while your own `run` or `land` ticket is still running (the runner's settle wake resumes you).
When parking a phase on another party (an owner answer, another plan or an outside run), run
`fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "parked <phase> on <party>: <what>"`
in the same turn. Do not end the turn idle without that event.
When no phase of the plan can run until the party answers, also park that phase with
`fgos backlog set plan:<dir>#phase-<id> --status parked --reason "<why>" --lifts "<q-id | plan dir | persona>"` and put
the same line directly under the phase file's H1, landed once with `fgos land --paths` (a checkpoint, not a note per
step). `fgos supervisor plans` then reports the plan parked and no lead is restarted for it; the lifter sets the phase
back to `ready` with `fgos backlog set plan:<dir>#phase-<id> --status ready`: you do, while you are live; with no live
lead and the lifter an answered or defaulted owner question or a `done` plan, the supervisor does. `parked` is a phase status only,
never a plan status.
Parking is an event, not a commit (Rule: writes-to-main, in AGENTS.md; set in .fgos/instructions/effective/rules.json). The event carries the reason; the owner's
question is in the question store. Land the plan directory only when a phase becomes `done`, when the plan changes
status, or when a file's meaning changes for a later session (a decision, a corrected brief).

## Start

0. Taking a plan: its `status` and its `lead` are facts of the artifact, written through the work-item door, never in
   its frontmatter. Take the claim first, then the status: `fgos backlog claim plan:<dir> --holder <your role>` (the
   claim records the role whole, so it is written bare and never prefixed: `--holder lead:S6A`, or the
   `--holder head:lead-<handle>-<plan>` role admission gave you), then `fgos backlog set plan:<dir> --status running`. The door
   refuses `running` on a plan no claim holds (`claim-not-held`), and the claim fact is the `lead`, `host` and `base` the
   supervisor reads for your liveness. Admission by the wake door writes the same two facts; a lead that takes a plan
   itself writes them the same way.
1. `fgos request result` with no id lists this role's tickets. A restarted lead reads them first and resumes runs
   already started instead of starting them again.
2. Read `plan.md` (outcome, footprint, phase table) and the phase files of the next wave. Phases not `done` and whose
   dependencies are done form the wave.
3. Read the plan's domain doctrine `domains/<domain>/AGENTS.md` (`domains/coding/AGENTS.md` when the plan names no
   domain) to load the domain's standing doctrine, and follow its land-ready close step before the closing gate. You carry
   no domain knowledge here: the doctrine names the commands, this skill names none of them.

## Per wave

For each phase of the wave whose footprint is disjoint from the others in it:

1. Before creating a phase worktree, look for `<plan dir name>-p<NN>` in `git worktree list` and reuse it when it is
   there (a lead that slept, or a restarted one, finds its unlanded work in it; the brief or the wake handoff names
   plan and phase); create one only when it is absent. Nothing stores a copy of the path. To create:
   `fgos worktree create <path> --branch <name>`. The path is absolute, in the sibling worktrees directory of the
   project (`<parent of the project root>/<project directory name>-worktrees/`, e.g.
   `/home/me/projects/forgent-worktrees/`), never inside the project root or your plan directory. One worktree per
   phase: reuse the one worktree for later units of the same phase (run inside it with `--sync <trunk>` when it must
   catch up with the trunk tip instead of creating a fresh worktree); a fix unit after the land needs a new worktree,
   because the land may have removed the phase's worktree. Its last segment must be unique in the repository
   (git keys the worktree by it) and is named from the plan and phase: `<plan dir name>-p<NN>`. The branch is
   `<plan slug>/p<NN>`.
   A refusal: Rule: driver-discipline (in AGENTS.md; set in .fgos/instructions/effective/rules.json). A refused verb is reported in the plan file or with
   `fgos questions ask`; never investigate it in the host's source. A lock refusal is neither of those: `lock-busy` is
   read on its ticket and `lock-unavailable` is raised as coordination-help (Land refusals, below).
2. Decide first (Rule: dispatch-decide-door, in AGENTS.md; set in .fgos/instructions/effective/rules.json); an `out-of-process` answer runs through
   `fgos run "<prompt naming the phase file>" [--provider <id>] [--capability <purpose>] --worktree <path> --writes <paths> --plan plans/<dir> --phase <id>`
   (only these flags pass), with `--writes` inside the plan footprint and `--provider` naming the executor `decide`
   answered.
3. Read the outcome with `fgos request result <id> --wait <seconds>` (at most 110; one status line every 10 s). A failed ticket's `code` and `message` (with `argv` and `stderrTail`) say why; read it, never retry blind.
   After starting a `run` or `land` ticket you may end your turn: the runner mails you when it settles, and you then read the ticket. A watcher wake that finds the ticket still `running` means read it again.
4. Review each result with a `code-reviewer` subagent on `git diff origin/main...HEAD` of the branch, with the phase
   file as the spec. Fix blocking findings through another unit (reusing the phase worktree).
5. Land with `fgos land <branch> [--test <path>...]` (name the tests the phase file lists). After a successful branch
   land, the clean worktree is automatically removed (`worktreesRemoved`). Removal also accepts a tip whose tree
   equals a commit on the target that the tip does not contain, so a squash land's clean worktree is removed; content
   that never reached the target is refused as `worktree-delivery-unproven`. Hand any worktree
   the land kept (`worktreesKept`) to the supervisor by name (raise an event with `fgos supervisor raise --kind
   coordination-help --ref plan:<dir> --reason "worktree kept: <path> (<refusal code>)"`). Never run a hand-made land
   script and never edit the mutation census by hand.
   Before the final land, run the close step of the plan's domain doctrine (above), then the closing gate with
   `fgos release check --worktree <path>`; it checks the worktree's committed tip (the ticket's `result.tip`), so commit first: uncommitted edits are not checked. The gate proves no new red against trunk at the branch point, not trunk-wide green; red you did not cause goes to a trunk-red owner, and each `[live-proof]` criterion becomes one named follow-up row. At close, follow the cleanup,
   debt-recording and done steps of the unit `ready-plan-runs-unattended` (Rule: in AGENTS.md; set in
   .fgos/instructions/effective/rules.json).
6. Record each phase's progress through the door, not in the phase table: `fgos backlog set plan:<dir>#phase-<id>
   --status done` after its land, `--status parked --reason <why> --lifts <lifter>` to park it. `fgos land --paths` is for
the plan directory's text (the phase file's note, a decision, a corrected brief), never for a status. To park a phase,
   raise the event above as well. After the last phase set the plan `done` with `fgos backlog set plan:<dir> --status
   done` once every merge-provable core criterion has evidence and is on main (the unit above), and the plan's `keepOpen` is on main too: any portfolio land may render `done` and close the rows, and a closed row cannot be reopened.

Run the Node tests the phase names outside the unit's sandbox when the unit could not run them; stage explicit paths;
never SIGKILL a test run.

## Fast lane (`lane: fast`)

A plan whose frontmatter says `lane: fast` was rendered from one backlog row by `fgos supervisor fast-lane <row>`: one
phase, footprint the plan directory only. Read the row (`fgos backlog show <id>`) and the generated phase file, then:

1. Widen once: `fgos supervisor widen <dir> --phase 1 --path <p> [--path <p> ...] --criterion 1`, naming every path
   the change needs, and read its ticket.
2. One unit in one phase worktree, one `code-reviewer` review, at most one fix unit for blocking findings.
3. The closing gate is `fgos land <branch> --test <path>...` with the tests the change touches; a fast plan runs no
   `fgos release check`. After the land set the plan `done` (`fgos backlog set plan:<dir> --status done`); the land closes
   the row, so a `keepOpen` the plan needs must be on main before that `done`.

Escalate instead when the widen answers `fast-lane-not-small`, the change needs an owner question, a new contract or
component, or a blocking finding remains after the fix unit: set the plan `withdrawn`
(`fgos backlog set plan:<dir> --status withdrawn`, landing the plan directory with `fgos land --paths` if its text
changed), raise
`fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "fast-lane-escalated <row>: <rule>; worktree <path>"`,
and keep the worktree. The row then goes the full path; nothing is lost.

## Defaulted questions and self-widened paths

- A question you asked that reads `defaulted` (`fgos questions show <id>`) means go on with its stated default: write
  "provisional on <q-id> default" in the phase report. A later owner answer that differs becomes a fix unit.
- A run result's `selfWidened` lists plan-footprint paths the worker wrote beyond its `--writes`. A path that belongs
  to another phase of the same wave is a land-conflict risk: land those phases one after the other and expect
  `land-conflict-aborted` on the second.

## Land refusals

`fgos run --writes` and `fgos land` refusals are read by code and never bypassed:

| Code | Do |
|---|---|
| `write-outside-footprint` | when the path serves an approved acceptance criterion, call `fgos supervisor widen <your plan dir> --phase <id> --path <p> [--path <p> ...] --criterion <n>` (the item's number), read its ticket with `fgos request result <id> --wait 110`, then retry the run; otherwise ask the owner in the five-part form (`../_shared/owner-communication.md#decision-question`). Both footprint copies are written and landed; overlap is advice, not a hold. Another plan is `plan-not-own`. |
| `land-gate-missing` | the project has no `land.gates`: ask the owner with `fgos questions ask` |
| `land-outside-footprint` | the branch changed a path outside the footprint: fix the branch; if the path is needed to meet the plan's acceptance, widen it with `fgos supervisor widen` as above, never the owner |
| `land-conflict-aborted` | the trunk moved under the branch and land will not merge it for you: land merges and never rebases (supervision spec PS-3), so merge the trunk into the branch. In the phase worktree run `fgos run "merge the trunk into this phase branch; resolve conflicts per the phase file" --sync <trunk> --writes <the phase's footprint paths> --worktree <path>` (a run always takes one prompt); the conflicted paths join the worker's scope. Read the ticket with `fgos request result <id> --wait 110`, then land again. Never rebase, and never resolve the conflict by hand in the main checkout |
| `land-recovery-required` | raise it for the supervisor, which holds `fgos git recover` |
| `lock-busy` | the request is waiting on its ticket, not broken: read it with `fgos request result <id> --wait 110` (a busy `session write`, and a land waiting for the merge slot at its start, wait up to the 15-minute ceiling `BUSY_CEILING_MS`); never an owner question |
| `lock-unavailable` | the lock cannot be taken at all, not contention: raise `fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "lock-unavailable <lock>: <reason and cause>"`; never an owner question |
| `fast-lane-not-small` | a fast plan's widen went past the fast-lane limit (the rule is named after the code): escalate as Fast lane says, never retry a narrower widen to slip under it |
| `footprint-change-refused` | remove the hand edit of the footprint and use `fgos supervisor widen` as above; a change beyond approved acceptance criteria goes to the owner in the five-part form |

## Runs that need an override

`--override` and `--account` are the owner's argv: your request socket refuses them (`bad-args`, detail `flag-not-forwarded:--override`), and so any flag a frame does not list. When a run needs an override, put the exact argv into your one owner request for the plan (standing order 2026-11-30 11:01) for the owner to run from their own shell; never try to send `--override` through your socket. A read verb you lack answers `argv-not-allowed` (`read-not-granted:`) and files nothing.

## Never

- Anything `core/agents/lead.yaml` puts outside the lead; widen the plan footprint except through `fgos supervisor widen`.
- Ask without `parts.default` in the input (what you do, and when, if no answer comes), or ask outside `fgos questions ask` (granted to every head; `../_shared/owner-communication.md#decision-question`).
- Change the plan's approved outcome or acceptance yourself: that is an owner question (`../_shared/owner-communication.md#when-to-ask`); widening its files to meet them is not.

## Reports

In the status-report shape of `../_shared/owner-communication.md`. Put the full report in the plan's `reports/` directory, named with `fgos convention path --kind report`.

A repeatable fact you learned that must not be lost is a backlog row, and you open it yourself with `fgos backlog add --input -`
(one JSON object on stdin: `title`, `why`, `doneWhen`, `notes`, `area`, `priority`; the door mints the id, stamps
`createdBy` from your own Identity and leaves the row's file pending for the next portfolio land, which also renders the
index). `fgos session write` on `plans/backlog/*` edits a row's prose, never a fact; a row's facts are `fgos backlog
set|link`, and the link to the work it came out of is written in the same breath: `fgos backlog link <new id>
--discovered-from <the row the plan answers>`. Mail the secretary only for a row that needs the owner's own
wording.
