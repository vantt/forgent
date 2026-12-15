# Lock decisions and write CONTEXT.md — full mechanics

The full detail behind SKILL.md's Step 2 (Lock decisions Socratically)
and Step 3 (Write the decision doc).

## Batching and the three checks

Ask the fewest rounds the dependencies allow: batch every question whose
answer does not change another pending question into one round; ask a
question whose wording depends on a prior answer only after that answer
lands. Every question passes three checks before it is asked:

- **material** — the answer changes scope, behavior, data shape, or
  acceptance criteria;
- **grounded** — it cites scout evidence or a concrete uncertainty, never
  a generic preference;
- **answerable** — the person can pick an option, approve a default, or
  point at a reference.

A question that fails any check is never asked — pin it as a labeled
assumption instead, or hand it to `fgos-coding-planning` if only the
implementer cares.

**Ask as open conversational prose, not via a structured-choice tool.**
These questions exist to discover product decisions the session does not
yet know — a tool that forces the answer into a short pre-set option list
can only ever surface what the session already imagined, defeating that
purpose (a person who wants to answer with a framing the session never
proposed has no box to put it in). "answerable" above does not mean
"multiple-choice" — "point at a reference" is explicitly an open answer
shape. Reach for a structured-choice tool only when scout evidence has
already narrowed the question to a short list of concretely-named real
alternatives (never options invented just to make the question fit the
tool) — the Gate section's own yes/no confirmation is exactly that case,
since by then the decision is already locked and the only remaining
question is a closed approve/reject.

## Logging each decision

After each answer, confirm the decision back and assign it a stable,
incrementing per-item id in the item's own local `D<n>` numbering,
starting at 1 and counting up by one for each new locked decision, and
add its row to CONTEXT.md's decisions table (Step 3): the D-ID, a
one-line summary, its rationale, and its relation — `none`, or
`supersedes:<old-D-ID>` when it explicitly revises an earlier D-ID in
the same CONTEXT.md. Rows are appended, never rewritten. When an answer
settles what a fuzzy term means, pin the term the same way. If one answer contains several decisions, lock the one the
question asked about and surface the rest as separate candidate
decisions, one at a time. Scope creep — a new feature, adjacent work not
actually asked for — gets one line marking it deferred, then the current
question continues.

## The questions-door park round trip

Use the questions door for any question that cannot be settled without
the owner and the item cannot simply wait in conversation for — the real
`advise` interaction. Ask it (stage `exploring`; the five parts, or only
what/cause/scope under the discovery exception), then park the item on
it:

```bash
fgos questions ask --input - --ref "case:<runId>#exploring"   # or plan:<dir>
fgos backlog set "<id>" --status awaiting-human --waiting-on "<q-id>"
```

Only the owner answers (`fgos questions answer`; an agent is refused
`answer-not-owner`). When the answer is in, read it, acknowledge it and
resume the item, then lock it as a D-ID:

```bash
fgos questions show "<q-id>"
fgos questions ack "<q-id>"
fgos backlog set "<id>" --status todo
```

An item is only legitimately blocked on a person while it actually sits
in that parked state. The live conversational questions this step asks
the rest of the time (the common case) park nothing.

## Writing CONTEXT.md

Write `docs/history/<feature>/CONTEXT.md` covering: the feature boundary,
the locked decisions table with D-IDs, pinned terms, the scout paths and
evidence cited, canonical references, and any outstanding questions
deferred to planning. Concrete language only — no placeholders, no TODOs,
no vague preferences. Keep the `## Discovery` section discovery wrote,
if the file already has one.

Put a heading with this exact text (nothing appended on that line, and
not translated) directly above the decisions table:

```markdown
## Locked decisions
```

The table under it holds one row per locked decision, as logged above;
CONTEXT.md is the only record of them.

Readers find this section with a literal-text match on the exact heading
above (a child's cited D-IDs, footprint paths). Any other wording — a
translated heading, a numbered variant — makes them miss the section
entirely and silently come back empty.

End the doc with a section using this exact heading (nothing appended on
that line), body `None` when every candidate question was locked or
deferred, or a real list of what is still open for `fgos-coding-planning`
otherwise:

```markdown
## Outstanding questions

None
```

This is the section the open-items check of `fgos gate check` reads to
decide whether this skill's own Gate can auto-approve instead of asking a
person — a missing
or misworded heading, or a body that doesn't start `None`, fails that
check closed and forces the question every time, even when nothing is
actually outstanding.
