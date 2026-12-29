# task-spec: answer-question

domain: coding | role: advisor | reason: advise | authority: product-decisions | requires-skill: fgos-coding-shaping

## Input
- A question that has already passed the material/grounded/answerable
  filter — cites scout evidence, and the answer would actually change
  scope, behavior, data shape, or acceptance criteria.

## Output
- An answer, folded back into whatever artifact (the discussion, `plan.md`,
  the discovery verdict) the question came from, and recorded as a
  decision when it locks something durable.

## Gates
- None owned here. A human gate is not answered through this task: its question
  belongs to the human gate door (`fgos gate ask`) and only a human
  channel answers it.

## Verify-template
- N/A.
