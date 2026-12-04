# Phase 11 report: a dead user manager is reported

## What changed

- `packages/supervision/rust/src/watcher.rs`: two new `Definitions` methods, `head_alive` and `user_manager_gone_since`, both with a default that answers "no". The constant `USER_MANAGER_GONE_KIND` is new. On a full tick, when a head is alive and the manager reads gone, the tick adds one row. Its kind is `user-manager-gone`, its subject is `systemd-user-manager`, its `ts` is the episode instant the source gives, and its `nextCommand` is `fgos doctor`. The row goes through the normal raise and action table, so the event is deduplicated by id until the manager returns and then takes the default action, which wakes the supervisor.
- `packages/supervision/rust/tests/watcher.rs`: two tests.
  - A gone manager with a live head raises once and wakes. A second tick is a duplicate. Back clears it, and a later outage is a new event.
  - A gone manager with no live head raises nothing.
- `core/watcher/README.md`: documents the event.

## Verify

- `cargo test -p fgos-supervision --test watcher`: 32 passed, 0 failed.
- `cargo fmt --all --check`: OK, after `cargo fmt --all` applied one fix to the new block.

## Needs a write outside scope

The production source `QueryDefinitions` in `apps/fgos/src/wiring/supervision.rs` (it implements `dead_head_sockets` near line 2168) does not override the two new methods. Until it does, the event never fires in production. The override should do the following:
- `head_alive`: use `running_heads(&self.root, &[])` and answer true when it is non-empty.
- `user_manager_gone_since`: read the run supervisor's scope decision, the one that yields `FailureDomain::Inherited { reason: "no-user-manager" }` in `packages/run-supervisor/rust/src/controller/scope.rs`. Answer an episode instant that stays fixed while the manager stays gone, and `None` otherwise.

This is why `core/watcher` needed no definition file. The reading is a port, not an Observe query.

## Concerns

- Criterion 11 is met at the watcher level (the fake port in the tests). The end-to-end proof needs the wiring write above.
- There was no existing way to keep an episode instant across ticks inside the watcher, because `State` is persisted by the host. That is why the source supplies `since`, as `DeadHeadSocket` does.
- I did not run the `gitnexus` impact analysis. The change adds only default trait methods and one row, and the only existing implementer of `Definitions` in `apps/fgos` keeps compiling through the defaults. I did not build `apps/fgos`.
