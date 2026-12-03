# Phase 6 report: apps/fgos uses the tier-1 doors

Reviewed the earlier attempt's uncommitted edits against the phase file; all four were right and kept unchanged.

- `mailbox_ingest.rs`, `mailbox_remote.rs`: `shared::read_cache` + hand `fold` replaced by `shared::read_view(root, main, log)` (same body, reads never write the cache).
- `doctor/confinement.rs`, `dispatch_subs/probes.rs`: home lookup now `fgos_config::machine::home_dir` (HOME then USERPROFILE, blank = unset).

## Verify
- `rg 'read_cache' apps/fgos/src/wiring`: no hits.
- `rg 'env::var\("HOME"\)|env::var\(machine::HOME_VAR\)|USERPROFILE' apps/fgos/src`: still hits in `seat_binding.rs:619`, `uninstall.rs:1097`, `session_rotation_hook.rs:653`, `unit_run_host/execution.rs:643`. None is in this phase's write scope, so criterion 7's second check is NOT met until those move (listed in needsWrites).
- `cargo test -p fgos`: 628 passed, 8 failed (7 in `doctor::confinement::tests` orphan/staging tests, 1 in `session_rotation_hook::tests`). None calls the changed code. I could not confirm they fail on the baseline: reverting the diff to compare was blocked by the sandbox. Treat as unverified, likely environmental.

## Round 2: reviewed edits applied, home rule moved (Part A + Part B)
- Part A: `probes.rs`, `confinement.rs`, `mailbox_ingest.rs`, `mailbox_remote.rs` now match the reviewed diff exactly.
- Part B: every direct HOME / `machine::HOME_VAR` / USERPROFILE read in `seat_binding.rs`, `session_rotation_hook.rs` (new `home_text`), `unit_run_host/execution.rs` (new `home_text`; the four `env_var("HOME")` calls and the `std::env::var("HOME")` at the approvals step now use it, `env_var` stays for its other uses) goes through `fgos_config::machine::home_dir` (blank = unset; HOME then USERPROFILE).
- `uninstall.rs` test: its lookup closure answered `"HOME" | "USERPROFILE"` with the test's home. Now `key == "HOME"` only: `home_dir` reads HOME first, so the test still hands the hook installer its own home and never the real one.
- `rg 'env::var\("HOME"\)|env::var\(machine::HOME_VAR\)|USERPROFILE' apps/fgos/src`: no hits. `rg read_cache apps/fgos/src/wiring`: no hits.
- `cargo test -p fgos`: 628 passed, 8 failed, the same 8 as round 1 (7 in `doctor::confinement::tests` orphan/staging, 1 `session_rotation_hook::tests::a_session_opened_by_hand...`). Their helpers pass `home_dir: None` explicitly and read no home. Baseline comparison (stash / extra worktree) was blocked by the sandbox, so "also fails without my change" is unconfirmed.
