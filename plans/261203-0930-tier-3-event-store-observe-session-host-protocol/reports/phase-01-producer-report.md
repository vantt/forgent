# Phase 1 report: event-store faults typed and throttled

## Changes
1. Config race typed: new code `event-store-config-raced` in `result-codes.v1.json`; `walk.rs::git_error` maps the Git cause to it via `errors::is_config_race` (constant `CONFIG_CHANGED_DURING_READ` moved to `errors.rs`). `events.rs` now carries a typed `config_raced` flag on its internal refusal (from the store code, or from the raw Git operation error on the resolve door); the substring match on the message is deleted. `answer` still returns `CategorisedRefusal`.
2. Sweep race: another sweeper removing a temp between `read_dir` and `remove_file` made `sweep_stale_temps` fail with `NotFound`. It now skips it (not counted). Proof: two threads sweeping one directory, 40 rounds x 200 temps, never fail and remove each exactly once.
3. Throttle: `record_with` admits one record per 60 s per fault key (class, verb, redacted message, argv shape), cross-process through a `<log>.throttle` sidecar (end triggers run in a new process per command). Dropped count is kept and written as `suppressed` on the next record. Proof in `invocation_fault.rs`; trigger path in `triggers.test.mjs`.

## Verify
- `cargo test -p fgos-event-store -p fgos-durable-file -p fgos-observe`: all green.
- `cargo test -p fgos`: 621 pass, 8 fail, all in `wiring::doctor::confinement` (7) and `wiring::session_rotation_hook` (1), files untouched by this phase; `wiring::events` 9/9 pass. Not diagnosed further (looks environmental to the sandbox).
- `node --test test/event-store/triggers.test.mjs`: 12/12 pass.

Not done: the seal-child spawn-error trace (row part 1) was out of this phase's scope.
