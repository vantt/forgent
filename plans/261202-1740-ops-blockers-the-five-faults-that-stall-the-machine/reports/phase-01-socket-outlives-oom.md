# Phase 1 report: the request socket outlives an OOM

Status: DONE_WITH_CONCERNS

## Cause

The run supervisor's scope was started with `OOMPolicy=stop`, so one child breaching `MemoryMax` makes systemd stop the
whole scope, and the head's request-socket server dies with it. Step 1's live reproduction was **not run**: the
sandbox denies a direct `systemd-run` call, and in the test process the user bus is unreachable
(`$DBUS_SESSION_BUS_ADDRESS and $XDG_RUNTIME_DIR not defined`). The cause rests on the systemd semantics of
`OOMPolicy=stop` and the supervisor's tally rows, not on a local repro.

## Change

- `controller/scope.rs`: `build_scope_command` now passes `OOMPolicy=continue` (kernel kills only the breaching process;
  still one scope per attempt, cap kept). Header and doc comments updated; `build_scope_command_shapes` updated; new
  test `a_child_breaching_the_memory_cap_ends_while_the_scope_sibling_lives` starts a real 64M scope with a hog child
  and a sibling, and skips by name where no user manager or bus is reachable.
- `watcher.rs`: `Definitions::dead_head_sockets` (default: none), `DeadHeadSocket`, `HEAD_SOCKET_DEAD_KIND`. Each full
  tick turns every result into a `head-socket-dead` row; event id is kind+head+`since`, so one event per head and
  episode. Test: `a_live_head_whose_socket_is_unbound_raises_one_head_socket_dead_event_per_episode`.
- `spec.md`: line 114 and a decision entry dated 2026-12-02.

Choice: `OOMPolicy=continue` (first candidate), not a nested scope: the gate's children live in the herdr pane cgroup,
not in this scope, and `continue` keeps the per-head domain unchanged.

## Verify

- `cargo test -p fgos-run-supervisor`: all green (live breach test SKIPPED here: no user bus).
- `cargo test -p fgos-supervision --test watcher`: 28 passed.

## Concerns

1. The live breach is unproven on this machine (skipped). Run `cargo test -p fgos-run-supervisor --lib breaching --
   --nocapture` from a session with a user bus.
2. `kernel kills only the breaching process` picks by oom score; the largest process in the scope is normally the hog.
3. The watcher port is not yet wired: the real `Definitions` impl in `apps/fgos/src/wiring/supervision.rs` (phase 2's
   file, outside this scope) must implement `dead_head_sockets` using the bound-socket table
   (`fgos_process::facts::bound_unix_socket_paths`) over live heads' recorded request sockets, with the head's start
   instant as `since`. Until then the default answers none and no event is raised in production.
