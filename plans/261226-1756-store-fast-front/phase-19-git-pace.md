# Phase 19: Git pace

Capability: `code:implement`. Decisions: §3 "Nhịp git", §6.4, §6.8, §6.9, criteria 5 and 6; R1, R3, R7, N5.

## Inputs
- Discussion §3 `{#catch-up}` second table, §6.4, §6.8, §6.9; the git adapter; `apps/fgos/src/invocation_doors.rs`
  (the end-of-command trigger); `lifecycle.rs`.

## Files
The phase's footprint in `plan.md`.

## Steps
1. Decide when to push by the age of data that sits on one disk only: with a copy confirmed by another **machine**, at the
   configured interval and only when something is new; with none, within 2 minutes; at a normal shutdown once, without
   holding it up. A second clone on the same machine is not a copy. A confirmation lapses when that machine comes back
   with less. While a copy is confirmed, every push, also a shutdown or a carried one, waits for the same 30-minute spacing,
   so 48 a day is a bound and not an average. The discussion pushes once at every shutdown; here a shutdown with a confirmed
   copy waits for the spacing, and one without a copy pushes.
2. Make commits only when pushing: at most one per ledger with something new, one push for all. Remove the seal child after
   each write; `fgos events seal` stays and certifies what is open now.
3. Stop fetching on a timer only while every clone with a branch on origin is reachable over the link.
4. Push for an absent clone when its events are overdue, through the adapter's carrying path.
5. Switch a ledger's durable place by configuration: off git; back on without pruning (continue where it stopped); back on
   after pruning (a new ledger that starts with the state at that moment).
6. Ship with the switch off: every clone keeps the interval it has configured, and every ledger stays on git. The switches are
   operated after the plan (Follow-up in `plan.md`). A ledger that leaves git gets its retention in the same change.

## Verify
`cargo test -p fgos-store-open -p fgos-store-git`. Pass: `git_pace` runs 24 h on a driven clock at the 30-minute setting with at most
48 pushes and one commit per changed ledger; a ledger without git appears in no ref; a failing remote delays no write.

## Rollback
Set the interval back to 300 s, or revert.
