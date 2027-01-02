---
name: fgos-workflow
user-invocable: false
description: >-
  The doctrine about workflow files and the engine that reads them, for every
  domain: find the workflow of a piece of work, choose the next activity,
  dispatch it, verify the evidence, read a refusal, answer a gate and close the
  case; and the syntax and quality standard of a workflow file. Use whenever a
  session coordinates work through `fgos run` or `fgos workflow`, or writes or
  judges a workflow file. It carries no domain expertise: how to do the work
  well is in the skill the workflow names.
---

# fgos-workflow

One doctrine about the workflow system, in three parts:

| Part | Where | Open it when |
|---|---|---|
| Operating a workflow by the engine | this file | any time you coordinate work |
| Syntax of a workflow file and of the route table | [`references/definition-syntax.md`](references/definition-syntax.md) | you write or change either file, or you read a key or a refusal of the loader that this file does not explain |
| Quality standard of a workflow file | [`references/quality-standard.md`](references/quality-standard.md) | you write, change or judge a workflow file |
| Leading one plan | [`references/leading-a-plan.md`](references/leading-a-plan.md) | you are the lead of a plan: claim, tickets, cases and dispatch, progress, parking, widening, refusals of your runs, reports |

A lead never implements a phase itself, never widens a footprint by hand, never changes an approved outcome or
acceptance, and never ends a turn idle without the event that says why.

A workflow states what is allowed and records progress; you choose the order. A sentence that stays true under another
workflow belongs here; one that does not belongs in that workflow's file, its task-specs or its skill.

## 1. Find the workflow of a piece of work

1. **Route table.** `workflowFor` in `domains/<domain>/registry.yaml`, keyed by work type, then by
   `<artifact>:<status>`: the latest artifact the item reached. The work type's own row wins over the `*` row. A row
   gives `should` (the default), `mayInstead` and a `reason`; `none` means no next workflow.
2. **Workflow**, `<domain>/<name>`: `fgos workflow show <id>` prints the one in force, its route rows included. A
   definition of the project wins over one the installed release ships. Follow what it prints; only whoever changes a
   workflow opens its YAML, and compiles it. A confined unit seat can run `show` and `compile --loosened-by` itself, so
   a unit's brief names the workflow id and need not carry its text.
3. **What it names.** Each operation names a task-spec (`domains/<domain>/task-specs/` or `core/task-specs/`: what goes
   in, what comes out, the gates), skills (how to do it well) and a role; `runner` says who runs the workflow: a head
   persona (`kind: role`) or units on the case engine (`kind: case`). Read the task-spec and the skill before the
   activity.

When a session runs the stage and it has no case, nothing holds it to the milestones: read them and follow them, and
read the `variants` of the work item's type at each decision point. A variant replaces that row's routes and reason.

A workflow that is named directly (a discussion preset, a plan's guide, a units file) needs no route table: start at
step 2.

## 2. The loop

```text
observe -> choose -> dispatch (naming the case) -> verify -> disposition -> adapt -> close or continue -> record
```

**Observe.** Derive state only from the inspection doors, never from chat, memory or an old assumption; a fresh session
must resume from the status and the continuity artifact alone.
- A case: `fgos workflow status <caseId>` (`--json`: `data.case`). Milestones with the digest of their subject
  (`achieved`, `stale`, `blocked`, `unreached`), eligible activities, listed routes and the unlisted path, frame left,
  open gates, live reservations, bindings, `closable`. In a conductor case `running` means a reservation is live; there
  is no process to wait for.
- A single `fgos run` Unit: its record under `.fgos/assignments/<unitRunId>/`.

**Choose.** Eligible is not mandatory. A decision point's routes are `should` (deviate with a reason), `may-instead`
(an allowed alternative) and `unlisted` (anything else, with a recorded reason, unless the point is closed to listed
routes). Entry milestones, consent bound to the approved artifact, disjoint writes, the approved frame and the
seat-launch ceiling belong to the harness, which admits or refuses by name at dispatch. Never ask a person to choose a
route the guide already permits (Rule: product-priority-order, in AGENTS.md; set in
.fgos/instructions/effective/rules.json, priority 2).

**Dispatch.** Run `fgos dispatch decide` first: Rule: dispatch-decide-door (in AGENTS.md; set in
.fgos/instructions/effective/rules.json). When the work belongs to a case, name it, read-only Units included:
- `fgos run "<prompt>" --case <caseId> --activity <activityId> [--route should|may-instead|unlisted] [--reason <text>]
  [--writes <paths> --worktree <path>]`: one Unit. `--activity` is required with `--case`. A read-only run that names no
  case is standalone and uncounted; a run that writes needs a worktree no case owns, or the case's authority.
- `fgos workflow start <workflow>|--units <file>`: planned work, one step per Unit. A child run under your conductor
  case adds `--case <parentCaseId>` (its frame is charged to the parent first). `fgos workflow resume` and
  `fgos workflow answer` continue it. `--frame` at start narrows the guide's frame and never widens it.
- Parallel work needs no declaration: dispatch Units with disjoint write scopes.

**Verify.** Inspect the declared output yourself before accepting a result, and never accept a caveated one. A writing
Unit's worker never commits: after a passing round the runner commits the paths inside `--writes`, and
`data.results[-1].commit` says what it did (`committed`, `no-changes` or `failed` with a reason). `no-changes`,
`failed`, or a non-empty `outOfScope` or `needsWrites` is yours to handle: widen the writes and run again, or park.
**Disposition.** Every finding is `accepted`, `rejected` or `deferred`, and an accepted one needs an independent
recheck. Both: Rule: driver-discipline (in AGENTS.md; set in .fgos/instructions/effective/rules.json).

**Adapt.** Revise and recheck within the pattern's rounds and the frame. `fgos workflow resume` reruns a step that failed
on infrastructure (execution-failure, not started, no settled seat verdict) once per call, as a fresh admitted Unit run
(a writing unit in its recorded worktree and branch). A verdict (findings, refusal, out-of-scope write) is terminal:
resume refuses it by name, `nothing-to-resume: step <id> ended <outcome>`, and an answer never reopens a step. There is
no automatic retry beyond the Execution Core's one lost-brief retry.

**Planned work (a Playbook or `--units`) is detached.** `fgos workflow start`, `answer` and `resume` return at once; that
output is not the result. A conductor case returns its state instead: there is nothing to wait for, you dispatch the next
activity. Poll `fgos workflow status <workflowRunId>` until the run is completed, failed or parked at a gate
(Rule: run-door-contract); `--foreground` waits in place instead.

**Close or continue.** Closing is your decision, never automatic for a conductor case: `fgos workflow close <caseId>`
when every declared step has settled, its closure milestones hold, every finding has a disposition and each accepted
one is rechecked, and no consent gate is parked. The door refuses (`close-refused`) only a closed case, a stale closure
milestone and a parked consent gate; the rest it does not check, so you do, and you never call it as a probe. A Playbook case closes itself when it completes with a
pass; a failed, blocked or parked case stays open.

**Record** the case id, verified run ids, dispositions, deferred items and why the case closed in the continuity artifact
your task names, then report the result, before ending the turn.

## Phases and the person

A domain's phases are the workflows its routes lead an item to; nothing else declares them, and the allocator places each
one. A workflow says whether its phase needs a person with the top-level `person` key: `during` (worked on together) or
`after` (its result waits for them); left out, it needs only a machine (`references/definition-syntax.md`).

## 3. Refusals

A refusal is an answer: Rule: driver-discipline (in AGENTS.md; set in .fgos/instructions/effective/rules.json). Read its
code and condition, observe again, then change the proposal or stop.

| Code | Read it as |
|---|---|
| `entry-milestone-unmet` | run the activity that produces the milestone first, or the one that renews a stale subject |
| `writes-overlap` | a live reservation holds a path: narrow the writes or wait for it |
| `frame-exhausted`, `seat-launch-ceiling-exceeded` | the approved frame is used up: stop; a wider one is a new proposal to the owner |
| `consent-missing` | the gate has no grant for this subject at its current digest; only the owner gives it |
| `case-advance-busy` | another writer holds the case: retryable, run the same call again after it |
| `case-closed` | nothing more is admitted to this case |
| `close-refused` | the reasons name the stale closure milestone, the parked gate or the earlier close: resolve that one |

## 4. Case boundaries

- A Playbook case is advanced only by its own proposer. Never admit into it with `--case`, and a worker inside a
  Playbook Unit never calls a door naming that case. Both are refused.
- A conductor case (a guide with its own activities) has no process: nothing advances unless you dispatch.
- A worker confined to a sandbox never dispatches a writer. It asks the conductor, who dispatches it.
- Edits made in your own session (Edit, Write, a subagent) are outside the ledger; the case does not see them. The
  approve door still guards landing.

## 5. Gates and asking a person

A step with a human gate parks the run with its question. Gather every open question of every parked step into one
batch, each as the decision question of `../_shared/owner-communication.md#decision-question`. Record each answer with
`fgos workflow answer <workflowRunId> --step <stepId> --answer "<text>"`; a consent gate releases only with
`--approve`. A Playbook or `--units` run then resumes by itself; in a conductor case you dispatch the next activity.

Otherwise ask only when the case cannot go on without a person: a consent gate the guide marks human, an ambiguity about
the request itself, a change to the approved goal (`../_shared/owner-communication.md#when-to-ask`), or repeated
refusals across distinct approaches. A single refusal is not one. Work that does not depend on the question goes on.
