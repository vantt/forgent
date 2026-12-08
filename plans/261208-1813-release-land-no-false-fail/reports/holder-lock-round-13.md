# Holder-lock round 13 under load (phase 1)

Row p-7pkr6ojufv. Run 2026-12-08 in worktree `261208-1813-release-land-no-false-fail`, shared cargo target
`~/.cache/forgent-cargo-target`, other agents compiling Rust on the same host.

## Disposition

Row p-7pkr6ojufv stays OPEN. Criterion 1 ("cause proven, then 20 of 20") is not met as written: the 1033 phase 2 report
proved no cause, and the warm-up run below FAILED once with the original symptom. Coordination-help is needed to name
the cause. This phase re-derived no fix.

## Cause as written by 1033 phase 2 (commit 762cb29ba1, `reports/phase-02-holder-lock.md`)

It names neither hypothesis as proven:

- Product path: "`Admit::Proceed` is returned only after `Empty`, so a successor cannot proceed while the recorded
  gate is running" (read from `predecessor.rs` `judge` and `DomainWatch::kill_all`; code reading, no reproduction).
- "Pid-reuse hypothesis: implausible on this host (`pid_max` is `4194304`) and unproven, because the failure was never
  reproduced."
- Its only empirical evidence: "the lead ran `cargo test -p fgos-holder-lock --test multiprocess` 20 times at load
  average 18-21 ... 20/20 pass".
- Test change: kept `gone()` as it was, dropped a duplicate assert, changed the failure message to also print
  `observe(ProcId(gate))`.

## Results

Command: `cargo test -p fgos-holder-lock --test multiprocess predecessor_gate_is_killed_before_the_next_holder_proceeds`

Warm-up (run 0, first run after the build, same command): **FAILED**.

    thread 'predecessor_gate_is_killed_before_the_next_holder_proceeds' panicked at
    packages/holder-lock/rust/tests/multiprocess.rs:175:9:
    round 3: acquired while the gate 1864474 was still alive: Absent
    test result: FAILED. 0 passed; 1 failed; ... finished in 0.03s

The symptom reproduced: the assertion's `gone()` saw the gate as not gone, but by the time the message evaluated
`observe(ProcId(gate))` the pid was already `Absent`. That is the shape of a read of a dying process (the
`gone()` judge, hypothesis 2), not of acquire returning early; it is one sample and not a proof. Load at that moment:
about 12.7 one-minute average (uptime 18:33:06, just after).

Counted loop, 20 consecutive runs after the warm-up: **20 of 20 passed** (`1 passed; 0 failed`, 0.35 s each at the
end of the loop). No run contained `acquired while the gate ... was still alive`.

Load (`uptime`):

- Loop start 18:33:06: load average 12.74, 7.31, 14.63
- Loop end 18:38:45: load average 55.26, 42.69, 27.68 (other agents' builds climbed during the loop)

Whole crate, `cargo test -p fgos-holder-lock`, load 51.63 / 42.15 / 27.58 at start, 20.45 / 33.08 / 26.00 at end:
every unit and integration target passed (77 unit, borrow_git 8, borrow_io 27, handle_file 4, multiprocess 10,
predecessor_record_shape 4, scope_rank 7, state_root_vectors 1, stress 2, windows targets 0). The command exited 1
only because the Doc-tests step failed to build: `error[E0463]: can't find crate for fgos_host_runtime`
(`packages/holder-lock/rust/src/route.rs:13`). That is a build-environment error (shared target directory being
rebuilt by other agents), not a test failure; not investigated further.

## Row-close sentence (for phase 5)

p-7pkr6ojufv is not closed: 20 of 20 passes under load (load 12.7 to 55.3) were recorded, but one warm-up run of the
same test failed with the original `acquired while the gate ... was still alive` message (later observed `Absent`), and
the 1033 phase 2 report names no proven cause, so the row stays open pending coordination-help naming it.
