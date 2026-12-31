Target: `docs/platform/supervision/spec.md`, section "1.4 How long a pass takes". The writer's write scope does not include `docs/platform/`, so this edit is NOT applied yet.

Replace:

> one read of each observe source per window across all definitions (which run at the same time), one read of the plans

With:

> one read of each observe source per window across all definitions (which are answered one at a time, because each builds its own working set over the shared records and running them all at once stacks those sets at the memory peak), one read of the plans

Evidence: plan `261229-0955-store-leftover-chores`, commit a61648a2f7 (`run_definitions` in `packages/observe/rust/src/definition/mod.rs`); `changelog.d/261229-1145-watcher-tick-memory-and-windows-build.md` records a tick peaking about 125 MB lower (530 to 405 MB on a copy of this project's records).
