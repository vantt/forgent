# Rule and memory curation (U13, U14)

A rule or a memory is a prediction: "an agent will need this". A prediction that nothing in the transcripts ever
touches is a candidate for deletion. This reference covers the count part: the coach reads citation counts and never
transcript or memory text.

## Read the evidence

Run `fgos metrics query --def core/coach/observe/definitions/rule-evidence.v1.query.json --json`. One row per needle:
each rule id of `.fgos/instructions/effective/rules.json` (`needle_kind` `rule`) and each `name:` of this project's
auto-memory files (`needle_kind` `memory`). `sum:fgos.citation.count` is the number of transcript lines in the window
that name the needle; `max:ts` is the last one. A zero row is a needle nothing cited; its `max:ts` is the window edge,
not a citation.

Before trusting a zero, run `fgos metrics query --kind fgos.observe.health --json` and look for a record of subject
`transcript-citations`. Its `last_error` says why the zeros are not evidence:

- `transcript-scan-cut:` the scan stopped at `coach.transcriptScanMaxBytes` and older transcripts were not read. A
  zero is then a miss. Shorten the window instead of proposing a deletion.
- `transcript-scan-empty:` no transcript of this project was readable where the query ran. A coach whose
  `metrics query` runs inside its sandbox gets this, because the sandbox hides the transcript and memory directories:
  the memory rows are absent and every rule row is zero. Report it as a gap (friction class `coach-query-gap`) and propose nothing from these rows.

## What a count can propose

- **Zero over the window: a deletion candidate.** Propose it as a new version, never as an in-place removal: for a
  rule, the diff of its source unit under `core/instructions/` (or the outside tool's text); for a memory, the new
  `MEMORY.md` index line set and the file to drop. The proposal goes through step 6 of `SKILL.md` like any other and
  cites its goal and source line.
- **Cited, but only inside one subsystem's work: a move candidate.** Keep the always-loaded layer small (L8, the
  doctrine placement rule in `docs/platform/platform-foundations.md`): propose moving the detail down to the skill or
  area spec that needs it and leaving one line with a link.
- **Never propose from a count alone** to rewrite a rule's text, merge two memories or resolve a contradiction. Those
  need the transcripts read, which this coach does not do (see below).

For the review of the always-loaded rule surface itself (size, overlap, enforcement), use the `instruction-audit` skill
(`core/skills/instruction-audit/SKILL.md`) and cite its findings next to the counts.

## Not done: reading transcript and memory text

Analysing each transcript on its own (did the agent follow, ignore or contradict the rule?), then one consolidating
pass, and proposing a new version of a memory store with duplicates merged and contradictions marked, needs a
read grant to transcripts and memory that the coach's sandbox does not have. It is named debt of the coach plan
(`plans/261122-2110-coach-agent-and-observe-views/`, criterion 8, owner question Q1). Do not work around it: never
ask for the text through another head, never copy transcript text into a report.
