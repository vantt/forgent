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
   Then read `fgos backlog show <row>` of each source row the supervisor did not already decide: keep a proposed edge
   with `fgos backlog link <row> --accept --<relation> <id> --evidence "<why>"` or drop it with `--remove`; a `stale`
   proposal is re-read first. Never write a blocking edge without `--proposed`.
1. `fgos request result` with no id lists this role's tickets. A restarted lead reads them first and resumes runs
   already started instead of starting them again.
2. Read `plan.md` (outcome, footprint, phase table) and the phase files of the next wave. Phases not `done` and whose
   dependencies are done form the wave.
3. Read the plan's domain doctrine `domains/<domain>/AGENTS.md` (`domains/coding/AGENTS.md` when the plan names no
   domain) to load the domain's standing doctrine, and follow its pre-land verification before every branch land. You carry
   no domain knowledge here: the doctrine names the commands, this skill names none of them.

## Per wave

The plan integrates on one **plan branch**, `<plan slug>/plan`, checked out in one plan-branch worktree
`<plan dir name>-plan` that you create once, before the first wave. A phase never lands on the target by itself: the
plan branch lands at a land point (step 5), and pushing the plan branch after each merge into it is what makes a
finished phase durable. A **sequential** phase (one that cannot start before the previous one ends) runs in the
plan-branch worktree, one commit per phase, with no worktree of its own. The **parallel** phases of one wave (disjoint
footprints) each run in their own worktree and branch, forked from the plan branch tip. A plan with one phase (a fast
plan included) needs no separate plan branch: that phase's branch is the plan branch.

1. Before creating a worktree, look for it in `git worktree list` and reuse it when it is there (a lead that slept, or
   a restarted one, finds its unmerged work in it; the brief or the wake handoff names plan and phase); create one only
   when it is absent. Nothing stores a copy of the path. The plan-branch worktree is `<plan dir name>-plan` on branch
   `<plan slug>/plan` (`fgos worktree create <path> --branch <plan slug>/plan --base <target>`); a parallel phase's is
   `<plan dir name>-p<NN>` on branch `<plan slug>/p<NN>` (`fgos worktree create <path> --branch <plan slug>/p<NN> --base
   <plan slug>/plan`). The path is absolute, in the sibling worktrees directory of the project
   (`<parent of the project root>/<project directory name>-worktrees/`, e.g. `/home/me/projects/forgent-worktrees/`),
   never inside the project root or your plan directory. Its last segment must be unique in the repository (git keys the
   worktree by it). Reuse one worktree for every unit of the same phase.
   A refusal: Rule: driver-discipline (in AGENTS.md; set in .fgos/instructions/effective/rules.json). A refused verb is reported in the plan file or with
   `fgos questions ask`; never investigate it in the host's source. A lock refusal is neither of those: `lock-busy` is
   read on its ticket and `lock-unavailable` is raised as coordination-help (Land refusals, below).
2. **Run each phase inside a workflow case (one harness).** A run of yours that writes and names no case is refused
   `lead-run-outside-case`; a read-only run needs none. Per phase worktree (a case is bound to one worktree):
   write the phase's slice list into your plan directory and run
   `fgos workflow propose --slices plans/<dir>/<slices file> --plan plans/<dir>/plan.md --worktree <phase worktree> --branch <phase branch>`
   (fields: `../fgos-cook/references/propose.md`). A `lane: fast` plan asks nothing here: its frame is approved at
   admission (Fast lane, below). For every other plan the owner approves the mapping and frame once per plan: put the
   first wave's proposals in one approval question (`fgos questions ask`, five-part form); a later proposal whose frame
   fits the approved one needs no new question, and one past it is a deviation: stop and raise it, never widen the
   frame yourself. After the approval run the proposal's `commands` in order: reuse the worktree when it exists,
   `fgos workflow start <guide> --request <r> --frame <f> [--inherit <case>] --worktree <phase worktree>` (its
   `workflowRunId` is the case id; `--inherit` when the proposal offers it), then each slice. `--inherit` takes over
   only `decisions-locked` and `plan-validated` from a closed case of the same guide, request and base commit, so its
   judge and validate are not run again; it carries no owner approval (the frame approval above stays your one
   question per plan). The source must be closed (`inherit-source-open`), so a phase case never inherits from a
   sibling still open, and a phase worktree branched after a merge moved the plan branch starts on another commit and
   gets no offer. **Every phase goes to a worker; you never implement, test or edit a phase's files yourself.** Its
   capability is the phase file's `Capability:` line: pass it to `fgos dispatch decide --for <capability>` and to
   `fgos run --capability`. The executor is only what `decide` answered (tier and family come from that capability's
   pool through `bind()`); never pin one of your own choosing. Decide first (Rule:
   dispatch-decide-door, in AGENTS.md; set in .fgos/instructions/effective/rules.json); an `out-of-process` answer runs
   the slice's printed line,
   `fgos run "<prompt naming the phase file>" --case <caseId> --activity <a> [--route <r>] [--reason <text>] [--rigor <r>] [--pattern <p>] [--input <files>] [--provider <id>] [--capability <purpose>] --worktree <path> --writes <paths> --plan plans/<dir> --phase <id>`
   (only these flags pass; your socket never carries `--verify`, whose shell command would run outside your cage, so
   drop it from the printed line and prove the slice by the gate and the phase verification below), with `--writes`
   inside the plan footprint and `--provider` naming the executor `decide` answered. End each phase's case with its
   printed `fgos workflow gate <caseId> --worktree <path> --writes <paths> --capability <c>` (a ticket) and read
   `fgos workflow status <caseId>`. Every later writing run of the phase (a fix, the merge into the plan branch, a
   refresh) names a case too, with the activity `fgos workflow status` lists as eligible (`fix-verify-red`,
   `integrate`). Cases are machine-local and do not travel with a claim advanced to another machine
   (`fgos backlog claim --advance`): a successor lead there proposes its own cases.
3. Read the outcome with `fgos request result <id> --wait <seconds>` (at most 110; one status line every 10 s). A failed ticket's `code` and `message` (with `argv` and `stderrTail`) say why; read it, never retry blind.
   After starting a `run` or `land` ticket you may end your turn: the runner mails you when it settles, and you then read the ticket. A watcher wake that finds the ticket still `running` means read it again.
4. Review each result with a `code-reviewer` subagent on the phase's own diff (`git diff <plan slug>/plan...HEAD` of a
   parallel phase's branch, the phase's commit on the plan branch for a sequential one), with the phase file as the
   spec. Fix blocking findings through another unit (reusing the phase worktree). When a parallel phase passes the
   phase verification its domain doctrine names and its review, merge its branch into the plan branch (a unit in the
   plan-branch worktree), remove its worktree at once (`fgos worktree remove <path> --delivered-to <plan slug>/plan`),
   and push the plan branch (`fgos plan-branch-push`, which sends only your own `<plan slug>/plan`, with a lease on
   the tip you last saw; a refusal means the remote moved: fetch, rebase, push again). After a wave, the plan branch carries the integration verification of
   `../_shared/plan-contract.md` section 4 on the combined tree.
5. **Land point.** The plan branch lands on the target with `fgos land <plan slug>/plan`, after the pre-land
   verification of the plan's domain doctrine (read at Start step 3) on the plan branch: the land door runs no check
   of its own, so that verification is what proves the branch. The default land point is the end of the
   last wave; you may land earlier at the end of a wave whose combined tree passes the closing gate and leaves the
   target coherent (no later wave must still change what this wave left half-done), and you say in your report which
   you chose and why. **Refreshing** the plan branch against the target is a step of the domain doctrine; its timing is
   yours: between waves and once before a land point, never while a parallel phase worktree of this plan is live (a
   phase branch never refreshes itself: it forks from the already refreshed tip). After a successful land the clean
   worktree is automatically removed (`worktreesRemoved`). Removal also accepts a tip whose tree equals a commit on the
   target that the tip does not contain, so a squash land's clean worktree is removed; content that never reached the
   target is refused as `worktree-delivery-unproven`. Hand any worktree the land kept (`worktreesKept`) to the
   supervisor by name (raise an event with `fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason
   "worktree kept: <path> (<refusal code>)"`). Never run a hand-made land script and never edit the mutation census by
   hand.
   Before the final land, the domain doctrine's pre-land verification ends with the closing gate
   `fgos release check --worktree <path>`; it checks the worktree's committed tip (the ticket's `result.tip`), so commit first: uncommitted edits are not checked. The gate proves no new red against the target at the branch point, not target-wide green; red you did not cause goes to a trunk-red owner, and each `[live-proof]` criterion becomes one named follow-up row; the closing report names its owner persona and its due instant (default: 24 hours after the release that carries the plan is activated), which the secretary writes on the row as `notBefore` and `waitingOn: owner:<persona>`. At close, follow the cleanup,
   debt-recording and done steps of the unit `ready-plan-runs-unattended` (Rule: in AGENTS.md; set in
   .fgos/instructions/effective/rules.json). A `[core]` criterion you cannot meet at close goes to the owner as a question
   to accept the close, asked with `stage: close` so the supervisor's moot drain spares it once the plan is `done`.
6. Record each phase's progress through the door, not in the phase table. When a phase's work starts, inline in your
   own session or as a unit, record `fgos backlog set plan:<dir>#phase-<id> --status running`; a phase lifted from
   `parked` back to `ready` records `running` again when it starts again. Its `done` is then the phase's end, and the
   pair is how phase time is read (`phase-time`). Record `fgos backlog set plan:<dir>#phase-<id>
   --status done` once the phase is merged into the plan branch and verified there, `--status parked --reason <why>
   --lifts <lifter>` to park it. `fgos land --paths` is for
   the plan directory's text (the phase file's note, a decision, a corrected brief), never for a status; the head land frame
   refuses such a land when it changes the plan's footprint, its host while it runs, or drops its contract marker. To park a phase,
   raise the event above as well. The plan is `done` only after its last land point is on the target: set it with
   `fgos backlog set plan:<dir> --status done` once every merge-provable core criterion has evidence and is on main (the
   unit above), and the plan's `keepOpen` is on main too.
   You hold no checkpoint grant: the supervisor's next `fgos backlog checkpoint` renders the plan `done`, closes the
   items it cites, writes pending widens into `plan.md` and lands them, and a closed row cannot be reopened.

Run the Node tests the phase names outside the unit's sandbox when the unit could not run them; stage explicit paths;
never SIGKILL a test run.

## Fast lane (`lane: fast`)

`fgos supervisor fast-lane <row>` now runs a small row itself, with no lead, and its closing record is already `done`.
This section is only for a `ready` or `running` `lane: fast` plan made before that, rendered from one backlog row: one
phase, footprint the plan directory only. Read the row (`fgos backlog show <id>`) and the generated phase file, then:

1. Widen once: `fgos supervisor widen <dir> --phase 1 --path <p> [--path <p> ...] --criterion 1`, naming every path
   the change needs, and read its ticket. A wrong widen still waiting is taken back with
   `fgos supervisor widen <dir> --phase 1 --path <p> --withdraw`.
2. One unit in one phase worktree, inside its case (Per wave, step 2), one `code-reviewer` review, at most one fix unit
   for blocking findings.
   The case frame is approved at admission (owner answer q-wwwuhluzns): propose the slice and open ONE case with
   `--frame dispatches=12,mutatingDispatches=3` plus the proposal's `seatLaunchesPerDispatch` and `rigorFloor`, the
   numbers the phase file states. Never ask the owner for the frame or for `validateApprove`. `workflow start` refuses
   `frame-over-fast-lane` above that frame or without both counts. A spent frame is `fast-lane-escalated` (below), never
   a second case.
   A `plan-validated` refusal `receipt-evidence-missing` names `evidenceGaps`: fix only those lines (the form is in
   `domains/coding/task-specs/validate-plan.md`) and rerun once; it is a shape refusal, never a finding about the plan.
3. The closing gate is the domain doctrine's pre-land verification without its closing gate step, then
   `fgos land <branch>`; a fast plan runs no `fgos release check`. After the
   land set the plan `done` (`fgos backlog set plan:<dir> --status done`); the next checkpoint closes the row, so a
   `keepOpen` the plan needs must be on main before that `done`.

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
| `frame-over-fast-lane` | open the case with the frame the phase file states, each count named once (Fast lane) |
| `lane-change-refused` | a land never adds, drops or changes a plan's `lane`: restore the line |
| `lead-run-outside-case` | the run writes and names no case: open the phase's case (Per wave, step 2) and run it again with `--case <caseId> --activity <a>` |
| `write-outside-footprint` | when the path serves an approved acceptance criterion, call `fgos supervisor widen <your plan dir> --phase <id> --path <p> [--path <p> ...] --criterion <n>` (the item's number), read its ticket with `fgos request result <id> --wait 110`, then retry the run; otherwise ask the owner in the five-part form (`../_shared/owner-communication.md#decision-question`). Both footprint copies are written and landed; overlap is advice, not a hold. Another plan is `plan-not-own`. |
| `land-outside-footprint` | the branch changed a path outside the footprint: fix the branch; if the path is needed to meet the plan's acceptance, widen it with `fgos supervisor widen` as above, never the owner |
| `land-conflict-aborted` | the land door did not take the branch because the target moved and the branch no longer applies cleanly; it changes no branch for you. Bring the branch up to the target and redo the verification exactly as the plan's domain doctrine says (its pre-land verification), as a unit in the phase worktree: `fgos run "<bring this phase branch up to the target and re-verify per the domain doctrine; the phase file>" --sync <trunk> --writes <the phase's footprint paths> --worktree <path> --case <caseId> --activity fix-verify-red` (a run always takes one prompt and, when it writes, a case); the conflicted paths join the worker's scope. Read the ticket with `fgos request result <id> --wait 110`, then land again. Never resolve the conflict by hand in the main checkout. After two refusals of this code on one branch raise `fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "land-conflict-aborted twice: <paths>"` |
| `land-base-overlap` | the target changed, since the branch's base, a path the branch also changed (the detail names the paths and the target's commits); nothing was pushed. Bring the branch up to the target and redo the verification exactly as the plan's domain doctrine says, as a unit in the phase worktree as for `land-conflict-aborted`, then land again. After two refusals of this code on one branch raise `fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "land-base-overlap twice: <paths>"` |
| `land-recovery-required` | raise it for the supervisor, which holds `fgos git recover` |
| `lock-busy` | the request is waiting on its ticket, not broken: read it with `fgos request result <id> --wait 110` (a busy `session write`, and a land waiting for the merge slot at its start, wait up to the 15-minute ceiling `BUSY_CEILING_MS`); never an owner question |
| `lock-unavailable` | the lock cannot be taken at all, not contention: raise `fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "lock-unavailable <lock>: <reason and cause>"`; never an owner question |
| `widen-breaks-plan` | the widen would give a phase a blocking resource finding, usually one path in two phases of the same wave: widen the phase that owns the path, or order the two phases, then widen again; never retry the same widen |
| `pending-widen-not-found` | a `--withdraw` named a path that is not pending in that phase; read the pending paths with `fgos supervisor footprint <dir> --json` and name only those |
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
(one JSON object on stdin: `title`, `why`, `doneWhen`, `notes`, `area`; the door mints the id, stamps
`createdBy` from your own Identity and leaves the row's file pending until the next `fgos backlog checkpoint` renders
and lands it with the index). `fgos session write` on `plans/backlog/*` edits a row's prose, never a fact; a row's facts are `fgos backlog
set|link`, and the link to the work it came out of is written in the same breath: `fgos backlog link <new id>
--discovered-from <the row the plan answers>`. Mail the secretary only for a row that needs the owner's own
wording.
