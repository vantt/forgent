# task-spec: fix-verify-red

domain: coding | stage: execute | role: implementer | requires-skill: fgos-coding-implement

## Input
- A failed run of the item's own `verify` command, or of the domain doctrine's
  pre-land verification — the real failure output.

## Output
- Either the code fixed so `verify` passes for real, or (never both at
  once) the `verify` command itself corrected if it was proving the wrong
  thing — never a loosened test just to make it pass.

## Gates
- None new — this task feeds back into `implement-item`'s own gates.

## Verify-template
- The item's own `verify`, unchanged unless the command itself was wrong.
