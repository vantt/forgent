# task-spec: judge-ambiguity

domain: coding | stage: discover | role: implementer | requires-skill: fgos-coding-discovering

## Input
- An item at stage `discover`, `title`/`refs` already committed
  (`fgos backlog show <id>`).
- Any earlier discovery verdict already written in the item's discussion.

## Output
- A verdict, `clear` or `unclear`, returned to the caller (in a Workflow case it is the answer of the
  `discovery` step, recorded as `fgos-workflow` says). The skill never moves
  the stage.
- When the host dispatches it (`fgos workflow start coding/discover --item
  <id>`), a read-only worker: the verdict is returned as the `discovery`
  field of the result claim, in the form the prompt states, and the worker
  writes nothing; the host writes the discussion and records the facts.
  The claim is `done`, with one of these forms; a missing part or an unknown
  word makes the run unfinished, except the `effort` and `risk` of
  `valueFacts`: the host takes both from `size` and `rigor`:

```json
{"discovery": {"verdict": "clear", "summary": "...", "decisions": ["..."], "verify": "<command>",
  "evidence": ["file:line - fact"], "size": "light|standard|heavy", "rigor": "low|standard|high|critical",
  "valueFacts": "value-facts: effort=<S|M|L> risk=<low|medium|high> level=<from text only|researched|from decisions locked> evidence=<one line>",
  "footprint": ["<repo-relative path the change touches>"]}}
{"discovery": {"verdict": "unclear", "summary": "...", "missing": "<the exact question to ask>",
  "evidence": ["file:line - fact"]}}
```
- On `clear`: no doubt is left. A `clear` with `rigor` `high` or `critical`
  names in `evidence` the safe way to make the change and the way back, each
  as checked. Also the item's real `verify` command, and
  the value facts effort and risk: the `value-facts:` line of
  `core/skills/_shared/value-facts.md`, or the write itself when the session
  can write. An `unclear` verdict has neither.
- **Dispatcher's duty:** check the line and write it to the row before doing
  anything else with the verdict.
- On `unclear`: `missing` is the exact question to ask, with its evidence, so
  shaping can ask it at once. `unclear` means every open point was looked
  into and a doubt is left: a guessed part of the outcome, done-criteria or
  approach, a high risk with no checked safe way and way back, or a choice
  only the owner can make (even with full technical evidence).
- Research that did not finish is returned as unfinished, with what is left
  (a dispatched worker: claim status `blocked`, `blocker` says what is
  left, no `discovery` field), never as `unclear`.

- Run inside `coding/shape`, the verdict goes back to the shaper: nothing is
  written to the discussion or the row, and nothing is settled.

## Gates
- None owned at this stage — the verdict itself is the only checkpoint,
  and it is machine-alone (no gate fires here).

## Verify-template
- N/A — this stage produces the item's own verify command, it does not
  run one itself.
