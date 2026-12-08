# Phase 5: Journal counts read no ledger entry body

Row: p-eiwz6yypdg (git group). Capability: `code:implement`. Criterion 5 (core). Owning proof: one test in
`packages/git/rust/tests/incidents.rs`.

## Inputs
- `plans/261208-1153-p2-small-faults-group3/reports/doctor-baseline.md` (phase 4). If it shows the git group's time is
  not the ledger decode, stop and raise coordination-help; do not build this.
- `packages/git/rust/src/wal.rs`: `Wal::scan` (the ledger arm calls `compacted(&id)` per entry), `compacted`,
  `LEDGER_WARN_ENTRIES`, `WAL_SCAN_BOUND`, existing scan tests near the `scan_*` cases.
- `packages/git/rust/src/incidents.rs`: `journal_counts` (the count-only reader the doctor and `fgos git status` use)
  and `journal_facts_with`.
- Callers that need verification and keep it: `packages/distribution/rust/src/git_gate.rs` (activation admission),
  `recovery.rs`, `worktree.rs`, `driver.rs`, `repository_config.rs`, `inspect.rs`.
- `docs/platform/git/spec.md` journal and ledger sections.

## Footprint
`packages/git/rust/src/wal.rs`, `packages/git/rust/src/incidents.rs`, `packages/git/rust/tests/incidents.rs`,
`docs/platform/git/spec.md`, `changelog.d/261208-1153-p2-small-faults-journal-counts.md`.

## Steps
1. Prior art: `git log -S'journal_counts'` and `-S'scan_counts'`; read why `journal_counts` was split from
   `journal_facts` so the new path extends it.
2. Give the ledger arm one more way to be read: the scan keeps its verifying behaviour by default (admission and
   recovery must still fail closed on a corrupt entry), and a count-only mode lists each ledger entry from directory
   metadata (name is a valid id, size, modification time) without opening it. Implement as one private function both
   entry points call, so there is one scan body; `journal_counts` uses the count-only mode. No other caller changes.
3. The doctor's journal row says the ledger was counted, not verified; verification stays with `fgos git compact` and
   admission. State this in the git spec.
4. Test (one behaviour): over a journal with many compacted entries, one of them unreadable, the count-only read
   returns the right counts and size without error and without opening any entry (assert through the filesystem
   port's open count or a fixture entry that would fail decoding); the verifying scan still reports the bad entry; on a
   healthy journal both readers agree. Name why no existing test proves it (the existing scan tests only run the
   verifying path).
5. Share one scan per doctor run only if phase 4 counted more than one scan in the git group; otherwise leave it.
6. Re-time `fgos doctor --json` on a dev build against the baseline and append before/after to the phase-9 report
   (do not edit another phase's report here; paste the figures in the land message).
7. Changelog fragment (`- Changed:`).

## Verify
`cargo test -p fgos-git --test incidents` and `cargo test -p fgos-git wal`. Pass: the new test and all existing WAL,
scan and incident tests pass, including the ones that expect a corrupt ledger entry to fail the verifying scan.

## Rollback
`git revert` the phase commit.
