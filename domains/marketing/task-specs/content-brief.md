# task-spec: content-brief

domain: marketing | role: researcher | reason: brief

## Input
- The owner's request: topic, goal, channel and format, the action the reader should take, and any claim the piece must
  or must not make.
- The project's brand record and audience notes (`fgos/knowledge/marketing/*.md`).
- `source_piece`, when the piece is derived from one already written: the repo path of the original.

## Output
- A brief: audience, goal, one main message, channel and format, call to action, `source_piece` (`none` or the path).
- A claim table: each claim the piece may make, its source, and the conditions that limit it. A claim with no source is
  listed as unusable.
- Gaps: what is unknown, and any audience statement that is assumed rather than observed.

## Gates
- `NEEDS_CONTEXT` when the brand record is missing or the request names no channel or goal.
- `blocked` when `source_piece` is itself derived (it declares a `source_piece` other than `none`).

## Verify-template
- N/A.
