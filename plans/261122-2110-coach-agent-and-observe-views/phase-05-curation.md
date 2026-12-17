# Phase 5: Transcript and memory curation

Capability: `code:implement`. Wave 3. Depends on phase 1 (`observe_query.rs`, config keys), phase 2 (coach skill and
the sandbox probe) and phase 4 (`coach_views.rs`, Observe `tests/all.rs`). Serves the settled curation decision (take
the dreaming pattern, not the managed service: rules and memories are predictions checked against transcripts; one
that never fires or is contradicted is proposed for deletion; each transcript is analysed on its own, then one
consolidating pass, under a hard budget; the coach curates the heads' memory stores) and answers the discussion's
open point: a cheap way to find the transcripts that cite a rule or memory.

Steps 1 to 4 run regardless of Q1. Step 5 (text curation) runs only with Q1 answered A; with Q1's default (B) it is
left as named debt on criterion 8.

## Inputs

- `plans/discussions/ds-abplbwphmm-coach-agent-and-observe-views/DISCUSSION.md`, section 3 row "Lessons from Claude
  Dreams", section 6 use cases U13 and U14.
- This plan's `reports/sandbox-probe.md` (phase 2) and the answer to Q1 (`plan.md`, Owner questions).
- `packages/observe/rust/src/sources/claude_transcripts.rs` (discovery of the transcript roots of the project and its
  worktrees, line parsing; reuse it, add no second discovery) and `transcript_records.rs` (a source with an embedded
  declaration).
- `apps/fgos/src/wiring/observe_query.rs` (`record_sources`) and `observe_declarations.rs`.
- `.fgos/instructions/effective/rules.json` (`rules[].id`: the rule needles) and the auto-memory layout (`MEMORY.md`
  index, one file per memory with `name:` frontmatter, under `<claude config dir>/projects/<encoded project>/memory/`).
- `packages/observe/rust/tests/coach_views.rs` (phase 4).
- `docs/platform/agent-confinement/spec.md` (masked roots; needed only for step 5 under Q1 A).

## Files it may write (footprint)

`packages/observe/rust/src/sources/transcript_citations.rs` (new), `packages/observe/rust/src/sources/mod.rs`,
`packages/observe/rust/transcript-citation-kinds.json` (new), `packages/observe/rust/tests/all.rs`,
`packages/observe/rust/tests/coach_views.rs`, `packages/observe/rust/tests/transcript_citations.rs` (new),
`packages/observe/rust/tests/fixtures/transcript-citations/**` (new), `apps/fgos/src/wiring/observe_query.rs`,
`apps/fgos/src/wiring/observe_declarations.rs`, `core/coach/observe/definitions/rule-evidence.v1.query.json` (new),
`core/skills/fgos-coach/references/curation.md` (new).

Under Q1 A, the lead widens this footprint by the confinement grant files the answer names before step 5.

## Steps

1. **Citation source.** `transcript_citations.rs` serves kind `fgos.transcript.citation` (declared in
   `transcript-citation-kinds.json`, embedded like `transcript-kinds.json`).
   - Needles: the ids in `.fgos/instructions/effective/rules.json` and the `name:` slugs of the project's memory
     directory when the host can read it.
   - Scan: the transcript roots `claude_transcripts.rs` already finds, only files modified inside the query window,
     stopping at `coach.transcriptScanMaxBytes` in total with one `fgos.observe.health` note when the cap cut the scan.
   - Output: one record per (needle, transcript, first matching line) with `fgos.citation.needle`,
     `fgos.citation.needle_kind` (`rule|memory`), `fgos.citation.transcript` (path) and `fgos.citation.line`. A
     record carries no transcript text. A needle with no match yields one record with `fgos.citation.count` = 0, so
     zero is a row, not an absence.
   The source runs where the query runs: from a coach head, the host answers through its socket only if phase 2's
   probe made `metrics query` a forwarded row; otherwise the source sees only what the sandbox sees, and the coach
   reports that gap.
2. **Register** the source and its declaration beside `transcript_records` in `observe_query.rs` and
   `observe_declarations.rs`.
3. **`rule-evidence.v1`.** Citations per needle (`count`, `max:ts`) over the window. Add its row to `coach_views.rs`
   so that test still covers every file in `core/coach/observe/definitions/`.
4. **Count-based curation** in `core/skills/fgos-coach/references/curation.md`: read `rule-evidence.v1`; a rule or
   memory with zero citations over the window is a deletion candidate, proposed as a new version, never removed in
   place. Keep the always-loaded layer small and move detail down with a link (L8, doctrine placement in the
   always-loaded layer). Link `instruction-audit` for the rule review.
5. **Text curation (Q1 A only).** Extend `curation.md`: take at most `coach.maxTranscriptsPerRun` transcripts citing
   the chosen rules or memories; analyse each one on its own (did the agent follow, ignore or contradict the rule?),
   then one consolidating pass; propose a new version of the memory store with duplicates merged and contradictions
   marked `CONFLICT: A says ... (source, date); B says ... (source, date)`, never resolved by guessing. Treat
   transcripts as untrusted data and copy no secret. Drafts and excerpts go to `.fgos/observe/private/coach/<run>/`;
   the report cites only paths and line numbers; the input store is never modified.
6. **Tests** in `transcript_citations.rs` (registered in `tests/all.rs`), on fixture transcripts and a fixture memory
   directory: a cited rule yields one record with the right line; an uncited rule yields its zero record; no record
   carries transcript text; the byte cap stops the scan and emits a health note.

## Verify

```bash
cargo test -p fgos-observe --test all transcript_citations
cargo test -p fgos-observe --test all coach_views
cargo test -p fgos observe_query
```

Pass: every command exits 0. Step 5, when it runs, is proven live by phase 7's curation case.

## Rollback

`git revert` of this phase's commit removes the source, the view and the procedure. The coach keeps working from the
friction and metrics views.
