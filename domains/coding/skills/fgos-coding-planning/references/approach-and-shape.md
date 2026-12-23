# Approach and shape — full mechanics

The full detail behind SKILL.md's steps 2 and 3.

## The lane

Record the lane `fgos-routing`'s Mode gate decided (tiny/small/standard/high-risk/spike, plus the flag count and which
flags applied) in `plan.md` with the literal `Mode: <lane>` label (e.g. `Mode: tiny`) — never renamed to `Lane:`; the
reality check reads this exact token. Above `small`, say why a smaller lane would not honestly cover the work. When no
lane was decided yet, apply `fgos-routing`'s Mode-gate section at that source instead of restating its thresholds; a
`Mode:` line an earlier round wrote is the answer and is never re-derived. It is prose in `plan.md`, never a field or a
value `stage` takes.

## Approach

Write the chosen path and the alternatives rejected, a risk map (component / how risky / what would prove it), the files
likely touched and the order they need. Before fixing the order, run `fgos backlog query order` and
`fgos backlog query top-unblock` and let them inform which piece goes first; where more than one piece could,
`fgos backlog query what-if <id>` per candidate shows which unblocks most. Cite the discussion's decision each choice
honors. A medium or high risk needs a proof point for the reader, not a guess here.

Before a proof point that leans on blast-radius evidence, apply the impact-analysis capability gate instead of assuming
GitNexus is on this machine (Rule: impact-analysis-capability-gate, in AGENTS.md; set in
.fgos/instructions/effective/rules.json), and record the posture (`impact-analysis: inactive|degraded|full`) in
`plan.md` next to it.

A named library or precedent that neither the discussion nor a direct read resolves goes to `fgos-researching` (the
rare `consult`); write its finding, in one line with its evidence, into `plan.md`.

For each new decision, function, module, verb or contract, write the **Authority map**
(`../../_shared/plan-contract.md` §3): the model row `fgos coding authority locate` returns, or `declare: <kind> <id>`,
and `survivor: <id>; retired: <path>` where it overlaps something that exists. Where the project has no model, `locate`
answers `authority: inactive`: record `authority: inactive` and go on.

## Shape

Scale the plan to the mode: a direct note for `tiny`, one open question for `spike`, a short plan for `small`, phases
for `standard` and above. Sketch the concrete cases worth proving: empty or boundary input, existing behavior that must
not regress, concurrent access, partial failure, at a depth matching the mode. State the approved goal (outcome and
acceptance) near the top; the footprint and budget (lines added to src and test, and days) stay the planner's estimate,
widened by the plan's own lead, not by an owner question (`../../_shared/owner-communication.md#when-to-ask`).

**Cut phases** where one honest piece is not enough (`../../_shared/plan-contract.md` §4). Each phase names exactly one
canonical capability (`../../_shared/planning-capability-awareness.md`, `../../_shared/capability-catalog.md`):
`code:implement` for implementation, `code:review`/`code:test`/`code:debug` for a piece reviewable, testable or
debuggable in its own right. Never pin executor, provider or model names: execution-time `decide` is the sole authority.

Each phase file names the one command that proves it done, the files it owns and the decisions it implements. It designs
no mechanics of running it. A phase that touches a skill-prose path (`.claude/skills/**/SKILL.md`,
`.agents/skills/**/SKILL.md`, `plugins/fgOS/skills/**/SKILL.md`) reads
`docs/knowledge/vi-t-verify-cho-m-t-item-thay-i-skill-prose/write-verify-for-a-skill-prose-change.md` before naming its
verify command. A verify command holding a backslash-escaped backtick (or anything an outer shell could strip) reads
`docs/knowledge/how-to-preserve-shell-escapes-when-transcribing-a-verify-com/preserve-shell-escapes-when-transcribing-a-verify-command.md`
first: a lost escape is usually still valid shell and fails much later.
