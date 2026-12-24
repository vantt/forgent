# task-spec: shape-discussion

domain: coding | stage: shape | role: implementer | requires-skill: fgos-coding-shaping

## Input
- An open discussion (`plans/discussions/<dir>/DISCUSSION.md`) with its source row.
- Any question and evidence already recorded in it (never asked again).

## Output
- The same discussion, `settled`, holding the outcome, constraints, non-goals and acceptance criteria, each criterion
  marked `[core]` or `[debt-ok]`, and its decisions in the D-ID table.

## Gates
- The owner's `Approve` to the question at stage `approve-end-state` is the acceptance. There is no other gate.

## Verify-template
- N/A. This task produces a discussion, not a code artifact.

## Collaboration

| Trigger | Call | To | Reason | Bóng về mang |
|---|---|---|---|---|
| A named library/API/concept the session cannot resolve from context surfaces mid-discussion | consult (sync) | researcher | consult | finding + clear/unclear |
| A question that passes the three filters cannot wait for the owner to be in the session | advise (async) | advisor | advise | answer, written back as a decision |
| No trigger matches | — pin as an assumption or leave it to `shape-plan` — | | | |
