# Gate Step 2: the door decides, asks and records — full bash

The full detail behind SKILL.md's Gate Step 2. The human gate door
(`fgos gate`, `docs/platform/human-gate/spec.md`) decides, asks and
records; the guarded verb (`fgos plan`) refuses to write the plan without
its grant. This skill never records an approval itself.

Run the `root=$(...)` line and the `gate check` call below as two
SEPARATE tool calls, never pasted together as one script — a
worktree-isolated session's own isolation guard refuses a single call
combining a `git`-rooted command with a following `node` invocation,
even though each command is safe alone. Resolve `root` alone first, read
its printed value, then substitute that literal path into the second,
separate call.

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

The plan keeps the item's own `verify`: this skill proves the plan's
existing verify still holds against reality, it does not design a new
one. `fgos-coding-planning` set it with `fgos edit <id> --verify` before
handing over (`../../fgos-coding-planning/references/verify-sync-and-gap.md`).

## `auto` branch

The door has already recorded the policy grant (`human-gate.auto`); no
`fgos decision` line is needed. Post the non-question line
`auto-approved: validateApprove (gate-bypass level <level>)` (`<level>` is
what `fgos gate-bypass` prints), then continue straight to the
`planning`→`executing` engine call below.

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
the frame `fgos plan` requires. An `ask-pending` refusal names the
question already waiting for this subject; use that `q-` id.

Then hand the question to a person through a human channel, quoting what
`gate ask` printed, never restating it:

- **Claude Code** — `AskUserQuestion` with the question text and the
  option labels exactly as `gate ask` printed them, the `[q-<id>]` marker
  included. The hook turns the person's choice into the grant.
- **Codex, agy, any other CLI** — tell the person where to answer: the
  dashboard's questions screen, or `fgos gate grant --ask <q-id>` in a
  terminal of their own. The `fgos plan` call below then parks the item
  on that question (`need-human`, naming the `q-` id) until it is
  answered.

An answer typed into the chat is not a grant: re-ask through one of the
channels above. When the person's answer changes the plan, fold it into
plan.md and start again at the `gate check` call: a changed plan is a new
frame.

## The `planning`→`executing` engine call

Once the door has decided `auto` or the person has answered, fire the
`planning`→`executing` engine call itself, reading the split decision straight from
plan.md's own Step 4 (never re-derived here — `fgos-coding-planning`'s
job, already done and already cited). **This is where split children
first become real** — nothing created them earlier:

```bash
# plan.md's step 4 said "one honest piece" -- no split:
fgos plan "<item-id>" --verdict pass-through --reason "<why plan.md called this one piece>"
# plan.md's step 4 wrote child specs instead -- hand that same JSON block
# through verbatim ({title, verify, action, kind?, risk?, refs?, footprint?,
# deps?}), never a re-derived or re-worded version of it:
fgos plan "<item-id>" --verdict decompose --reason "<why plan.md called for a split>" --children '<the JSON array plan.md already carries>'
```

With `decompose`, `fgos plan` asks the door (`fgos gate require`) before
it writes any child: without a grant it writes nothing, asks once (or
reuses the waiting question) and parks the item on that `q-` id. A
`pass-through` writes no child, so it is not asked here; what it changes
is judged on its real diff by merge consent (`fgos approve`).

`--verdict decompose --children` is now the **only** way a split child
is created, and it is the right one: the child normalizer re-validates
every spec (rejecting the whole verdict over a missing `verify` or an
`action` that cites no real decision id), and the engine then creates
each child at `stage: executing` carrying its `action` prose — so
children arrive ready to be built and never repeat a gate of their own.
If the verdict is rejected, that is trigger T3 speaking: fix the spec in
plan.md or take the question back to the person; never loosen the spec
to get the write through.

The verdict reached at the Gate does not, by itself, move the item
anywhere — it only informs which of the item's own already-registered
edges this session picks next; the `fgos plan` call above is what
actually validates and applies that move, never a substitute for it.
