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

## Production wiring (`apps/fgos/src/wiring/supervision.rs`)

`QueryDefinitions` now implements both methods. This is why `core/watcher` needed no definition file: the reading is a port, not an Observe query.
- `head_alive`: `!running_heads(&self.root, &[]).is_empty()`.
- `user_manager_gone_since`: calls the run supervisor's public `scope::decide_failure_domain`, the decision that yields `Inherited { reason: "no-user-manager" }`, and passes it with `scope::resolve_runtime_dir()` to the new helper `user_manager_episode`. The scope code is called, not copied.
- Episode instant: the modification time of `<runtime dir>/systemd`, where the manager's private socket lives. Removing the socket when the manager exits is the last change there, so the instant stays fixed while the manager stays gone. It moves only after the manager returned and went again.
- With no runtime directory, or no `systemd` directory, no fact is readable and the answer is `None`. No clock reading is used. Nothing is reported on a guess.
- Test `a_gone_user_manager_has_a_fixed_episode_instant_from_the_runtime_directory`, in the module's existing tests: no systemd directory gives `None`; repeated reads give the same instant; a domain other than `no-user-manager` gives `None`.

## Verify (wiring)

- `cargo test -p fgos-supervision --test watcher`: 32 passed.
- `cargo test -p fgos --bin fgos supervision`: 25 passed, 1 ignored (not mine). The new test passes by name too (`user_manager`).
- `cargo fmt --all --check`: clean.

## Concerns

- Criterion 11 is now met at both the watcher level (fake port) and the production source. The live outage path itself was not exercised, because the user manager is up on this machine. Only the pure helper is proved.
- The `systemd` directory mtime could also move if another process writes directly into it. I found no such writer. This is an inference from the layout, not a proof.
- I did not run the `gitnexus` impact analysis. The change adds trait method overrides and one private helper.
