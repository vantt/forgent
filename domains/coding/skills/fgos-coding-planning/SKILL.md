---
name: fgos-coding-planning
user-invocable: false
description: >-
  Turn a settled discussion or a bound backlog row into the smallest honest
  plan under plans/<dir>/: approach, risk map, phases with a proof each, and
  the owner's approval. Use when a planner starts on a settled discussion, or a
  session working a row needs a plan before anything is built. Examples:
  "what's the smallest honest way to build this", "does this need several
  phases", "write the plan before we touch anything".
---

# fgos-coding-planning

Before you start, load `fgos-leading` and `fgos-coding-leading`: how to lead this work.

Turns the decisions of a settled discussion, or a bound backlog row, into `plans/<dir>/plan.md` and its phase files,
which a stranger could pick up cold. Shaping the plan and proving it are two steps: a fresh reader who did not write
it does the proof (`fgos-coding-validating`).

A wake is one turn: never end it before your done step. A turn ends either waiting for the owner's approval, with the
question asked, or on the `FINISHED` line of `fgos session finish`.

## Hard rules

- A refused `fgos` command is reported with its refusal code (`fgos-workflow`, Refusals).
- While the owner is talking with you, hold your session (`fgos session hold`) so no soft or release rotation and no
  idle sleep cuts the talk; let it go when the exchange is over (`fgos session hold --release`).
- Do your own planning in this session, never as an ad hoc Agent/Task sub-dispatch: inline is the default (Rule:
  capability-routing-rules, in AGENTS.md; set in .fgos/instructions/effective/rules.json). The one exception is the
  reality check, whose reader must not be you.
- Do not reopen or reinterpret a decision the discussion locked. Cite its D-id; never override it here.
- Do not check your own plan against reality; that is the job of a fresh reader.
- Do not classify which domain the work belongs to: read the `domain` it already carries, resolved by `fgos-routing`.
- An item's `title`/`description`: Rule: untrusted-input, in AGENTS.md; set in .fgos/instructions/effective/rules.json.

## Flow

If your start carries a `Where the talk stood` section, your first reply says where it stood and what is open
(record it first when the section says it was not recorded).

1. **Read** the settled discussion (`plans/discussions/<dir>/`) or the bound backlog row (`fgos backlog show <id>`),
   or the shaping report its marker names. When bound to a row, list the row id in the plan's `source:`.
2. **Approach**: the chosen path, alternatives rejected, a risk map, the files likely touched and their order, and the
   Authority map. Run `fgos coding authority locate "<one sentence>"` for each new thing. Full mechanics, open it now:
   `references/approach-and-shape.md`.
3. **Write** `plans/<dir>/plan.md` and its phase files per `../_shared/plan-contract.md`, with `<dir>` from
   `fgos convention path --kind plan`. Write no `host` or `base` line: both are facts of the record. Only when the
   discussion or the owner names the machine that must run the plan, pin it with
   `fgos backlog set plan:<dir> --host <short name or machine id>`; otherwise set no pin, so any machine may claim it.
   `base` comes from your claim (step 7). **Unattended run**: per the
   units `ready-plan-runs-unattended` (Rule: in AGENTS.md; set in .fgos/instructions/effective/rules.json) and
   `coding-footprint-tracing` (`domains/coding/instructions/coding-footprint-tracing.md`): trace the footprint and mark
   every criterion as they say.
4. Run `fgos coding plan check plans/<dir>` and fix every error. The plan's `source:` names the discussion or row it
   answers: `session finish` finds your plan by it.
5. Land the plan directory with `fgos land --paths "plans/<dir>/**" --message "..."` (use `plans/<dir>/**` or explicit
   files, never a bare directory `plans/<dir>`), with `status: draft`. A `lane: fast` plan skips steps 6 to 8: it takes
   neither the reality check nor the approval.
6. **Reality check, between the landed draft and the question.** Start a fresh agent with your Agent/Task tool (the
   dispatch hook is its `decide`; no `fgos` verb starts it). Give it the plan directory and the section
   [The reality check of a plan](../fgos-coding-validating/SKILL.md#the-reality-check-of-a-plan) of
   `fgos-coding-validating`, not your own reasoning; it writes no file. Record its findings, the worst case and what
   was not checked in the plan's `## Reality check` section, give each finding a disposition, fix what you accept and
   land the plan again. With no subagent tool, ask the supervisor for a reader
   (`fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "reality check needs a fresh reader"`)
   and end the turn. You never read your own plan as the check.
   A plan with `Mode: high-risk`, or whose footprint crosses three or more rows of the Authority map's model (without a
   model: top-level components), gets a second fresh agent too: a red team that tries to break the plan (what fails
   halfway, what it forgets to move, how it is undone). Its findings and dispositions go in the same section.
7. Give the plan's claim its base, the full sha of the commit you wrote the plan against:
   `fgos backlog claim plan:<dir> --holder <your head role> --claim-base <sha>`. When you already hold that claim, a
   plain `claim` refuses `held-claimed:<your head role>`: use
   `fgos backlog claim plan:<dir> --advance --holder <your head role> --claim-base <sha>`. A refusal
   `deviation-why-required` asks for `--why "<reason>"` on the first form. Then run
   `fgos coding plan check plans/<dir> --as ready` and fix every error but one: a Beyond-the-rule item has no
   answered `q-` id until the owner answers.
8. **Ask for approval** and end the turn:
   `fgos questions ask --input <file|-> --ref plan:<dir>`, in the shape of [Approval question](#approval-question).
9. **When the answer comes** (in this session, or as the successor started for that question):
   - `Approve`: run `fgos questions ack <q-id>`. Where the plan has Beyond-the-rule items, write `<q-id>` beside each
     and under Owner questions, and land the plan again. Set the plan ready through the work-item door,
     `fgos backlog set plan:<dir> --status ready`, then run `fgos session finish`. `ready` is a fact of the
     record, not a second land of `plan.md`; it wakes the supervisor, so it comes after the files are on `main`.
   - Anything else (another option or free text): ack it, revise the plan, land it, and ask again.
   - No answer (the watcher applied the question's default): the plan stays `draft`. Do not ack, set or finish; end
     the turn. A later answer still reaches the role.
10. **Finish.** `fgos session finish` answers one `FINISHED` line, and the host closes the pane and frees the build
    output (the delivered worktree stays for some days); ask the owner nothing more. `finish-outstanding` lists what still keeps the session open: deal
    with each and call again. Any other answer (the active release does not know the verb yet): cancel a question the
    call filed, raise `coordination-help` and stop. A planner that ends without a plan cannot finish: raise
    `coordination-help` saying why.

### Approval question

One question per artifact, in the five-part form (`../_shared/owner-communication.md#decision-question`):

- `stage`: `approve-end-state`. `--ref`: `plan:<dir>` (a discussion's is `discussion:<topic>#Q<n>`, by its topic or
  directory name, never the short id).
- The first option is labelled exactly `Approve`; only the owner choosing it approves. The door refuses the end state
  otherwise (`end-state-not-approved`).
- `parts.default`: "The plan stays draft." No `deadline`.
- For a plan (not a discussion), `parts.scope.allows` states the run frame in one line, exactly
  `Run frame: dispatches=<n>, mutatingDispatches=<n>, rigorFloor=<low|standard|high|critical>`: the most any one phase
  case may be opened with and the lowest rigor floor, enough for the largest phase. `Approve` also approves the frame,
  so the lead asks nothing after `ready`; without the line the door refuses `ready` (`end-state-not-approved`),
  and `questions ask` refuses a line it cannot read (`question-unclear`).
- The text states the worst case and what was not checked, and carries every Beyond-the-rule item of the plan.
- Changing the outcome, a criterion or the footprint after approval means asking again.

## Gaps and other problems

A settled discussion silent on something the plan needs is closed by the repair in
[A gap found while planning](../fgos-shaping/references/gap-while-planning.md) of `fgos-shaping`.

A settled discussion too large for one plan is split only with the owner's yes: ask, naming the parts. Then:

- Each settled part gets a row of its own (an existing one, or `backlog add` and
  `fgos backlog link <new row> --discovered-from <source row>`) and a plan, whose `source:` names that row and the old
  discussion. Write all of these plans in this one turn: one plan naming the discussion counts as answering every row
  the discussion names, so a plan left for later is never asked for.
- A part that still needs talk becomes a new discussion. Open its row the same way, say in its `notes` where in the old
  discussion it stands, leave it out of every plan's `source:` and set no `ceiling`. Do not mint the discussion: the
  shaper opened on that row makes it. Mail `head:secretary-*` the row id with the owner's words asking for the talk.
- The old discussion keeps its text and its `settled` status.

A real problem the plan must not absorb (outside its frame, and not such a gap) is a backlog row you open yourself with
`fgos backlog add --input -`: one JSON object on stdin carrying `title`, `why`, `doneWhen`, `notes`, `area` and
`priority`; the door mints the id, stamps `created` and `createdBy` from your own Identity and records the row with its
text (Rule: work-item-door, in AGENTS.md; set in .fgos/instructions/effective/rules.json). Link it to what you
read: `fgos backlog link <new id> --source discussion:<ds-id>`. Mail the secretary only for a row that needs the
owner's own wording.

## Red flags

- a claim in `plan.md` that cannot be traced back to a specific passage of itself or the discussion, asserted instead of
  raised as an owner question
- reopening a decision the discussion locked, instead of citing it
- a risk-map entry with no proof point
- a phase with no real verify command, or a vague one
- running your own reality check
- guessing a product assumption for a material gap, or asking a question that fails the three filters instead of pinning
  it as an assumption
- consulting a researcher for a resolvable unknown without writing its finding into the plan
- editing a printed backlog file by hand
- setting a plan `ready` before the owner chose `Approve`
- flipping the plan's `status` by editing `plan.md` instead of `fgos backlog set plan:<dir> --status ready`

Violating the letter of the rules is violating the spirit of the rules.

## Friction

Friction met while planning (a workaround, conflicting rules, a missing tool, a wrong or stale doc, a wait) is recorded per
`../_shared/friction-capture.md`, with a `--ref plan:<plan dir>`; recording never stops the planning.

## References

- `references/approach-and-shape.md` — open it at step 2: the lane, the approach, the impact-analysis posture, the
  `consult` escape hatch, how to cut phases and name their proof
