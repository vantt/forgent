# Wave 1 closed: phases 1 and 2 landed

Phases 1 and 2 are on main: phase 2 as `f40365ed28`, phase 1 as `56990e0a3f`. Both were synced with main, reviewed
by an independent reviewer against their phase files, fixed, and their tests were rerun by the lead outside the unit
sandbox before the land.

## Evidence

| phase | tests run by the lead | result |
|---|---|---|
| 1 | `cargo test -p fgos-git` (whole crate) after the last fix | 444 passed, 0 failed |
| 2 | `cargo test -p fgos-supervision --test land`, `cargo test -p fgos --test session_write_publish` | 106 and 6 passed |

The land gate passed for both branches, `cargo fmt --all --check` included.

## Review findings and dispositions

### Phase 1

1. Accepted, blocking, fixed in `cad48f96d8`. Retained-land release judged the writer through the process record. A
   record left behind by a failed delete or a crash after the outcome could free a live writer's worktree. Retained
   release now uses Identity alone, and the process half returns false for any chain with an outcome. The regression
   test is `a_stale_writer_process_record_left_on_a_finished_land_is_never_a_dead_writer`.
2. Rejected. The proof is evaluated twice in the land catch-up. It fails safe and costs only one extra `/proc` read.
3. Deferred to phase 4. A failed record write is silent; the doctor pointer names chains that cannot be proven dead.
4. Accepted, for the closing report. Criterion 5 is proven by
   `a_chain_with_no_recorded_writer_process_is_settled_only_by_the_identity_proof`, not by an existing fixture staying
   green, because existing fixtures now carry a record.
5. Deferred, outside the footprint. The process judge treats two unreadable pid namespaces as the same namespace.
   Backlog row `p-3ufw4txiaf`.

### Phase 2

1. Accepted, fixed in `2a732472b7`. The killed-writer test settled the chain with a standalone `catch_up` before the
   land. The retried land now meets and settles the chain itself.
2. Accepted, fixed in `2a732472b7`. A doc comment named a bare pid; the proof is Identity's session row.
3. Rejected. The three-line `writer_is_dead` closure in `session_write_publish.rs` mirrors `git_incidents.rs`. That
   file is compiled into test crates through `#[path]`, where `git_incidents` is absent. Both delegate to the one proof
   `session_proven_dead`, so the logic has one door.

## What the lands met

- `land-target-changed` three times while other heads landed on main during the test gate. Raised as help event
  `1018c38bd62c659f`; the supervisor paused its portfolio lands.
- Main's own gate was red from `a9f8e28263` (lane 2A citations in the component-authority spec). Raised as
  `8e89fa4fa7d88975`; lane 2A fixed it in `e1e4fc1a99`.
- `cargo fmt --all --check` failed. The worker sandbox refuses `rustfmt`, so the lead computed the rustfmt diff and a
  unit applied it by hand (`4236f64f42`, `a4d2c2de74`).
- `fgos land --test` runs Node tests only. A Rust test path given to it fails the gate.

## Next

Phase 3 runs in `...-p03`. Its footprint was widened twice for criterion 1, so that settle-on-meet sits in the one
ref-admission step every door uses.
