# Phase 2 report: land gates get the base commit and report lines

## Changed
- `packages/supervision/rust/src/land.rs`: `{base}` placeholder (target tip, shell-quoted; branch land passes the target tip it merges onto, paths land passes the tip before its commit). Gate output lines starting `land-report: ` are collected in order into new `LandOutcome.gate_reports`. `run_logged` now returns the passed command's output; `Gated`/`reusable` carry the reports so a reused gate set keeps them. A failing gate refuses as before.
- `apps/fgos/src/wiring/supervision.rs`: outcome JSON adds `gateReports`.
- `core/config-standard/land.yaml` and `core/config-schema/land.schema.yaml`: gate doc text (the schema file is outside the listed write set but its description must match the standard file; the description is now a quoted YAML string because it contains `: `).
- `packages/supervision/rust/tests/land.rs`: two tests (base for branch and paths lands; ordered report lines plus failing gate still refuses).

## Verify
- `cargo test -p fgos-supervision --test land`: 129 passed.
- `cargo fmt --all --check`: clean. `cargo build -p fgos`: ok.
- `cargo test -p fgos-config` (doc drift owner): all pass.

## Notes
- Gate stdout and stderr share one log, so a `land-report:` line on stderr is also collected.
- No gate uses `{base}` yet.
