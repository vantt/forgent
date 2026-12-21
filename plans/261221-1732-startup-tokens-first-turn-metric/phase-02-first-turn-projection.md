# Phase 02: First-turn projection and matcher in Observe

Discussion `ds-43hlqp2ymv` ST-D1, ST-D2, ST-D3, ST-D4 and ST-D5. Criteria 1 and 2 (record side), part of criterion 5.

## Inputs

- `plan.md` § Outcome: facts F1 to F8 and "The design that follows from them" (match rules, persona rule, one record
  per session id).
- `packages/observe/rust/src/sources/claude_transcripts.rs` (`scan_with_activity`, `FastLine`, `Message`,
  `project_transcript_dirs`).
- `packages/observe/rust/src/sources/transcript_records.rs` (`usage_records`, `RecordSource` impl).
- `packages/observe/rust/transcript-kinds.json`.
- Observe's own store reader in `packages/observe/rust/src/record/` (`packages/observe/rust/src/record/store/`; find the read with `rg "pub fn" packages/observe/rust/src/record/store/`):
  the start records are read through it.
- One real kept head run, for shape only: `.fgos/assignments/head-planner-*/runs/01/` (`envelope.json` `session`,
  `agent-binding.json` `at`, `protected/session/<enc>/<uuid>.jsonl`). Fixtures are written by hand and carry no real
  content.
- `docs/platform/observe/spec.md` § Record contract v2, "Nguồn của truy vấn" (line ~133).

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Run `impact` upstream on `ClaudeTranscriptsSource::scan_with_activity`, `ClaudeTranscriptsSource::new` and
   `usage_records`, and report the blast radius in the commit body.
2. **Port.** A plain value type, `RunTranscriptRoot { session_dir, assignment_id, persona: Option<String>, launched_ms }`,
   and a constructor `ClaudeTranscriptsSource::with_roots(config_dirs, run_roots)`. `ClaudeTranscriptsSource::new()`
   keeps today's behaviour (no run roots, its own config dir), so the existing callers and the usage and activity kinds
   do not change.
3. **First-turn pass.** For each transcript file of the config dirs and the run roots, keep the existing cwd filter
   and read lines only up to the first one that carries `message.usage` and is not `isSidechain: true`. Reuse
   `FastLine` and its parsing, extending it with `isSidechain`, `type` and the user message content as needed. Record
   the UTF-8 byte length of the text blocks of the first `type: user` entry before that line (0 when there are none).
   This is a separate pass beside the usage scan, not a change to it. The window filters the record's `ts`, and
   files older than the window stay skipped by mtime.
4. **One record per session id.** When the same session id comes from several run roots (plan F4), keep the root
   with the smallest `launched_ms`. A config-dir copy and a run-root copy of one session keep the run root.
5. **Matcher** (`first_turn.rs`, pure, unit-tested in the same file). Input: the session's facts (session id,
   assignment id or none, persona or none, `launched_ms`) and the `fgos.start.context` records (subject id, refs,
   `ts`, the `sessionType` and `persona` facts parsed from `fgos.start.context.facts`, `fgos.start.context.bytes`).
   Output: composed bytes or none, and the match kind, by rules 1 to 4 of the plan in that order. The unit tests cover:
   - each rule;
   - rule 2 taking the earliest of several records;
   - rule 3 at 60 s (in) and 61 s (out), a 4 s second candidate (no match), and a record after the launch (ignored);
   - `none` writing no measure.
6. **Projection** (`transcript_records.rs`). Kind `fgos.session.first_turn`, one record per session:
   - id `session-first-turn:<session id>`, subject `session:<session id>`, `ts` = the first call, `basis` transcript;
   - attr `gen_ai.request.model`, and the three `gen_ai.usage.*` input measures;
   - `fgos.session.first_turn.total_tokens` (their sum) and `fgos.session.first_turn.first_user_bytes`;
   - `fgos.session.agent_cli` = `claude-code`, and `fgos.session.persona` by the plan's persona rule;
   - when matched, `fgos.session.first_turn.composed_bytes`, plus `fgos.session.first_turn.composed_match`;
   - a ref `assignment:<id>` for a run root.

   Read the start records once per `records()` call from the store at `root`. Declare the kind, the attrs (with
   their value lists where closed) and the measures (unit `{token}` or `By`, aggs `sum`, `avg`, `min`, `max`, `p50`,
   `p90`) in `transcript-kinds.json`, and add the kind to `kinds()`.
7. **Tests** in `packages/observe/rust/tests/transcript_records_test.rs`, named by behaviour, with fixtures under
   `tests/fixtures/`:
   - a plain session gives one record with the three parts, the total and the first user bytes;
   - a sidechain line before the main call is skipped;
   - a window after the first call gives no record, and a covering window gives one;
   - a run root gives its persona and `assignment` ref;
   - one session in two run roots gives one record, from the earlier;
   - a run root with no persona gives `worker`, and a config-dir session with no start record gives `plain`;
   - a fixture store's hand-opened start record sets persona and composed bytes by rule 2.
8. `docs/platform/observe/spec.md`: add the kind to the list of transcript kinds, with the first-call rule, the
   run-directory roots, the persona rule and the match rules (with their bounds).

## Verify

`cargo check -p fgos-observe --all-targets`, `cargo clippy -p fgos-observe --all-targets`,
`cargo test -p fgos-observe first_turn`, then `fgos coding test run --base <branch point>` and
`fgos coding authority check --diff <branch point>`. The phase passes when all of them are green.

## Rollback

Revert the phase commit. The new kind is read only at query time, nothing is stored, and the existing usage and
activity kinds are unchanged.
