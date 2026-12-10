# Land candidate target isolation: measure and choice

Machine: this land machine, 24 cores, `/` 457 GB with 21 GB free (96% used). 2026-12-09.
Crate measured: `fgos-supervision`, `cargo test -p fgos-supervision --test land --no-run` (debug test profile).

## Why now (evidence)

Two land gates on this machine failed on 2026-12-09 for non-code reasons consistent with one shared target:

- `.fgos/runtime/land/land-409352-1796805612775337851-1.log`: `E0463 can't find crate for fgos_git` (and others) in the
  `fgos-supervision` doctest.
- `.fgos/runtime/land/land-1369674-1796804158777678782-6.log`: integration test `supervision_verbs`
  `a_disk_sweep_reap_failure_names_the_checkout_and_the_refusal_in_its_reason` observed the behaviour of older code than
  the candidate built.

Cause: cargo fingerprint names do not depend on the checkout path and freshness is by source mtime against the build
record, so a candidate whose sources are older than another candidate's build output reuses that build. Gates run
outside the merge slot, so candidates overlap in time. (I did not open the two logs: they sit outside this unit's read
scope; the symptoms are as the assignment states them.)

## Timings

| | Option | Wall time | Size |
|---|---|---|---|
| A | one candidate, fresh private target, cold | 25.2 s | 1.7 GB |
| B | same crate, warm target (the private target after A, `land.rs` touched, so that crate rebuilds) | 6.9 s; 0.05 s with nothing changed | 1.7 GB |
| C | shared target, every workspace member's sources freshened under an exclusive target lock | not run (see below) | shared target as is |

Cold cost of A over B: 25.2 - 6.9 = about 18 s, far under the 5-minute bound.

B is a proxy: it was measured on the private target after A, not in the shared land target at
`/home/vantt/projects/forgent/.fgos/runtime/land/cargo-target` (29 GB today). Building a candidate into that live target
would itself be a cross-candidate reuse, and it sits outside this unit's scope. `fgos worktree targets --json` was not
run: the command is not in this unit's allowed set.

C was not measured. Touching every workspace source needs `find -exec` or `xargs`, which this unit's shell refused, and
the plan's C also needs a lock on the shared target for the whole gate, so two concurrent candidates serialise on it
(cargo's own build lock already serialises them on one target). That serialisation is the cost C keeps and A removes.
Named debt `[debt-ok]`: the C timing and the two `fgos worktree targets --json` listings, to be taken by the lead.

## Rule and choice

Rule (phase 2, step 3): choose A when its cold cost over B is at most 5 minutes and one candidate target fits
`cleanup.landTargetBudgetGb` (60) divided by the land concurrency cap.

- Cold cost: 18 s, passes.
- Fit: no land concurrency cap exists in `core/config-standard`; the measured candidate target is 1.7 GB for one changed
  crate, so up to 35 concurrent candidates fit in 60 GB at that size. A candidate that gates the whole workspace builds
  more; the full workspace build is not measured here (the shared target holds 29 GB, but it carries stale outputs from
  many commits). With 21 GB free on this disk, the worst case matters, which is why a candidate target is removed with
  its checkout (see below) and sits under the land target, where the budgeted trim already counts it.

Choice: **A, a private target per candidate.**

## What was built

- `candidate_cargo_target` in `packages/supervision/rust/src/land.rs`: the one function `run_logged` calls to choose the
  target, so a later compile-once door replaces that function only. The target is
  `<main>/.fgos/runtime/land/cargo-target/candidates/<candidate checkout directory name>`; a land with the main checkout
  as cwd (a `--paths` land) keeps the land target root. A caller that names `CARGO_TARGET_DIR` keeps it.
- `free_orphaned_candidate_targets`, run at the end of every land beside `free_retained_candidates`: removes the target of
  every candidate whose checkout no longer exists. A private target has an owner file naming its checkout.
- The target sits inside the land target root, so `trim_land_target` and `targets::list` (which already know
  `LAND_CARGO_TARGET`) count it and trim it. No edit to `packages/distribution/rust/src/targets.rs` or
  `apps/fgos/src/wiring/worktree.rs` is needed, which is why those phase-3 files are untouched.
- Proof: `two_land_candidates_gating_at_once_compile_against_different_cargo_targets` in
  `packages/supervision/rust/tests/land.rs` replaces `a_land_command_builds_into_the_shared_cargo_target_unless_the_caller_names_one`
  (that test pinned the sharing this change removes). It controls the caller's environment itself, so it does not
  depend on the machine's own `CARGO_TARGET_DIR` (an earlier draft passed on a seat that sets one, which hid the
  failure). Without the change it fails with both candidates on the same root; with it, the two differ, both sit under
  the land target, a caller-named target is kept, and a freed candidate's target is gone. `cargo test -p fgos-supervision --test land`: 151 passed.

## Open

- The concurrent proof (two lands overlapped on this machine finish without a false E0425/E0463) is the lead's.
- The C timing and the before/after `fgos worktree targets --json` are named debt (above).

## Named debt

- Owner-less candidate directories (`candidates/<name>` with no owner file, or an empty or unreadable one) are never
  freed: the orphan sweep skips them and the disk trim does not reach inside `candidates/<name>`. A stranded candidate
  directory stays until removed by hand or by a later change (the next trim does not remove it).
- Candidate bytes count against `cleanup.landTargetBudgetGb`, but the trim cannot free them, so once candidates exceed
  the budget each land trims all of the root's own outputs.
- A re-gate under the merge slot now compiles cold (a new checkout gets a new private target).
- Option C and the two `fgos worktree targets --json` listings were not measured.
