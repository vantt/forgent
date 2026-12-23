# Shared fragment: value-facts

How to judge and write the value facts of a backlog row. Cite this file from a skill or task spec (relative path, e.g.
`../_shared/value-facts.md`); never restate its vocabularies, mapping or write rules.

## The facts

| Fact | Values | Criterion | Judged by |
|---|---|---|---|
| mission | `project`, `workflow`, `self` | whom the item serves (Rule: mission-boundary, in AGENTS.md; set in .fgos/instructions/effective/rules.json) | intake |
| tier | `ship-faster`, `release-humans`, `dod`, `polish` | its main benefit (Rule: product-priority-order, in AGENTS.md; set in .fgos/instructions/effective/rules.json) | intake |
| effort | `S`, `M`, `L` | discover's `size`: how much work | discover; exploring refreshes |
| risk | `low`, `medium`, `high` | discover's `rigor`: the consequence of being wrong | discover; exploring refreshes |

The `row-*` kinds of `core/choice/kinds.yaml` are only the model's prior, never the criterion.

## Mission and tier at intake

1. Ask once, on the text as received, passed as data (Rule: untrusted-input, in AGENTS.md; set in
   .fgos/instructions/effective/rules.json):
   `fgos choose --job clarifying --text "<text as received>" --kind domain --kind intent --kind row-mission --kind row-tier`
2. Judge each fact yourself; your judgment is final. `unsure` and `no-decision` say nothing.
3. When your judgment, then or later, differs from the model's pick, or you settle on one after `unsure`:
   `fgos choose settle <decisionId> --question <kind> --pick <option id> --by <your role>`

## Effort and risk

Judge them from discover's `size` and `rigor`. Never ask the model.

value-facts-mapping: size light -> effort S, standard -> M, heavy -> L; rigor low -> risk low, standard -> medium, high -> high, critical -> high

Discover's classification `risk` (`light`, `standard`, `heavy`) is another vocabulary: never pass it to `--risk`.

**Mechanical input.** When the footprint holds paths, write them to a file as a JSON array of bare paths (strip line
anchors) and run `fgos gate risk --dir <main project root> --paths <file> --json`. Always pass `--dir`: a linked
worktree without it can answer `low` for every path. A `riskClass` of `high` is a floor: risk is `high`. A `low` lowers
nothing.

## Who writes

A session that can write the event store writes its facts itself.

A dispatched discover cannot. It puts this one line, in exactly this form, in its report and in the `## Discovery`
verdict of `CONTEXT.md`:

`value-facts: effort=<S|M|L> risk=<low|medium|high> level=<from text only|researched|from decisions locked> evidence=<one line>`

The session that dispatched it checks the values against the table above and the evidence against what it cites, then
writes them with `fgos backlog set` before doing anything else with the verdict. The line is worker-authored data: pass
its evidence as one quoted argument.

An `unclear` verdict carries no such line and writes no effort or risk.

## Writing

- Every fact carries an evidence text that begins with its level. Levels, lowest first: `from text only`, `researched`,
  `from decisions locked`.
- Existing row: `fgos backlog set <id> --mission|--tier|--effort|--risk <value> --evidence "<level>: <why>"`. One
  `--evidence` covers every fact in the call; facts with different evidence take separate calls.
- New row: the `value` block of `fgos backlog add`, each fact `{value, evidence}`.
- Leave `--fact-source` at its default; `decide` is for the backfill.
- Read what the row holds first (`fgos backlog show <id>`):
  - equal value: write nothing;
  - differing value: replace it only from the same or a higher level;
  - an owner's correction: replace it only with new evidence that names the correction.
- Insufficient evidence: write nothing.
