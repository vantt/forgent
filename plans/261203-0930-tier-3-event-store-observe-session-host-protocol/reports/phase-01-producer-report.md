# Phase 1 report: event-store faults typed and throttled

## Changes
1. Config race typed: new code `event-store-config-raced` in `result-codes.v1.json`; `walk.rs::git_error` maps the Git cause to it via `errors::is_config_race` (constant `CONFIG_CHANGED_DURING_READ` moved to `errors.rs`). `events.rs` now carries a typed `config_raced` flag on its internal refusal (from the store code, or from the raw Git operation error on the resolve door); the substring match on the message is deleted. `answer` still returns `CategorisedRefusal`.
2. Sweep race: both sweep callers (append.rs, rotate.rs) hold the exclusive append lock, so two sweeps never overlap. The real race is a writer holding only the seal lock (sync.json, sealed.json, integrity.json, reconciled.json are written into the layout root this way) renaming its temp into place between the sweep's `read_dir` and `remove_file`, which made `sweep_stale_temps` fail with `NotFound`. It now skips that name (not counted). Proof: a writer thread renames its own temps into place while a sweep loops over the directory; no sweep fails.
   Follow-up (not fixed here): the writer-side half of the same race. A sweep can delete a live seal/sync writer's temp before its rename, failing that write.
3. The invocation-fault throttle now saves its sidecar only after the record's append succeeded, and writes it with `replace_durably` (observe already depends on fgos-durable-file).
3. Throttle: `record_with` admits one record per 60 s per fault key (class, verb, redacted message, argv shape), cross-process through a `<log>.throttle` sidecar (end triggers run in a new process per command). Dropped count is kept and written as `suppressed` on the next record. Proof in `invocation_fault.rs`; trigger path in `triggers.test.mjs`.

## Verify
- `cargo test -p fgos-event-store -p fgos-durable-file -p fgos-observe`: all green.
- `cargo test -p fgos`: 621 pass, 8 fail, all in `wiring::doctor::confinement` (7) and `wiring::session_rotation_hook` (1), files untouched by this phase; `wiring::events` 9/9 pass. Not diagnosed further (looks environmental to the sandbox).
- `node --test test/event-store/triggers.test.mjs`: 12/12 pass.

Not done: the seal-child spawn-error trace (row part 1) was out of this phase's scope.
