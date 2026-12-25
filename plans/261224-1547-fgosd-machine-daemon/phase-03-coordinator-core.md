# Phase 03: Component, contract, spec and the pure coordinator

Decisions D1, D2, D5, D6; coordinator rules 1, 2, 4, 5, 6, 7. Criteria 11, 16; the hang half of 1.

## Inputs

- Discussion section 6 whole; `packages/scheduler/` as the model of a small crate (file set: commit `f581ac3b4a`).
- `packages/component-authority/model/`, `core/skills/_shared/write-door.md` before creating the spec.
- `packages/holder-lock/rust/src/port.rs` (`acquire`, `probe`), `packages/holder-lock/contracts/lock-registry.v1.json`.

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Declare the component with `fgos coding authority declare --kind component --approved-by q-7unthrvp6b` and the contract
   `fgosd/machine-files.v1`; run `fgos coding authority render` and `fgos coding authority check --diff <branch point>`. Add three lock rows, scope machine, at
   `<home>/.local/state/fgos/locks/` whatever `FGOS_STATE_HOME` says: `fgosd` (worker), `fgosd-guard`, `fgosd-install`. The schema's owner
   list gains `fgosd`. `fgosd` never declares a process domain on its locks, so a successor never kills what a pulse started.
2. Write `docs/platform/fgosd/spec.md`: purpose, the three-part test for what may enter `fgosd`, N1 to N5, the eight rules, the files,
   the budget, behaviour per OS, and the shape of a part's declaration (D6) marked as agreed but not built.
3. `packages/fgosd/contracts/machine-files.v1.json` and `src/files.rs`: read and write the files of the plan's Approach.
   A broken or unknown entry is skipped and reported, never fatal. `installed.json` and entries are replaced durably;
   `status.json` is replaced without a disk flush, and a failed write is kept for the next turn.
4. `src/decide.rs`, pure: `(wanted, entries, running, now) -> actions + next wake`. `now` is monotonic; wall time appears only as
   text in the status. Pulse rules: every 60 s from the last start; a new project at once; at start, the project with
   the oldest last pulse first, as fast as the limit allows, and none within 60 s of its recorded last start (stored
   as monotonic time with the boot id; another boot, or a value in the future, counts as none); at most 4 young pulses at a
   time, where a pulse older than 45 s no longer counts; pulses left running by an earlier worker (pid, start time and boot id in the
   status) count as running and keep their limit; once running, starts drift apart by up to 5 s so a burst spreads out again; a pulse over 10 minutes is stopped, that process only; a project whose last pulse still runs is not
   started again and says so in the status; a late loop gives one pulse per project, never a catch-up. The 10 minutes are
   counted in loop time, so sleep does not use them up.
5. Worker states with a limit each (off, starting, ready, stopping, waiting to restart) and "cannot stop", which has none: it is reported once and
   no second worker starts while the lock is held. Restart after 0.1 s, then 1, 2, 4 up to 60 s; five stable minutes reset it; 5
   failures in 10 minutes are reported once; "lock held elsewhere" is retried every 5 s and never backs off. A changed or
   missing own file, or a changed `wanted.json`, is looked at every 2 s in every state, backoff included.
6. Hang rule, pure: the watching thread counts its own turns without a sign of life (3 turns of 10 s), not elapsed time, so
   a machine waking up is never read as a hang.
7. Fake-clock table tests, one named case per situation of criteria 11 and 16, plus: a worker restarted every 30 s while pulses last two
   minutes never has two pulses of one project, and never more running than there are projects.

## Verify

`cargo test --locked -p fgos-fgosd`, `fgos coding authority render --check`, `node scripts/doc-health.mjs`, and
`fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit; nothing depends on the crate yet.
