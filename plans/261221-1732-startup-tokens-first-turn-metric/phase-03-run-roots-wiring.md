# Phase 03: Run-directory roots in the composition root

Discussion `ds-43hlqp2ymv` ST-D1 and ST-D5. Criterion 1 (run-directory part) and criterion 2 (persona from the
envelope), on the real host.

## Inputs

- `plan.md` § Outcome, facts F1 to F3.
- The port from phase 02 (`RunTranscriptRoot`, `ClaudeTranscriptsSource::with_roots`).
- `apps/fgos/src/wiring/observe_query.rs` (`record_sources`, `citation_config_dirs`) and
  `apps/fgos/src/wiring/metrics_sources.rs` (`build_metrics_sources`).
- `packages/run-supervisor/rust/src/assignment_layout.rs` (`list_assignment_runs`, `RunDirEntry`) and
  `packages/execution/rust/src/seat_session.rs` (`transcript_path_of`).

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Run `impact` upstream on `HostRecordEnvironment::record_sources` and `citation_config_dirs`, and report the blast
   radius in the commit body.
2. In `observe_query.rs`, build the run roots for the project's `.fgos` directory:
   - list the runs with `list_assignment_runs`, and keep those where `transcript_path_of` finds a kept folder;
   - for each, read `envelope.json` `session.persona` (absent or no envelope means none) and `agent-binding.json`
     `at` (wall clock; a run without it is skipped and counted in a debug line, never guessed);
   - pass one `RunTranscriptRoot` per encoded-project folder under the kept folder.
3. Construct the record source with `ClaudeTranscriptsSource::with_roots(citation_config_dirs(…), roots)`, so the
   first-turn kind reads the granted config dirs or the caller's own, plus the run roots. Leave
   `build_metrics_sources` (observation sources, not records) on `new()` unless it serves record kinds.
4. Test in the file that owns `observe_query.rs` (its `#[cfg(test)]` module): a temp `.fgos/assignments` with one
   head run (envelope with persona, agent-binding, kept transcript) and one unit run (nested, no envelope) gives two
   roots with persona `Some(..)` and `None`.

## Verify

`cargo check -p fgos --all-targets`, the `observe_query` tests by filter, then
`fgos coding test run --base <branch point>` and `fgos coding authority check --diff <branch point>`. The phase
passes when all of them are green.

## Rollback

Revert the phase commit. The source falls back to its config dirs only.
