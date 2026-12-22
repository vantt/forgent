# Phase 4: dispositions of the judge and validate findings

Case `wf-run-1797931017417-d73de1d2`, judge `unit-run-1797931023288-f747de2f`, validate `unit-run-1797931154228-fc9fc1a4` (ready with constraints). No owner question.

| Finding | Decision |
|---|---|
| "How to judge each fact" has no criteria | One short criterion per fact: mission cites `mission-boundary`, tier cites `product-priority-order`, effort follows discover's `size`, risk follows discover's `rigor`. `core/choice/kinds.yaml` is the model prior only. |
| Text and call of the intake prior | One `fgos choose` call with the kinds domain, intent, row-mission and row-tier on the text as received; settle when the later judgment differs. Phase 5 narrows its rule to: no row is opened until the intent is clear. |
| Carrier of a dispatched discover's effort and risk | One fixed line in its report and in the `## Discovery` verdict of `CONTEXT.md`, with the mapped values and the evidence text; the dispatcher checks vocabulary and evidence before it writes. |
| When a held value may be replaced | Levels: from text only, researched, from decisions locked. Replace a differing value only from the same or a higher level; write nothing when equal; replace an owner's correction only with new evidence that names it. |
| `--fact-source` of skill writes | `set`, the default: the skill's judgment is final. `decide` stays for the backfill. |
| Generated copies of the fragment | Part of this phase: `npm run build:skills`, never edited by hand. |
| Discover's classification `risk` is another vocabulary | The fragment says it is never passed to `--risk`. |
| `gate risk` answers `ask` for some heads in the table | rejected: it has no row, so it is not forwarded and runs locally as a read (phase 1 report, section 1). |
