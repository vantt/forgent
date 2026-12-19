# Gate mechanics — full bash

The full detail behind SKILL.md's Gate section. The human gate door
(`fgos gate`, `docs/platform/human-gate/spec.md`) decides, asks and
records; `fgos gate require` answers the grant or refuses by name. This
skill never records an approval itself.

## 1. The door decides

```bash
fgos gate check "<item-id>" --gate contextApprove --artifact "docs/history/<feature>/CONTEXT.md" --json
```

Read `data.decision` (`auto`, `ask` or `deny`); `data.reasons` names every
fact that asked (`risk:<class>`, `risk-path:<class>`, `size-not-covered`,
`open-items`). A non-zero exit or a malformed answer counts as `ask`:
fail closed.

- **`auto`** — the door has already recorded the policy grant
  (`human-gate.auto`); nothing else is recorded. Post the
  non-question line `auto-approved: CONTEXT.md (gate-bypass level
  <level>)` (`<level>` is what `fgos gate-bypass` prints) and go to step 3.
- **`ask`** — step 2.
- **`deny`** (`work-facts-missing`) — the item's facts cannot be read; stop
  and report the reason, never ask around it.

## 2. Ask through the door

Surface the locked decisions in plain language — what was decided, why it
can be trusted, what it costs if wrong — with CONTEXT.md linked. Then ask
the door with the decision question of the communication standard
(`../../_shared/owner-communication.md#decision-question`), first option
approving, headline "Decisions locked. Approve CONTEXT.md before
planning?":

```bash
fgos gate ask --subject - --input - --json <<'EOF'
{"subject": {"kind": "context", "ref": "work:<item-id>#contextApprove", "facts": {"writes": <the item's footprint array, as its artifact names it>}},
 "input": {"stage": "exploring", "ref": "work:<item-id>#contextApprove", "headline": "Decisions locked. Approve CONTEXT.md before planning?", "blocks": "planning of <item-id>", "parts": {...the five parts, first option approves...}}}
EOF
```

The subject's `writes` must be exactly the item's footprint: that is the
frame `fgos gate require` checks the grant against. An `ask-pending` refusal names the
question already waiting for this subject; use that `q-` id.

Then hand the question to a person through a human channel, quoting what
`gate ask` printed, never restating it:

- **Claude Code** — `AskUserQuestion` with the question text and the
  option labels exactly as `gate ask` printed them, the `[q-<id>]` marker
  included. The hook turns the person's choice into the grant.
- **Codex, agy, any other CLI** — tell the person where to answer: the
  dashboard's questions screen, or the `fgos questions answer <q-id>
  --option "<approving label>"` command `gate ask` printed, in a
  terminal of their own. Then stop and hand back; a later session resumes
  at step 3.

An answer typed into the chat is not a grant: re-ask through one of the
channels above. If the person declines or asks for changes, fold them
into CONTEXT.md and start again at step 1.

## 3. Hand back

This skill does not design a verify; if this session already holds a
real one the item lacks, write it into CONTEXT.md first. Then, from the
committed CONTEXT.md, confirm the grant with the same subject:

```bash
fgos gate require --subject - <<'EOF'
{"kind": "context", "ref": "work:<item-id>#contextApprove", "facts": {"writes": <the same footprint array>}}
EOF
```

Without a grant the door refuses by name (`consent-missing`, naming the
pending `q-` id when there is one): go back to step 2, never around it.
With the grant, return the verdict to this skill's caller (the plan's
lead or the Workflow run); in a Workflow case (`coding/shape`):

```bash
fgos workflow answer "<runId>" --step exploring --answer "<verdict>"
```
