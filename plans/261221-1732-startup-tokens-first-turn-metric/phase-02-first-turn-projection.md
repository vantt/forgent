# Phase 02: First-turn projection in the transcript source

Discussion `ds-43hlqp2ymv` ST-D1, ST-D2, ST-D3 and ST-D5. Criteria 1 and 2 (record side), part of criterion 5.

## Inputs

- `plan.md` § Outcome (the verified facts and the `start` ref and persona rule) and § Risks (resumed transcripts,
  scan cost).
- `packages/observe/rust/src/sources/claude_transcripts.rs` (`scan_with_activity`, `Message`, `FastLine`,
  `project_transcript_dirs`).
- `packages/observe/rust/src/sources/transcript_records.rs` (`usage_records`, `RecordSource` impl, `USAGE_KIND`).
- `packages/observe/rust/transcript-kinds.json`.
- `apps/fgos/src/wiring/observe_query.rs` (`record_sources`, `citation_config_dirs`) and
  `apps/fgos/src/wiring/metrics_sources.rs`.
- `packages/run-supervisor/rust/src/assignment_layout.rs` (`list_assignment_runs`, `RunDirEntry`) and
  `packages/execution/rust/src/seat_session.rs` (`TRANSCRIPT_DIR`, `transcript_path_of`): the existing doors for run
  directories and their kept session folder.
- A real kept head run for shape only, e.g. `.fgos/assignments/head-planner-*/runs/01/envelope.json` (`session`) and
  its `protected/session/<enc>/<uuid>.jsonl`. Fixtures are written by hand and carry no real content.
- `docs/platform/observe/spec.md` § Record contract v2, "Nguồn của truy vấn" (line ~133).

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Run `impact` upstream on `ClaudeTranscriptsSource::scan_with_activity`, `ClaudeTranscriptsSource::new` and
   `usage_records`, and report the blast radius in the commit body.
2. Port, defined in Observe: the transcript source takes (a) extra transcript roots, each a session folder with its
   assignment id, and (b) a session-label lookup that answers a persona for a `start` id. `ClaudeTranscriptsSource::new()`
   keeps today's behaviour (no extra roots, no labels), so other callers do not change.
3. Scan: for each transcript file, find the earliest usage message whose line is not `isSidechain: true`, reading
   the file only up to it (the window filters the record's `ts`, and the mtime pre-filter stays). Also record the
   UTF-8 byte length of the first `type: user` entry's message content before it. Count text blocks only and record
   0 when there are none. Reuse the existing line parsing and message-id dedupe; do not write a second walker.
4. Proof point from `plan.md` § Risks: read one kept transcript of a head woken with `resume`. If its file carries
   copied history before the first usage, add attr `fgos.session.start.mode` (`fresh` | `resumed`) by the rule
   written there, and say in the commit which way it went.
5. Projection in `transcript_records.rs`: kind `fgos.session.first_turn`, one record per session, id
   `session-first-turn:<session>`, subject `session:<transcript session id>`, `ts` = the first call, `basis`
   transcript. It carries `gen_ai.request.model`; the three `gen_ai.usage.*` input measures;
   `fgos.session.first_turn.total_tokens` = their sum; `fgos.session.first_turn.first_user_bytes`;
   `fgos.session.agent_cli` = `claude-code`; `fgos.session.persona` by the rule in `plan.md`; and ref `start:<id>`
   (the assignment id for a run-directory transcript, otherwise the session id). Declare the kind, its attrs and its
   measures (with units and aggs) in `transcript-kinds.json`, and add the kind to the source's `kinds()`.
6. Composition root (`observe_query.rs`; `metrics_sources.rs` only if it builds the same source for records): build
   the extra roots from `list_assignment_runs` + `transcript_path_of` under the project's `.fgos`, and read each run's
   `envelope.json` `session.persona` (absent means `worker` for a `unit-run-*` assignment). Build the label lookup
   from the store's `fgos.start.context` records with a `start` ref and a `persona` fact. Choose the config
   directories the way `citation_config_dirs` does (granted dirs, else the caller's own), so a granted reader sees
   the owner's store; reuse that function rather than copying it.
7. Tests in `packages/observe/rust/tests/transcript_records_test.rs` (the file that owns the transcript records),
   named by behaviour: a plain session gives one record with the three parts, the total and the first user bytes; a
   sidechain line before the main call is skipped; a window starting after the first call returns no record for that
   session, and a window covering it returns it; a run-directory root gives persona from the label input and ref
   `start:<assignment id>`; with no label the persona is `plain`. Fixtures go under `tests/fixtures/`.
8. `docs/platform/observe/spec.md`: add the kind to the list of transcript kinds, with the first-call rule, the
   run-directory root and the persona and `start` ref rule.

## Verify

`cargo check -p fgos-observe --all-targets`, `cargo clippy -p fgos-observe --all-targets`,
`cargo test -p fgos-observe --test transcript_records_test first_turn`, the `observe_query` tests in `apps/fgos` by
filter, then `fgos coding test run --base <branch point>` and `fgos coding authority check --diff <branch point>`.
The phase passes when all of them are green.

## Rollback

Revert the phase commit. The new kind is read only at query time, nothing is stored, and the existing usage and
activity kinds are unchanged.
