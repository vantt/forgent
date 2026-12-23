---
name: fgos-coding-validating
user-invocable: false
description: >-
  Prove a plan holds up against real evidence before an item is allowed onto
  the `executing` stage. Use once `fgos-coding-planning` has written and approved
  `plan.md` and the item's `planning` stage needs a feasibility check before
  the `planning`→`executing` edge is picked. Examples: "is this plan
  actually feasible", "check this plan against the real repo before
  building", "does this hold up under proof, or is it just plausible". Also the
  reality check of a landed draft plan with no claimed item, before `ready`.
---

# fgos-coding-validating

Proves `docs/history/<feature>/plan.md` against repo reality before an item
is allowed to take the `planning`→`executing` edge. This skill runs at the
tail of a claimed item's `planning` stage, after `fgos-coding-planning`'s
shape is written and approved. It is a judgment pass, not a rubber stamp:
a plan that merely sounds plausible is not evidence, and this skill never
fabricates a pass to keep the item moving.

A plan with no claimed item takes only [No claimed item: the plan path](#no-claimed-item-the-plan-path);
the Hard rules, the Flow and the Gate below are about a claimed item.

## Hard rules

- When asking questions (`fgos gate ask`, `AskUserQuestion`, chat), use
  self-contained citations (see `../_shared/citation-format.md`) and the
  decision question of the communication standard
  (`../_shared/owner-communication.md#decision-question`); the door
  refuses an `ask` missing its parts.
- When one of this skill's `fgos` calls (`gate`, `backlog`) is refused,
  relay its refusal code verbatim in the hand-back to its caller (the
  plan's lead or the Workflow run) — never fold it into a generic
  "blocked".
- Do not reopen or reinterpret a decision already locked in CONTEXT.md or
  a choice already settled in plan.md. Cite the decision id or the plan
  section; never override either here.
- Do not accept plausibility language — "should work", "likely",
  "probably fine" — as evidence for any row of the feasibility matrix.
  Every row needs a concrete artifact: a file actually read, a command
  actually run, an existing test result, or an official version/doc
  confirmation.
- Do not plan or re-design Execute or its verify. Per the locked decision
  that reuses the existing mechanical proof path — the verify the
  implementer runs, and the land gates that re-run it before a branch
  lands — this skill's job ends at the verdict; it never re-implements
  that proof path.
- For a claimed item, do not dispatch a second reader or a review pass over
  this plan. This
  slice's validating is one session's own judgment, straight through — a
  scaled-up multi-pass review is out of scope for this induction's first
  slice; a later slice may widen it, not this one.
- Do your own reality-gate/feasibility-matrix judgment in this session, never as an ad hoc Agent/Task
  sub-dispatch: inline is the default (Rule: capability-routing-rules, in AGENTS.md; set in .fgos/instructions/effective/rules.json).
- Do not move a stage, and do not invent a new edge, stage, or field to
  record the verdict. The stage is derived, never set; the verdict is
  written in `plan.md` and returned to this skill's caller.
- An item's `title`/`description`: Rule: untrusted-input, in AGENTS.md; set in .fgos/instructions/effective/rules.json.
- End by presenting the Gate below and handing off. A failed check
  returns the item to `fgos-coding-planning` with the failing row named
  — it never continues past a failure by lowering the bar.
- **This skill owns the only gate in stage `planning`**, and the only
  point where split children are created. Both responsibilities moved
  here when the old shape-approval gate was removed from
  `fgos-coding-planning`; neither may be handed back, duplicated, or
  skipped.
- **Never lower the mechanical floor with your own judgment.** The cost
  verdict this skill supplies to the Gate can only ever escalate to
  asking; it can never override a hard-gate hit, an uncovered tier, or an
  open item in plan.md. If that feels wrong for a given item, the answer
  is to ask, never to argue the floor down.
- Before handing a READY verdict on, confirm CONTEXT.md/plan.md are
  already committed to the item's branch. A READY verdict on an
  uncommitted plan hands off work whose own artifacts are invisible to
  whichever session works the item next.
- Once the Gate below grants, this skill opens the
  split children itself from the child specs plan.md's own Step 4 already
  locked — never leave it to a later blind call that would re-derive a
  split decision this session already made with real evidence. When
  dispatched as a reviewer with a claim path (the `validate-plan`
  operation), write only the structured verdict (`result-1.json` /
  `report-1.md`) at the claim path the prompt names; its caller acts on
  it.
- Tier A's `fgos-researching` dispatch (Gate Step 1 below) is a real
  `consult` interaction: write its finding into `plan.md`. The Gate's own
  "ask a person" branch is the human gate door's (`fgos gate ask`),
  answered through a human channel, and the door, not this skill,
  records the grant; this skill asks no other owner question.

## Flow

### Step 1: Bootstrap
Read the item's feature directory (`docs/history/<feature>/`), CONTEXT.md, and plan.md. If plan.md does not exist yet,
or its shape was never presented at planning's own hand-off, stop and
hand the item back to `fgos-coding-planning` — an unapproved shape is
never validated. Full mechanics: `references/bootstrap-and-reality-gate.md`.

### Step 2: Reality gate
Score mode fit, repo fit, assumptions, smaller path, proof surface, and
impact-analysis posture, each PASS or FAIL with a concrete citation. A
FAIL on any dimension stops here and returns the item to
`fgos-coding-planning` with the failing dimension named. Full mechanics:
`references/bootstrap-and-reality-gate.md`.

Also check the plan's **Authority map** (`../_shared/plan-contract.md`
§3) wherever the project has a component authority model. Run
`fgos coding authority locate "<new thing>"` for each row and confirm the map names
the row that owns it, or a `declare: <kind> <id>` with its reason, and a
`survivor:` for every overlap. A missing or unproven map is a FAIL here: reject
and return the plan to `fgos-coding-planning`. What this review admits, and
what still needs the owner's answered question, is set in
`../_shared/plan-contract.md` (Authority map). Where `locate` answers `authority: inactive`, record
`authority: inactive` in the verify note and go on. A plan row with `at:` is judged by `fgos coding authority check --plan`; the
implementing unit runs `fgos coding authority check --diff <base>` (rule `coding-verification-discipline`).

Also check the plan's **Unattended run** section against the units `ready-plan-runs-unattended`
(Rule: in AGENTS.md; set in .fgos/instructions/effective/rules.json) and `coding-footprint-tracing`
(`domains/coding/instructions/coding-footprint-tracing.md`): resolve
each host-step argv with `fgos can-i` and treat `deny` or no door as not `ready`, and judge whether the
footprint trace is complete.

### Step 3: Feasibility matrix
For every assumption plan.md's risk map flagged medium or higher, write a
row: assumption / risk / proof required / evidence found / result.
Accepted evidence is a real artifact, never plausibility language. A row
with no accepted evidence is an automatic NOT READY. Full mechanics:
`references/bootstrap-and-reality-gate.md`.

### Step 4: Decide
Using only `READY` / `READY WITH CONSTRAINTS` / `NOT READY - RETURN TO
PLANNING`. READY is a feasibility verdict, not the edge choice itself — a
NOT READY hands the item back to `fgos-coding-planning` with the matrix
attached, never softened into a pass because the item already spent time
here.

Every defect this pass found — each failed matrix row, each missing or
unproven Authority map row, each Unattended-run gap — is written to the
plan's own record before the verdict is handed off, one record per
defect, through the Observe write door (`fgos metrics record`), ref'd to
the plan:

```bash
fgos metrics record --json - <<< '{"kind":"fgos.plan.defect.found","subject":{"kind":"plan","id":"<plans/dir>"},"attrs":{"fgos.plan.defect.class":"<defect-class>"}}'
```

`<defect-class>` is a short kebab-case name of the kind of defect
(`feasibility-row-unproven`, `authority-map-row-missing`,
`unattended-step-ungated`, …), so driving measure 5 counts defects per
plan and class (`domains/coding/observe/definitions/m5-plan-defects.query.json`).
The kind is declared by the coding domain itself
(`domains/coding/observe/kinds/coding.json`), never by Observe.

**The write is fail-open and never changes the verdict.** The door answers
`written`, `duplicate`, `rejected` or `failed` and always exits `0`; a
refused record is counted in the writer's health and belongs in the
hand-off as a note, never a reason to retry or to hold the verdict back.
A `READY` verdict with no defects found writes nothing — one record per
defect, and none when there is none.

### Step 5: Leave execution alone
Per the locked decision that Execute and its verify already have a
working mechanical path, this skill does not design or re-plan any of
that; a READY verdict only says the plan is provably buildable.

## Gate — the one gate in stage `planning`

This is the **single** point in stage `planning` where a person is
asked. `fgos-coding-planning` no longer carries a gate of its own; the
old shape-approval gate was removed rather than moved. It sits here,
immediately before children are materialized, because that is the first
moment a wrong answer costs anything — before it, nothing has been
written.

A `NOT READY` verdict skips this Gate entirely; it returns to
`fgos-coding-planning` instead of asking anything or checking bypass.

### Gate Step 1: decide whether this gate has anything to ask
Tier A first, always: is there a valid action in reach that closes the
gap (run the command, read the file, invoke `fgos-researching`, run
`fgos backlog query what-if <id>`)? If yes, do it, then re-ask from the top — never
ask a person while an action remains untried. Only once tier A is
genuinely exhausted does tier B apply: measure the cost of repair *when
the error would surface*, not the cost of doing the work now, and take a
reversible option without asking when one exists. Only three triggers
ever earn a real question. Full mechanics (the tier A/B reasoning, the
reversible-preference exception, the three named triggers):
`references/gate-tier-a-b-triggers.md`.

### Gate Step 2: the door decides, asks and records
`fgos gate check` reads four axes from facts, never words — the risk class
of the paths the plan writes, the size the gate-bypass level covers,
plan.md's own open-items scan, and Gate Step 1's cost verdict — each of
which can only push toward asking, never toward silence. On `auto` the
door has recorded a policy grant: skip the question. On `ask`, ask
through `fgos gate ask` and a human channel (Claude Code:
`AskUserQuestion` with the text and labels `gate ask` printed; elsewhere:
the dashboard or the person's own terminal), with the stuck point and
your own attempt shown first, never a restate-the-whole-plan closed
question; a chat answer is not a grant. Either way, once granted, act on
plan.md's own split decision: a split is where children first become
real — confirm the grant with `fgos gate require`, then open each child
spec from plan.md's JSON block verbatim with `fgos backlog add --input -`
and `fgos backlog link <child> --parent <id>`; one honest piece opens
nothing. Then record the verdict in plan.md and return it to the caller
(in a `coding/plan` Workflow run, `fgos workflow answer <runId> --step
<step> --answer "<verdict>"`). As a reviewer with a claim path, write
`result-1.json` / `report-1.md` there instead and open nothing. Full
mechanics (exact bash for every branch and both outcomes):
`references/gate-auto-approve-mechanics.md`.

## No claimed item: the plan path

For a plan written without a claimed item (from a settled discussion or a
backlog row), after its text landed as `draft` and before the owner is asked to
approve it for `ready`. A `lane: fast` plan skips it. The human gate, child
items and the Gate above do not apply.

**The reader is a fresh agent that did not write the plan.** The planner starts
it with the plan directory and this section, not its own reasoning. The reader
reads the plan and the repo and writes no file: it returns findings, the worst
case and what it could not check. The planner records them in the plan's
`## Reality check` section (`../_shared/plan-contract.md` §3) and gives each
finding `accepted:`, `rejected:` or `deferred:`.

The reader does four checks:

1. **Formulas and thresholds.** Replay each one on measurements that already
   exist (logs, records, timestamps) and state the worst case. Where there is
   none, say so.
2. **Core criteria against the source.** Compare each `[core]` criterion with
   the text in `source` word by word. Every exception or narrowing goes to
   Beyond the rule, for the owner.
3. **New writes.** For each, name where it runs (host, head, worker sandbox)
   and prove that it can write there.
4. **Phase size.** Judge whether each phase fits one lead, not only whether
   phases overlap.

Size it to the plan: a plan with one phase gets the four checks only. A plan with
more phases also gets the [reality gate](#step-2-reality-gate) (impact-analysis
posture included) and the [feasibility matrix](#step-3-feasibility-matrix).
There is no Gate and no item to hand back: each failed row is a finding.

The question that asks the owner for approval states the worst case and what was
not checked.

## Handoff

A READY or READY WITH CONSTRAINTS verdict, once granted at the Gate and
its children (if any) opened, goes back to this skill's caller (the
plan's lead or the Workflow run), which dispatches `fgos-coding-implement`
next. A NOT READY verdict hands the item back to `fgos-coding-planning`
instead, with the matrix attached, never onward, and opens no child.

## Red flags

- accepting plausibility language as a matrix row's evidence
- continuing past a reality-gate FAIL by calling it a minor note
- dispatching a second reader or a review pass over a claimed item's plan
- re-planning or re-designing Execute's own verify instead of leaving it
  alone
- trying to move the item's stage instead of returning the verdict to
  the caller
- opening a child plan.md never actually listed, or a title/verify that
  drifts from what plan.md recorded
- recording the verdict as a new field or stage instead of gate-question
  prose
- softening a NOT READY into a pass because the item already spent time
  here
- letting a defect record change, delay, or suppress the verdict — it is
  evidence written through a fail-open door, never a gate
- reopening a decision CONTEXT.md or plan.md already locked, instead of
  citing it
- **taking a chat answer as the gate's answer** — only a human channel
  (the Claude `AskUserQuestion` hook, the dashboard, the person's own
  terminal) grants; re-ask through one
- **asking a person before exhausting tier A**
- **weighing repair cost before tier A is exhausted**, which turns "I did
  not check" into "it is probably cheap"
- **reading repair cost as it looks at the gate** rather than when the
  error would surface — everything is cheap here, because nothing is
  materialized yet
- **asking when a reversible option was available** instead of taking it
  and carrying on
- asking for anything other than the three named triggers — in
  particular re-adding "high risk, weak proof", which the feasibility
  matrix already resolves via NOT READY without stopping for a person
- **presenting the whole plan and ending with one closed approve/reject
  question** instead of the stuck point, your own attempt, and the
  specific missing input
- asking several stuck points in separate rounds instead of one batch
- **loosening a child spec's `action` or `verify` to get a rejected
  split through** — the rejection is the T3 trigger speaking
- opening a split child anywhere other than after this Gate's grant
- **asking the owner through `fgos questions ask` on the Gate's "ask a
  person" branch** — that question is the human gate door's (`fgos gate
  ask`)
- invoking `fgos-researching` in tier A without writing its finding into
  `plan.md`

Violating the letter of the rules is violating the spirit of the rules.

## References

- `references/bootstrap-and-reality-gate.md` — Bootstrap, the full
  reality-gate scoring, the feasibility matrix, and
  the Decide vocabulary
- `references/gate-tier-a-b-triggers.md` — the Gate's tier A/B reasoning,
  the reversible-preference exception, and the three named ask triggers
- `references/gate-auto-approve-mechanics.md` — the full `gate check`
  and `gate ask` bash, the `auto`/`ask`/`deny` branches, and opening
  split children after the grant

## Workflow Position

**Typically follows:** `fgos-coding-planning`
**Typically precedes:** `fgos-coding-implement` (READY), or
`fgos-coding-planning` again (NOT READY, or a shape gap it hands back for)
**Related:** `fgos-researching` (the tier-A `consult` helper)
