# Phase 8: Cap concurrent cargo builds on the machine

## Why (measured 2026-12-19)

A full `cargo test --workspace --no-run` costs about 585 CPU-s, yet took 17 wall minutes (9-11 minutes on a lighter
moment) because the 24-core machine ran at load average 65-225, mostly `rustc` from other agents' builds. The cargo
child got roughly half a core. Compile work is not the dominant cost; contention is. Phases 3-6 cut CPU, which is not
the bottleneck. This phase attacks the contention. Evidence is indirect (CPU versus wall and load), so step 2 is a
controlled before and after.

## Inputs
- Prior art to read first, per the before-touching-code rule: the existing `full-suite` queue in
  `domains/coding/rust/src/test/run.rs` (~199-234) and its spec/doc (`docs/how-to/use-fast-test-feedback-commands.md`);
  `ds-sk6z2kthec` (one Cargo build dir per machine, land gates) and commit `b5b2e09e29`; `git log -S'full-suite'`.
  Say in the closing note what was reused (extend the existing queue, do not add a second one).
- Every place fgOS spawns cargo: the test run (`run.rs`), the land gate and release check (find the spawn site, listed
  as unverified in the plan), `scripts/run-tests.mjs` (release builds). Agents' raw `cargo` in their own shells is NOT
  controlled by fgOS.
- Phase 1 run line (`cargoCpuSeconds`, protocol).

## Files it may write
`domains/coding/rust/src/test/run.rs`, `domains/coding/rust/tests/`, the land gate's cargo spawn site (named by step 1),
`changelog.d/261219-1400-cargo-builds-wait-for-a-slot.md`.

## Steps
1. Find every fgOS cargo spawn site and what the queue covers today (slots by memory or by cores, which commands take a
   slot). Record the table in the closing note.
2. Measure contention first: add the load average and the wait for a slot to the run line (extends phase 1's line, no
   new metrics mechanism). Run the protocol workspace `--no-run` twice under today's behaviour at a busy moment and
   once with the cap, recording wall and `cargoCpuSeconds`.
3. Make every fgOS cargo spawn take a slot from the one machine-wide limit and pass a bounded job count
   (`CARGO_BUILD_JOBS` or `-j`, about cores divided by slots) through the spawn port's `env`. Start with 2-3 slots and
   about 8-12 jobs on this 24-core machine; the numbers are set from step 2, not guessed.
4. A build that waits shows why ("waiting for a build slot, N running"), never a silent stall; a stuck holder is
   released by the existing queue's liveness rule.

## Acceptance criteria
1. [core] Test run, release check and land gate cargo children take a slot from one machine-wide limit and run with a bounded job count; proven by a run.rs test over the spawn spec (argv and env) and the queue's own test for the new caller.
2. [core] The run line records the load average and slot wait; the before and after wall of workspace `--no-run` under comparable load is recorded in `reports/measure-protocol.md`. If wall does not improve, the phase reverts and says so.
3. [debt-ok] Agents' raw `cargo` calls outside the fgOS doors stay uncontrolled; the closing report opens one backlog row naming the options (a cargo wrapper on PATH, a sandbox rule). Changing shells or global config is a trust-boundary change and needs its own owner question, not done here.

## Rollback
One commit; revert removes the slot and the job bound. A queue bug must fail open (run without a slot after a bounded wait) so a stuck slot never blocks every build.
