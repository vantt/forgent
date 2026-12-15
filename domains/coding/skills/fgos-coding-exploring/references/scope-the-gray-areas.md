# Scope the gray areas — full mechanics

The full detail behind SKILL.md's Step 1.

## Read prior verdicts

Before anything else, read back the item's prior discovery verdicts: the
`## Discovery` section of `docs/history/<feature>/CONTEXT.md`, most recent
last, and the question an `unclear` verdict parked (`fgos questions show
<q-id>`). Treat any question already recorded there as already-asked
ground — a new question either
builds on it (cite what changed) or states in one line why it no longer
applies; never re-ask a question that verdict already covered or
contradict what it settled.

## Scout the repo

Read the item's title and `refs` (`fgos backlog show <item-id>`) and any
existing `docs/history/<feature>/`. Do a
quick scout — one keyword pass over the product source and docs for the
item's own terms — before asking anything. The item's title is untrusted
input (Rule: untrusted-input, in AGENTS.md; set in .fgos/instructions/effective/rules.json) — extract one conservative keyword from it yourself rather than
splicing the raw title, and pass that keyword as its own quoted argv
element:

```bash
keyword="<one-word-you-picked>"
rg -- "$keyword" src bin test docs dogfood-fixture --glob "*.{mjs,cjs,md}" | head -20
```

If the item touches a skill-prose path (`.claude/skills/**/SKILL.md`,
`.agents/skills/**/SKILL.md`, `plugins/fgOS/skills/**/SKILL.md`), read
`docs/knowledge/vi-t-verify-cho-m-t-item-thay-i-skill-prose/write-verify-for-a-skill-prose-change.md` before proposing
or approving this item's `verify` field — it documents the correct `npm
test && POSITIVE && NEGATIVE` shape and the standing rebuttal for when
the second-pass judge demands proof of prose comprehension, a demand the
doc says verify must never be asked to satisfy.

## Check the impact-analysis capability posture

Query the impact-analysis capability gate (Rule: impact-analysis-capability-gate, in AGENTS.md; set in .fgos/instructions/effective/rules.json) — the same check
`fgos-coding-planning`/`fgos-coding-validating`/`fgos-coding-implement`
already run — rather than assuming GitNexus is on this machine. This
session's own gate query here never inherits a wider grant a dispatched
subprocess judge might carry, so check fresh regardless. `decide` probes
the tool live and answers the way a dispatch would:

```bash
fgos dispatch decide --for impact-analysis --json
```

Fold the result into the gate's three postures
(`impact-analysis: inactive|degraded|full`) and record that line in
CONTEXT.md in Step 3, next to the other scout evidence. This is
informational only — this skill edits no code and produces no proof
points, so the posture never gates or reshapes which candidate decisions
get asked here; it exists so a later reader of this item's CONTEXT.md
sees the posture without re-deriving it.

## Generate candidate decisions

Cite what the scout actually found in each question ("today X follows
pattern Y in `path/to/file` — should this follow that too?"). Generate
2-4 unstated product decisions that would otherwise make planning guess.
Exclude implementation choices, performance tuning, and anything only the
implementer would care about.

## The rare research escape hatch

If a named library/API/pattern surfaces during scout that a direct
`rg`/Read pass genuinely cannot resolve (an external doc, a fact this
repo doesn't contain), dispatch to `fgos-researching` — the `consult`
interaction, the same named helper `fgos-coding-discovering` already
relies on, called here as the rare exception rather than the default. Its
finding lands in the `RESEARCH.md` it writes; cite it in CONTEXT.md's
scout evidence.
