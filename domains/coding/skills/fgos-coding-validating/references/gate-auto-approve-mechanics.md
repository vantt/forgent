# Gate Step 2: the door decides, asks and records — full bash

The full detail behind SKILL.md's Gate Step 2. The human gate door
(`fgos gate`, `docs/platform/human-gate/spec.md`) decides, asks and
records; no split child is opened without its grant (`fgos gate
require`). This skill never records an approval itself. A `lane: fast` plan asks no `validateApprove`:
its admission to the fast lane approved the frame.

```bash
fgos gate check "<item-id>" --gate validateApprove --plan "docs/history/<feature>/plan.md" --children '<the child-spec JSON array from plan.md, or []>' --cost "<REVERSIBLE|EXPENSIVE>" --json
```

The door reads facts, never words, and every axis can only push toward
**asking**, never toward silence. That monotone direction is what makes
the self-reported cost verdict safe beside the mechanical floor: this
skill's own judgment can raise the bar, never talk it down.

- the risk class of every path the plan writes (the item's footprint and
  each child's) under the project's `riskPaths` classes (`risk:<class>`,
  `risk-path:<class>`).
- the size ceiling of the gate-bypass level — which measures **how much
  the person has delegated**, not how risky the work is
  (`size-not-covered`).
- the mechanical open-items scan of plan.md (`open-items`).
- the cost verdict from Gate Step 1: anything but `REVERSIBLE` asks
  (`cost-not-reversible`).

The cost verdict is this skill's own, computed in Gate Step 1 and passed
directly — never re-derived or re-read from a file. Read `data.decision`
(`auto`, `ask` or `deny`); `data.reasons` names every fact that asked. A
non-zero exit or a malformed answer counts as `ask`: fail closed.

The plan keeps its own `verify`: this skill proves the verify plan.md
already names still holds against reality, it does not design a new
one. `fgos-coding-planning` wrote it into plan.md before handing over
(`../../fgos-coding-planning/references/verify-sync-and-gap.md`).

## `auto` branch

The door has already recorded the policy grant (`human-gate.auto`);
nothing else records it. Post the non-question line
`auto-approved: validateApprove (gate-bypass level <level>)` (`<level>` is
what `fgos gate-bypass` prints), then continue straight to "After the
grant" below.

## `deny` branch

`work-facts-missing`: the item's facts cannot be read. Stop and report the
reason; never ask around it.

## `ask` branch

Ask. **Ask to adjust the plan together, never for permission.** The
shape of that question is the point of this whole gate, so it is
prescribed, not left to taste:

- Present **only the thing you are stuck on**. Do not restate the whole
  plan and end with one closed question — that is precisely the
  empty-gate failure this design exists to remove.
- Show **your own attempt first**: which options you compared, what
  evidence you gathered, what tier A already ruled out. The person
  should be editing your reasoning, not starting from nothing.
- Ask for **the specific input you are missing** — not "approve?".
- If several things are stuck, **batch them into one round**, so one
  visit answers as much as possible.
- When the reality gate produced constraints but no trigger fired, name
  the constraints plainly in the same message — they are context for the
  question, not a question of their own.

Put that message to the door as the decision question of the
communication standard (`../../_shared/owner-communication.md#decision-question`),
first option approving:

```bash
fgos gate ask --subject - --input - --json <<'EOF'
{"subject": {"kind": "plan", "ref": "work:<item-id>#validateApprove", "facts": {"writes": <the item's footprint, then each child's footprint, without repeats>}},
 "input": {"stage": "planning", "ref": "work:<item-id>#validateApprove", "headline": "<the stuck point, as a question>", "blocks": "executing <item-id>", "parts": {...the five parts, first option approves...}}}
EOF
```

The subject's `writes` must be exactly the paths the plan writes: that is
the frame `fgos gate require` checks before a child is opened. An
`ask-pending` refusal names the
question already waiting for this subject; use that `q-` id.

Then hand the question to a person through a human channel, quoting what
`gate ask` printed, never restating it:

- **Claude Code** — `AskUserQuestion` with the question text and the
  option labels exactly as `gate ask` printed them, the `[q-<id>]` marker
  included. The hook turns the person's choice into the grant.
- **Codex, agy, any other CLI** — tell the person where to answer: the
  dashboard's questions screen, or the `fgos questions answer <q-id>
  --option "<approving label>"` command `gate ask` printed, in a
  terminal of their own. Park the item on that question until it is
  answered, and return to the caller:

  ```bash
  fgos backlog set "<item-id>" --status awaiting-human --waiting-on "<q-id>" --base "<version>"
  ```

An answer typed into the chat is not a grant: re-ask through one of the
channels above. When the person's answer changes the plan, fold it into
plan.md and start again at the `gate check` call: a changed plan is a new
frame.

## After the grant

Once the door has decided `auto` or the person has answered, act on the
split decision straight from plan.md's own Step 4 (never re-derived
here — `fgos-coding-planning`'s job, already done and already cited).
**This is where split children first become real** — nothing created
them earlier.

plan.md's Step 4 said "one honest piece" — no split: open nothing. What
the change does is judged on its real diff by merge consent at land.

plan.md's Step 4 wrote child specs instead: first confirm the grant
covers the same subject you checked (`writes` = the item's footprint,
then each child's):

```bash
fgos gate require --subject - <<'EOF'
{"kind": "plan", "ref": "work:<item-id>#validateApprove", "facts": {"writes": [...]}}
EOF
```

A refusal (`consent-missing`, `consent-stale`, `grant-outside-frame`)
opens nothing: go back to the `ask` branch, or to `gate check` when the
plan changed. Then open each child from plan.md's JSON block verbatim,
one at a time, never a re-derived or re-worded version of it:

```bash
fgos backlog add --input - <<'EOF'
{"title": "<the spec's title>",
 "why": "Split child of <item-id>; <the spec's action, citing its D-id>",
 "doneWhen": "<the spec's verify command> passes",
 "notes": "Spec: docs/history/<feature>/plan.md, child <n>. Footprint: <the spec's footprint>.",
 "area": "<the parent's area>", "priority": "<the parent's priority>"}
EOF
fgos backlog link "<child-id>" --parent "<item-id>"
```

A spec's `deps` on a sibling becomes `fgos backlog link "<child-id>"
--depends-on "<sibling-id>"`. A child carries the grant it was opened
under and points at its spec in plan.md, so it never repeats a gate of
its own. If a spec cannot be opened as written (no real `verify`, or an
`action` citing no real decision id), that is trigger T3 speaking: fix
the spec in plan.md or take the question back to the person; never
loosen the spec to get the write through.

Then record the verdict in plan.md and return it to this skill's caller
(the plan's lead or the Workflow run). In a `coding/plan` Workflow
run, the verdict goes through `fgos workflow answer <runId> --step
<step> --answer "<verdict>"`, and progress is read with `fgos workflow
status <runId>`. The verdict reached at the Gate does not, by itself,
move the item anywhere: the stage is derived, never set.
