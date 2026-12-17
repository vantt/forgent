# Debt: transcript and memory text curation (phase 5 step 5, criterion 8)

Owner question Q1 (`plan.md`, Owner questions) is unanswered, so its default B applies: phase 5 built only the count
part. This note names what is missing.

## Built (count part)

- Source `fgos.transcript.citation` (`packages/observe/rust/src/sources/transcript_citations.rs`): per rule id and
  memory name, the transcripts that cite it and the first matching line, a zero record for a needle nothing cites,
  no transcript text, a byte cap with a `transcript-scan-cut` health note, and a `transcript-scan-empty` note when no
  transcript is readable.
- View `core/coach/observe/definitions/rule-evidence.v1.query.json` and the procedure
  `core/skills/fgos-coach/references/curation.md` (a zero count is a deletion candidate, proposed as a new version).

## Missing

Step 5 of `phase-05-curation.md`: read at most `coach.maxTranscriptsPerRun` transcripts citing the chosen rules or
memories, analyse each on its own (followed, ignored or contradicted), run one consolidating pass, and propose a new
version of a memory store with duplicates merged and contradictions marked `CONFLICT: A says ... (source, date); B
says ... (source, date)`, drafts under `.fgos/observe/private/coach/<run>/`, the input store unchanged. Criterion 8
(`[debt-ok]`) stays unmet. `coach.maxTranscriptsPerRun` is registered config that nothing reads yet.

## Why

A coach is a confined head. Its sandbox hides `~/.fgos/private` and every other private home, where Claude transcripts
and auto-memory live, and keeps `.fgos/` read-only (`docs/platform/agent-confinement/spec.md` §9.3). Reading that text
needs a read grant the coach does not have; no sandbox or permission was widened.

## What unlocks it

Q1 answered **A**: a read-only bind of this project's `<claude config dir>/projects/<encoded project>/` directories
(transcripts and `memory/`) for the `coach` persona only, plus one writable `.fgos/observe/private/coach/`. That is a
new grant kind in the confinement driver and its spec, then step 5 as written, proven by phase 7's live curation case.
