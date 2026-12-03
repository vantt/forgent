# Phase 6 report: apps/fgos uses the tier-1 doors

Reviewed the earlier attempt's uncommitted edits against the phase file; all four were right and kept unchanged.

- `mailbox_ingest.rs`, `mailbox_remote.rs`: `shared::read_cache` + hand `fold` replaced by `shared::read_view(root, main, log)` (same body, reads never write the cache).
- `doctor/confinement.rs`, `dispatch_subs/probes.rs`: home lookup now `fgos_config::machine::home_dir` (HOME then USERPROFILE, blank = unset).

## Verify
- `rg 'read_cache' apps/fgos/src/wiring`: no hits.
- `rg 'env::var\("HOME"\)|env::var\(machine::HOME_VAR\)|USERPROFILE' apps/fgos/src`: still hits in `seat_binding.rs:619`, `uninstall.rs:1097`, `session_rotation_hook.rs:653`, `unit_run_host/execution.rs:643`. None is in this phase's write scope, so criterion 7's second check is NOT met until those move (listed in needsWrites).
- `cargo test -p fgos`: 628 passed, 8 failed (7 in `doctor::confinement::tests` orphan/staging tests, 1 in `session_rotation_hook::tests`). None calls the changed code. I could not confirm they fail on the baseline: reverting the diff to compare was blocked by the sandbox. Treat as unverified, likely environmental.
