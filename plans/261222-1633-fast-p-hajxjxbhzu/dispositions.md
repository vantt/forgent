# Dispositions of the plan validation findings

Validation run `unit-run-1797932322864-572376bd` (outcome `findings`), read by the lead.

| Finding | Disposition | What was done |
|---|---|---|
| `store::read_unit` is private, so the brief's "rule file reader" is not callable | accepted | The brief copies the one tracked rule file into the fixture and reads it with the public `store::read_corpus` |
| Cutting frontmatter in the test file breaks the authority door `read-a-yaml-frontmatter-block` | accepted | The brief forbids it |
| The entry persona file is required, not optional | accepted | The brief requires `core/agents/secretary.yaml` in the fixture |
| A global config can override `startContext.entryPersona` | accepted | The fixture sets it in its project config |
| Pinning the persona does not help when `HOME` is unset | rejected | Every test that reads the effective config shares this; it is not the failure of this row |
| The slice writes outside the plan's footprint | rejected | The path was widened before the case opened (`fgos supervisor footprint`); the pending widen is rendered into `plan.md` at the next checkpoint |
| "Linked worktrees carry no `.fgos`" holds only for worktrees fgOS creates | accepted | The brief says so; the fixture covers both kinds |
