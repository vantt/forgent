# Phase 12: Integrate, gate, record the live rows, close the rows

Parked: the full gate cannot pass while the shared release cargo target holds a 1-byte fgos written by test/rust-host/fgctl-stage.test.mjs (supervisor event aec28ed972945550); this plan's own failures are fixed (d61652c26c). Resume: re-run `fgos release check` on a fresh worktree of main, then land branch stabilize-unit-runs-release-and-heads/p12-r3 (rows, changelog) with plan.md set done; lifts: supervisor

Capability: `code:test`. Depends on phases 1-11.

## Inputs

The plan's `plan.md` (rows table, criteria 12 and 13), each phase's report notes, `core/watcher/README.md` (the
`session-no-result` query).

## Files

`reports/**`, `changelog.d/**`, the row files named in the plan's frontmatter under `plans/backlog/`.

## Steps

1. Merge the phase branches into one integration worktree; run `fgos release check --worktree <integration worktree>`.
   Red: fix in the owning phase's files through that phase, never by weakening a test.
2. One `changelog.d/` fragment for the user-visible changes (fgctl usage exit 4, release apply source, the doctor row).
3. Live rows, each with the count read after the 2026-12-05 07:47Z activation:
   - p-ufhofv22m3: `fgos metrics runs --since 2026-12-05T07:47:00Z --json` against the earlier window.
   - p-a5m3ezs4v4: widen commits on main after that time (`git log --since`).
   - p-ogziciqtrb: the README query over 24 h, true and false counts.
   - p-rruuyqwz3o: ask the supervisor for one `fgos session type` into this plan's lead; record the outcome.
   - p-d2dc4f2e, p-4bkfiw7d3j: this plan's own herdr launches, counted from their run records (started, foreground
     kept).
   - p-atqxw6gly4: whether its done-when's reorder clause is met (`ce8a0f00dc`).
   Close a row whose count meets its done-when; leave the others open with the count in the row's notes.
4. Close with evidence: the phase rows `done` with their commit; p-l342hyqutt, p-avjhx3gxas, p-c3a41d07 per the plan's
   evidence paragraph; p-or42hivv6m merged into p-dkkodseo63. p-47dtc3qfi5 stays open for the first real release.
5. Closing report in `reports/`: per row its status and evidence; the additions for the owner (head start moving to
   Rust; a give-up rule for a stalled seat), each with problem, evidence and benefit; named debt for any debt-ok
   criterion not met.

## Verify

The release check is green; every row in `source` shows its new status on main.

## Rollback

Revert the integration merge; row edits revert with their commit.
