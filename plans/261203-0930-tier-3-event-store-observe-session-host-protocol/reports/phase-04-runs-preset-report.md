# Phase 04: `metrics runs` as a definition (option A)

- Three definitions under `core/observe/definitions/`: `runs-total`, `runs-by-category`, `runs-inconclusive`. A
  grouped query drops records lacking the grouped attr, so totals, categories and the inconclusive verdict are
  separate counts; the verb pivots them (`runs.rs`): unclassified = total minus the known buckets, no executor =
  "unknown".
- `runs.rs` binds each definition to an axis (overall, executor, adapter, role) and runs it through `dispatch_query`
  (query on stdin), so the registry, sources and window are the engine's. Harness calls the same `runs_section`.
- The definitions are embedded with `include_str!` from `core/observe/`, so no payload discovery wiring is needed and
  a host without a payload still works.
- Deleted: `scorecard::compute_runs` and its test; `unit_summary.rs` counts `runs.len()` instead.
- Proof: `tests/runs_preset_test.rs` (one test). Expected values were captured from the old aggregation on the same
  fixture (all five arg forms) before it was deleted.
- Removed the `runs --by role` ok-assertion from the `mod.rs` flag test: it needs a declared kind now, and the
  preset test owns that behaviour.
- Behaviour notes: with no declaration for `fgos.run.settled` the verb now returns a query error instead of zeros
  (production always embeds the declaration). A full `metrics runs` runs ~13 engine queries (each reads the run
  store), against one read before.
- `metrics discussions` untouched, per the decision.

Verified: `cargo test -p fgos-observe` (83 + integration pass), `cargo test -p fgos-run-result --test unit_summary`,
`cargo build -p fgos`, `cargo fmt --all --check`.
