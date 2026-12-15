# Gate mechanics — full bash

The full detail behind SKILL.md's Gate section. The human gate door
(`fgos gate`, `docs/platform/human-gate/spec.md`) decides, asks and
records; the guarded verb (`fgos discover`) refuses without a grant. This
skill never records an approval itself.

Run these as two SEPARATE tool calls, never pasted together as one script
— a worktree-isolated session's own isolation guard refuses a single call
combining a `git`-rooted command with a following `fgos` invocation.
Resolve `root` first, read its printed value, then substitute that
literal path into the second call.

## 1. The door decides

```bash
fgos gate check "<item-id>" --gate contextApprove --artifact "docs/history/<feature>/CONTEXT.md" --json
```

Read `data.decision` (`auto`, `ask` or `deny`); `data.reasons` names every
fact that asked (`risk:<class>`, `risk-path:<class>`, `size-not-covered`,
`open-items`). A non-zero exit or a malformed answer counts as `ask`:
fail closed.

- **`auto`** — the door has already recorded the policy grant
  (`human-gate.auto`); no `fgos decision` line is needed. Post the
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
{"subject": {"kind": "context", "ref": "work:<item-id>#contextApprove", "facts": {"writes": <the item's footprint array, from fgos list --id <item-id> --json>}},
 "input": {"stage": "exploring", "ref": "work:<item-id>#contextApprove", "headline": "Decisions locked. Approve CONTEXT.md before planning?", "blocks": "planning of <item-id>", "parts": {...the five parts, first option approves...}}}
EOF
```

The subject's `writes` must be exactly the item's footprint: that is the
frame `fgos discover` requires. An `ask-pending` refusal names the
question already waiting for this subject; use that `q-` id.

Then hand the question to a person through a human channel, quoting what
`gate ask` printed, never restating it:

- **Claude Code** — `AskUserQuestion` with the question text and the
  option labels exactly as `gate ask` printed them, the `[q-<id>]` marker
  included. The hook turns the person's choice into the grant.
- **Codex, agy, any other CLI** — tell the person where to answer: the
  dashboard's questions screen, or `fgos gate grant --ask <q-id>` in a
  terminal of their own. Then stop and hand back; a later session resumes
  at step 3.

An answer typed into the chat is not a grant: re-ask through one of the
channels above. If the person declines or asks for changes, fold them
into CONTEXT.md and start again at step 1.

## 3. Advance

The advance keeps the item's own `verify` (a placeholder becomes the
engine's fallback). This skill does not design a verify; if this session
already holds a real one the item lacks, set it first:

```bash
fgos edit "<item-id>" --verify "<cmd>" --dir "$root"
```

Then fire the `exploring`→`planning` transition from the committed
CONTEXT.md (`docsRef`), with no verdict:

```bash
fgos discover "<item-id>" --dir "$root"
```

The engine asks the door for the grant (`fgos gate require`). Without one
it writes nothing and answers `outcome: gate-refused` with the door's
code (`consent-missing`, naming the pending `q-` id when there is one):
go back to step 2, never around it. With the grant, the item moves on;
continue to `fgos-coding-planning`.
