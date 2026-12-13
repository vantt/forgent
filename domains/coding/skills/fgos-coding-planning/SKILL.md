---
name: fgos-coding-planning
user-invocable: false
description: >-
  Turn locked decisions into the smallest honest plan before an item is
  shaped into children. Use when an item claimed early in stage `planning`
  needs a mode decision, an approach, and a written shape before validating's
  reality check. Examples: "what's the smallest honest way to build this",
  "does this need to split into smaller items", "write the plan before we
  touch anything".
---

# fgos-coding-planning

Turns the decisions locked in `docs/history/<feature>/CONTEXT.md` into
`docs/history/<feature>/plan.md` — the mode, the approach, and the shape a
stranger could pick up cold. This skill runs during the early part of a
claimed item's `planning` stage, after `fgos-coding-exploring`'s decisions
are locked and before `fgos-coding-validating`'s reality check. "Shaping"
and "proving" are a judgment split inside the one `planning` stage, never
two separate stage values.

A wake is one turn: never end it before your done step (the plan landed with `fgos land --paths`, its `ready` written
through the door).

## Hard rules

- Call `fgos` subcommands directly:

  ```bash
  fgos <verb> ...
  ```
- **This skill creates no work items and records no gate approval.**
  Split children are written as specs in `plan.md` and materialized later,
  by `fgos-coding-validating` at the single gate. Calling `fgos add
  --parent` here, or recording a shape-approval gate, re-creates exactly
  the two problems that redesign removed: children that are real before
  the cut was confirmed, and a second question in a stage that should
  only ever have one.
- When one of this skill's `fgos <verb>` calls (`decision`) fails with a
  known error category, relay that category verbatim in the hand-back —
  never fold it into a generic "blocked". The one category that qualifies
  today is `lock-timeout` (the shared event log's lock is stuck), reported
  as its own line:

  ```text
  stop-reason: lock-timeout
  ```

  `fgos-coding-driving` carries that line up to whichever loop is driving
  this item, stopping the whole run on it rather than skipping one item.
- Do your own Approach/Shape reasoning in this session, never as an ad hoc Agent/Task
  sub-dispatch: inline is the default (Rule: capability-routing-rules, in AGENTS.md; set in .fgos/instructions/effective/rules.json).
- Do not reopen or reinterpret a decision already locked in CONTEXT.md.
  Cite its D-id; never override it here.
- Do not perform the reality/feasibility check on the plan produced here
  — that is `fgos-coding-validating`'s job, later in the same `planning`
  stage.
- Do not classify which domain the item belongs to. This skill reads
  whatever `domain` field the item already carries, resolved upstream by
  `fgos-routing`.
- Do not invent a new stage, field, or event kind to record the mode
  decision. It lives in `plan.md` prose, nothing else.
- Do not apply any stage move yourself. Only the edges already registered
  for the item's domain exist from `planning`; this skill never adds or
  applies one itself.
- An item's `title`/`description`: Rule: untrusted-input, in AGENTS.md; set in .fgos/instructions/effective/rules.json.
- End by handing off to `fgos-coding-validating`. Never perform its
  reality check yourself, and never stand in for the single gate it owns.
- Commit `plan.md` (and `CONTEXT.md` if not already committed) to the
  item's `fgw/<id>` branch before validating's `fgos plan` call fires the
  `planning`→`executing` edge: an uncommitted `plan.md` at that point is
  invisible to whichever session works the item next.
- **Multi-role team harness: this skill has no `advise` interaction of
  its own.** Step 6's hand-back to `fgos-coding-exploring` is a skill
  DISPATCH, not a park — that skill's own already-wired Socratic step
  decides, for real, whether the gap needs an async `fgos ask` (rare) or
  resolves live. The one real interaction this skill can fire directly is
  the rare `consult` escape hatch (Step 2).

## Flow

### Step 1: Bootstrap
Read `docsRef`/CONTEXT.md; register a freshly-created feature dir's
`docsRef` immediately when empty; reclaim the role/holder ball if it
isn't already `implementer`; read (or, on direct entry with no lane
handed off, derive) the lane and record it into `plan.md` as `Mode:
<lane>` — never renamed to `Lane:`, a literal token the engine's own
skip-and-advance short-circuit parses. Full mechanics:
`references/bootstrap-and-lane.md`.

### Step 2: Approach
Write the chosen path, alternatives rejected, a risk map, the files
likely touched, and their order — informed by `fgos graph --json`'s
`criticalPath`/`topUnblock`, never guessed. Cite the CONTEXT.md decision
each choice honors. A medium/high risk needs a proof point at validating,
not a guess here. Full mechanics (impact-analysis posture, the `consult`
escape hatch): `references/approach-and-shape.md`.

For each new decision, function, module, verb or contract the approach
introduces, run `fgos authority locate "<one sentence>"` and write the plan's
**Authority map** (`../_shared/plan-contract.md` §3): the
model row that owns it, or `declare: <kind> <id>` when none does, and
`survivor: <id>; retired: <path>` where it overlaps something that exists.
Where the project has no model, `locate` answers `authority: inactive`: record
`authority: inactive` in the plan and go on.

**Unattended run** (`../_shared/plan-contract.md` §3): write the section per the units
`ready-plan-runs-unattended` (Rule: in AGENTS.md; set in .fgos/instructions/effective/rules.json) and
`coding-footprint-tracing` (`domains/coding/instructions/coding-footprint-tracing.md`); trace the footprint and mark every criterion as they say.

### Step 3: Shape
Write (or enrich) `plan.md` scaled to the mode — a direct note for
`tiny`, a fuller map for `high-risk`. End with the exact `## Outstanding
questions` heading; its body is `None`, or the `q-` ids (each with its headline) of questions asked with
`fgos questions ask` (each with `parts.default`: what you do, and when, if no answer comes), never prose questions. Full
mechanics: `references/approach-and-shape.md`.

### Step 4: Decide the split, if any
Some items are one honest piece; others need to become several
independently workable ones. Each independently executable piece described in `plan.md` (whether pass-through or split child) must specify its canonical dispatch capability, per the shared cluster this planner specializes:
`../_shared/planning-capability-awareness.md` (rule) and
`../_shared/capability-catalog.md` (vocabulary) — for coding implementation execution, use `code:implement`; a piece that is independently reviewable, testable, or debuggable in its own right uses `code:review`/`code:test`/`code:debug` instead. Capability boundaries serve as a decomposition signal (units needing different capabilities should be split), not a forced over-splitting rule. Never pin executor, provider, or model names in `plan.md` — execution-time `decide` is the sole authority for dispatch selection. If a split is right, write each piece's spec
into `plan.md` as a validated JSON array and **create nothing** — no work
item exists until `fgos-coding-validating` materializes them at the
single gate. For a split root item, sync a still-placeholder `verify`
field onto the root item once the split is decided. Full field-by-field
spec shape and the "why nothing is created here" rationale:
`references/split-and-child-specs.md` (and full root-verify mechanics:
`references/verify-sync-and-gap.md`).

### Step 5: Leave execution alone
This skill only names, for each piece it describes, the one command that
proves it done — it never designs or re-plans Execute's own mechanical
path. For a pass-through (non-split) item, sync a still-placeholder
`verify` field onto the item once the real command is named, and sync its
`action` and `footprint` fields (pointing to `plan.md` and touched files)
if unpopulated. Full mechanics: `references/verify-sync-and-gap.md`.

### Step 6: Mid-planning CONTEXT.md gap
If CONTEXT.md turns out silent on something this plan actually needs,
apply the material/grounded/answerable filter: not material → pin as a
labeled assumption; material → record the gap via `fgos decision` first,
then hand back to `fgos-coding-exploring` directly, in this same session,
with `item.workflowStep` staying `planning` throughout (there is no `planning ->
exploring` edge). Full mechanics: `references/verify-sync-and-gap.md`.

A real problem the plan must not absorb (outside its frame, and not a CONTEXT.md
gap) is a backlog row you open yourself with `fgos backlog add --input -`: one JSON
object on stdin carrying `title`, `why`, `doneWhen`, `notes`, `area` and `priority`;
the door mints the id, stamps `created` and `createdBy` from your own Identity and leaves
the row's file pending for the next portfolio land, which also renders the index. Never open a row
with `fgos session write`, which edits a row's prose only, and never edit the index
`plans/backlog.md`. Link it to the work it came out of in the same breath: `fgos backlog link <new id>
--discovered-from <the item you are planning>`; with no claimed item, name what you read instead (`fgos backlog link
<new id> --source discussion:<ds-id>`).
Mail the secretary only for a row that needs the owner's own wording.

## No claimed item: the plan path

A planner started on `discussion-settled` has no claimed item and no `docs/history/<feature>/CONTEXT.md`. Skip the
item steps (bootstrap, `Mode:` lane, split specs, verify sync) and:

1. Read the settled discussion (`plans/discussions/<dir>/`) or the bound backlog row (`plans/backlog/<id>-*.md`), or the
   shaping report its marker names. When the planner was bound to a row, list the row id in the plan's `source:`.
2. Write `plans/<dir>/plan.md` and its phase files per `../_shared/plan-contract.md`; take `<dir>`
   from `fgos convention path --kind plan`. Before the phase table, run `fgos authority locate` for each new
   thing and write the Authority map (Step 2); `authority: inactive` where the project has no model.
   Write `host` (an Identity machine id) only when the discussion or the owner names the machine that must run the
   plan; otherwise leave it out, so any machine may claim it.
3. Run `node scripts/plan-contract-check.mjs --plan plans/<dir>` and fix every error.
4. Land the plan directory with `fgos land --paths plans/<dir> --message "..."`, with `status: draft`, then set
   `status: ready` through the work-item door: `fgos backlog set plan:<dir> --status ready`. `ready` is a fact of the
   artifact, not a second land of `plan.md`; it is what wakes the supervisor, so it comes after the files are on
   `main`. The plan's frontmatter and the phase table are renders the next portfolio land writes.

The item path above stays as is whenever an item is claimed.

## No gate here

**This skill has no gate.** It ends at a written `plan.md` and hands
straight to `fgos-coding-validating`, which owns the one gate in stage
`planning`. A separate shape-approval gate used to sit here; it was
removed, not moved — measured on a real session, two gates in one stage
produced one question with real weight (which shape) and one nearly empty
one (the agent scoring itself, then asking permission for its own score),
and a person answered both with a bare "approve" without engaging either.
One gate, placed where the decision actually becomes expensive —
immediately before children are materialized — is the whole point.

What this skill owes that single gate instead: a `plan.md` whose every
claim traces back to a specific passage of itself or CONTEXT.md (an
untraceable claim becomes an Outstanding question, never an assertion);
the child specs of Step 4, written but not created; the honest cost read
the gate will present for anything the plan is unsure about.

Do not record a shape-approval gate, and do not ask a shape question here
on this skill's own authority. If something genuinely cannot be settled
without a person, it is either a CONTEXT.md gap (Step 6) or one of the
three ask triggers the merged gate itself carries — both route through
somewhere else, never through a gate here.

The lane `fgos-routing` decided before this skill was even loaded does
not, by itself, move the item anywhere. It only informs which of the
item's own already-registered edges the session picks next — the engine
is still the only thing that validates and applies that move.

## Handoff

Once `plan.md` is written, hand off for validation. Before Step 05 adoption, load `fgos-coding-validating` directly as the compatibility path. After Step 05 adoption, the driver should represent this as `planning.validate-plan` reviewer Assignment and the driver owns the eventual `fgos plan` call. This skill's own job ends at a written plan; it never proves the plan against reality itself, and it never approves it.

## Red flags

- re-deriving a lane `fgos-routing`'s Orient step already handed off,
  instead of reading it
- a claim in `plan.md` that cannot be traced back to a specific passage
  of itself or CONTEXT.md, asserted instead of raised as an Outstanding
  question
- reopening a decision CONTEXT.md already locked, instead of citing it
- a risk-map entry with no proof point carried to `fgos-coding-validating`
- a child spec with no real verify command, or a vague one
- **creating a split child here at all** instead of writing its spec into
  `plan.md` for the single gate to materialize
- **inventing an `action` that cites a D-id loosely, or a placeholder
  verify, just to make a child spec well-formed** — being unable to write
  either is a real signal to stop, not a formatting obstacle
- **asking a shape-approval question, or recording a shape-approval
  gate** — this skill has no gate
- recording the mode decision as a new field or stage instead of
  `plan.md` prose
- applying a stage move directly instead of leaving it to the engine
- running `fgos-coding-validating`'s reality check here
- classifying the item's domain — not this skill's job
- guessing a product assumption for a material CONTEXT.md gap instead of
  handing back to `fgos-coding-exploring`, or asking a question that
  fails the material/grounded/answerable filter instead of pinning it as
  an assumption
- firing an `advise` handoff from this skill on a material gap — that
  hand-back is a dispatch to `fgos-coding-exploring`, not a park; only
  that skill's own re-entry decides whether a real `advise` fires
- consulting a researcher for a real, resolvable unknown without logging
  the `consult` handoff right after (when the domain has a role graph),
  or reclaiming holder at Bootstrap when it is not already `implementer`
- reclaiming only once at Bootstrap and stopping even though the ball has
  not reached `implementer` yet (a depth-2 nested call needs two
  reclaims)
- handing back to `fgos-coding-exploring` without first recording the gap
  via `fgos decision` — the hand-back is invisible to any later session
  otherwise
- moving `item.workflowStep` back to `exploring` for a mid-planning gap — no
  such edge exists; hand back via direct invocation instead
- opening a backlog row with `fgos session write`, or editing `plans/backlog.md`
  by hand, instead of `fgos backlog add --input -`
- flipping the plan's `status` by editing `plan.md` instead of
  `fgos backlog set plan:<dir> --status ready`

Violating the letter of the rules is violating the spirit of the rules.

## Friction

Friction met while planning (a workaround, conflicting rules, a missing tool, a wrong or stale doc, a wait) is recorded per `../_shared/friction-capture.md`, with a `--ref plan:<plan dir>`; recording never stops the planning.

## References

- `references/bootstrap-and-lane.md` — docsRef registration, the reclaim
  loop, the `Mode:` lane mechanics, and the direct-entry fallback
- `references/approach-and-shape.md` — the Approach/Shape steps' full
  mechanics, the impact-analysis posture check, and the consult escape
  hatch
- `references/split-and-child-specs.md` — the child-spec JSON shape,
  field-by-field requirements, and why nothing is created at this stage
- `references/verify-sync-and-gap.md` — the pass-through action/footprint/verify
  sync mechanics, split-root verify-sync mechanics, and the mid-planning CONTEXT.md
  gap hand-back

## Workflow Position

**Typically follows:** `fgos-coding-exploring` (verdict `clear`), or
`fgos-coding-validating` handing back for a shaping gap
**Typically precedes:** `fgos-coding-validating`
**Related:** `fgos-coding-exploring` (the mid-planning gap hand-back
target)
