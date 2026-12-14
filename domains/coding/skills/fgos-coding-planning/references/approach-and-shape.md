# Approach and Shape — full mechanics

The full detail behind SKILL.md's Step 2 (Approach) and Step 3 (Shape).

## Approach

Write the chosen path and the alternatives rejected along the way, a risk
map (component / how risky / what would prove it), the files likely
touched, and the order they need to happen in. Before fixing that order,
run `fgos graph --json` and read its `criticalPath` and `topUnblock`
fields — let those inform which piece goes first instead of ordering by
judgment alone. To check that the planned pieces' footprints do not collide,
run `fgos resource-check --units <file.json>` (or `--plan <dir>`); `fgos graph` reads Work, not a draft. Cite the CONTEXT.md decision each choice honors. A medium
or high risk in the map needs a proof point at `fgos-coding-validating`,
not a guess here.

Before writing a proof point that would lean on blast-radius evidence, apply the impact-analysis capability gate
instead of assuming GitNexus is on this machine (Rule: impact-analysis-capability-gate, in AGENTS.md; set in .fgos/instructions/effective/rules.json). Record the
resulting posture (`impact-analysis: inactive|degraded|full`) in `plan.md` next to that proof point.

If a named library/precedent surfaces that neither CONTEXT.md nor a
direct read resolves, dispatch to `fgos-researching` — the rare
`consult` interaction, not the default path:

```bash
fgos handoff "<id>" --to researcher --reason consult --outcome "<finding, one line>" --dir "$root"
```

## Shape

Write (or enrich) `plan.md` scaled to the mode: a direct note for `tiny`,
one open question for `spike`, a short plan for `small`, a phased plan
for `standard`, a fuller map for `high-risk`. Sketch the concrete cases
worth proving against — empty/boundary input, existing behavior that
must not regress, concurrent access, partial failure — at a depth
matching the mode; a `tiny` item does not need the same sketch a
`high-risk` one does.

Every `plan.md` states its approved goal (outcome and acceptance) as the frame
near the top; `paths:` (files/contracts it may change) and `budget:` (lines added to src and
test — deletions are never capped — and days) stay as the planner's estimate and are
labelled as such, widened by the plan's own lead path, not by an owner question
(`../../_shared/owner-communication.md#when-to-ask`).

End `plan.md` with a section using this exact heading (nothing appended
on that line), body `None` when nothing is outstanding, or a real list
otherwise:

```markdown
## Outstanding questions

None
```

Same convention `fgos-coding-exploring` already writes into CONTEXT.md,
read by the same open-items check of `fgos gate check` at
`fgos-coding-validating`'s own Gate (this skill has no gate of its own —
see SKILL.md's "No gate here"). In the common case this reads `None`:
Step 6 already routes any newly-discovered *material* question back into
CONTEXT.md before this section is ever written, so a real item here
should be rare.
