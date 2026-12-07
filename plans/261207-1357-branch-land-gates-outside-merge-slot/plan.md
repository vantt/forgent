---
contract: plan-v1
title: "A branch land gates outside the merge slot and holds it only to re-read the tip, re-merge, push and publish"
status: ready
priority: P1
blockedBy: []
footprint:
  - plans/261207-1357-branch-land-gates-outside-merge-slot/**
  - packages/git/rust/src/land.rs
  - packages/git/rust/tests/land.rs
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/land.rs
  - apps/fgos/src/wiring/session_write_publish.rs
  - docs/platform/supervision/spec.md
  - docs/platform/git/spec.md
  - changelog.d/261207-1400-branch-land-gates-outside-merge-slot.md
base: da3d13b672c2bc252fbc28a89cb7d2b8b1e29149
source:
  - plans/discussions/ds-aj3jnoasai-merge-slot-hold-time/DISCUSSION.md
  - p-522xoxmaqm
created: 2026-12-07
host: fg-server-sqs7es
---

# A branch land gates outside the merge slot

Output (A) of the settled discussion `ds-aj3jnoasai` (hand-off, D1). Output (B), portfolio writes off main (D2), is
an amendment of plan `261125-2137-domain-agnostic-item-component`, written by the same planner in the same land; it
is not part of this plan.

## Outcome

A branch land merges, regenerates and runs its gates on the current tip T **without** the target's merge slot. It
then takes the slot only to re-read the tip T': when T' = T, or T..T' touches no gate `when`, no `regenerate.when`
and no regenerated file (the existing `reusable` rule, `packages/supervision/rust/src/land.rs`), it re-merges onto
T', pushes and publishes under the slot and releases it; otherwise it releases the slot and gates again on T'. After
`MAX_RETRIES` (3) lost races the attempt takes the slot first and gates under it as today, so a land on one machine
always finishes. Writers queued behind a code land (paths lands, `backlog add`, `--catch-up`, `git recover`, a
discussion claim) wait seconds instead of the 301 s median a branch land holds the slot today (discussion §3 row 3).
Main stays as safe as today: what lands was gated on the tree it lands as, or on one that differs from it only by
paths no gate covers. Land merges, never rebases.

## Acceptance criteria

1. [core] A branch land takes the merge slot only after its gates and regeneration passed: a test in
   `packages/supervision/rust/tests/land.rs` (`slot_is_free_while_branch_gates_run`) holds a gate open, takes and
   releases the same target's merge slot from a second writer while it runs, then lets the land finish delivered
   (phase 2). D1.
2. [core] Tip moved between gating and the slot: moved only outside every gate `when`, `regenerate.when` and
   regenerated file, the land re-merges and publishes without rerunning gates
   (`moved_tip_outside_gates_lands_without_regating`); moved in a gate-covered path, it releases the slot and gates
   again on the new tip (`moved_tip_in_gated_path_regates_on_new_tip`). One owning test each, in
   `packages/supervision/rust/tests/land.rs` (phase 2). D1.
3. [core] After 3 lost races the land gates under the slot and lands:
   `fourth_attempt_gates_under_the_slot_and_lands` (phase 2). D1.
4. [core] `docs/platform/supervision/spec.md` "Lead to land" states the new order (gates outside the slot, the
   reuse rule as the tip-moved policy, the fallback after 3 lost races) and the Git spec states the unslotted gate
   candidate (phase 3). D1.
5. [debt-ok] Measured from head tickets (`.fgos/runtime/head-tickets/*`, verb `land`, the result's `slotHeldMs`)
   over one week after the release that carries this plan: the slot hold of a delivered branch land is at p50 under
   30 s; written to `reports/slot-hold-week.md` by whoever closes the debt (the lead records it as named debt if the
   week has not passed at close). D1.
6. [core] `npm test` and `cargo test --workspace` are green on the integrated tree and
   `fgos release check --worktree <path>` passes (phase 4).

## Non-goals

From the hand-off: paths lands, catch-up and the other slot users' own flow (they only wait less); waiters that
wait instead of refusing (phase 17 of 261205-1653, p-yiowsownsw); cheaper gates (ds-sk6z2kthec, p-vyzy7isj3z); the
merge queue (p-r3qqgwtcai, which will call this same land door); speculative parallel gating of several queued lands;
load-induced git timeouts (p-7ww4jlg745). Cross-machine races (another machine's push moves origin) keep today's
answer `land-retries-exhausted` after the retry cap: the slot is a per-checkout lock and cannot exclude another
machine, and this plan does not change that.

## Prior art

- **Reused.** The gate-reuse rule `reusable` and the `Gated`/`GatesPassed` records
  (`packages/supervision/rust/src/land.rs` :941-2112): today a retry reuses gates passed on T when T..T' moved only
  outside every gate and the regeneration. It becomes the tip-moved policy of every attempt; no new rule (D1,
  constraint 1). `MAX_RETRIES` (3) is the fallback cap. The candidate merge of `prepare_land`
  (`packages/git/rust/src/land.rs` :418-880: detached worktree under `.fgos/runtime/git-candidates`, materialize the
  target, `merge --no-commit --no-ff`) is the one builder of a merged tree; the unslotted gate candidate reuses it,
  never copies it (L10, design principle 1). The shared land Cargo target (`.fgos/runtime/land/cargo-target`) is kept,
  so the gate run outside the slot builds into the same warm target.
- **Missing.** Every attempt today calls `prepare_land` first, which takes the slot before the candidate exists
  (`branch_attempt` :1803), so gates can only run under the slot. Nothing builds a merged candidate without the slot
  and without a publishable WAL chain.
- **Found while tracing, settled here.** On a retry that reuses gates, `drive` skips regeneration
  (`_ if reused.is_some() => false`) and the regenerated files the earlier attempt added to its own `files` are not
  carried into the new attempt. Today this path is rare (only a lost push race); after this plan it is the normal path.
  The `Gated` record therefore carries the regenerated files, and the slotted step re-applies them; the reuse rule
  already guarantees their inputs did not move. Phase 2 proves it (`reused_gates_keep_regenerated_files`).

## Decisions taken in planning (inside the approved frame, reported)

- **Where the unslotted candidate lives.** The Git Land port gains one entry, `gate_candidate`, that builds the same
  merged detached worktree as `prepare_land` through the same internal builder, takes no merge slot, writes no
  publishable WAL chain (nothing built there can be pushed or published) and is released by drop. Rejected: building
  the worktree in the supervision crate from raw git calls (a second merge builder, L10), and keeping a
  `LandSession` open without its slot (it would weaken the "a live session holds the slot" invariant
  `prepare_land` relies on to close abandoned chains).
- **What the slotted step does.** `prepare_land` as today (slot, re-read tip, merge onto T'), then the supervision
  side calls `reusable(gated, T')`; a reuse skips regeneration and gates and lands the carried regenerated files;
  no reuse releases the slot (abandon) and counts one lost race.
- **What a lost race is.** A slotted re-read that cannot reuse, or a rejected push, counts one retry. Attempts with
  `retries < MAX_RETRIES` run optimistic; the attempt at `retries == MAX_RETRIES` runs today's order (slot first,
  gate under it). A remote move during that last attempt still answers `land-retries-exhausted`, as today.
- **Measuring the hold.** The land result gains `slotHeldMs` (time from `prepare_land` returning to the session's
  release), carried into head tickets as part of the result JSON; criterion 5 needs it, since a ticket's duration
  now includes gates outside the slot. No other new field.
- **Order with the other `land.rs` writers.** Phase 9 of `261205-1653-stabilize-speed-resources-and-flaky-tests`
  (adds the `cargo test {crates}` gate, `ready`) and phase 9 of `261125-2137-domain-agnostic-item-component` (wave 6)
  also edit `packages/supervision/rust/src/land.rs` (discussion §3 rows 10, 21). Phase 2 here starts only after
  phase 9 of 261205-1653 is `done` on main, and the amended 261125-2137 orders its phase 9 after phase 2 here. This is
  a per-phase precondition, not a `blockedBy` (the contract forbids `blockedBy` for a shared file).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| unslotted gate candidate (`gate_candidate`) on the Git Land port | git | grows the existing Land port; reuses `prepare_land`'s candidate builder (one builder, L10). at: packages/git/rust/src/land.rs |
| optimistic branch land order (gate outside, slotted re-read, reuse, fallback after the cap) | supervision | the land use case changes order only; `reusable`, `Gated`, `MAX_RETRIES` reused. at: packages/supervision/rust/src/land.rs |
| `slotHeldMs` in the land result | supervision | one field of the existing `LandOutcome` result JSON |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Unslotted gate candidate on the Git Land port](phase-01-git-gate-candidate.md) | - | packages/git/rust/src/land.rs, packages/git/rust/tests/land.rs | 1 | ready |
| 2 | [Branch land gates outside the slot](phase-02-supervision-gate-outside-slot.md) | 1 | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, apps/fgos/src/wiring/session_write_publish.rs | 2 | ready |
| 3 | [Spec and changelog](phase-03-spec-and-changelog.md) | - | docs/platform/supervision/spec.md, docs/platform/git/spec.md, changelog.d/261207-1400-branch-land-gates-outside-merge-slot.md | 1 | ready |
| 4 | [Integration](phase-04-integration.md) | 2, 3 | plans/261207-1357-branch-land-gates-outside-merge-slot/reports/** | 3 | ready |

Layering: the Git port (1) lands before the supervision use case that calls it (2). The spec (3) states the settled
design (D1) and runs beside phase 1; phase 4 checks it against the code.

Hot files: none shared inside the plan. Across plans, `packages/supervision/rust/src/land.rs` is ordered by the
precondition of phase 2 (above). `packages/git/rust/src/land.rs` was last edited by phase 17 of 261205-1653, which is
`done`.

Plan-contract reading: required keys and sections are present; every phase sits in a later wave than its
dependencies; phases 1 and 3 (wave 1) have disjoint footprints (`node scripts/plan-contract-check.mjs --plan` and
`fgos resource-check --plan`).

**Capabilities.** Phases 1, 2, 3 are `code:implement`; phase 4 is `code:test`. No executor, provider or model is
named.

**Impact analysis.** Each code phase runs GitNexus `impact` upstream on the symbols it changes (`prepare_land`,
`branch_attempt`, `drive`, `land_branch`, `reusable`) and records the blast radius in its report; `land.rs` in both
crates is large, so each gets an `rg` cross-check of callers.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| full gate on the integrated tree (phase 4) | fgos release check --worktree <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Parallel by layer: the Git port and the spec run side by side, the supervision use case follows the port, one
integration phase closes. One step, no staged compatibility release: the order change is internal to the land door,
its reverse path is `git revert` of the two code commits, and it touches no state outside the repository.

## Owner questions

None. D1 settled the direction (owner A, 2026-12-07, q-ya5glgibkl answered in chat).

## Risks and rollback

| Risk | Level | Proof point carried to validation |
|---|---|---|
| A reused gate result lands a tree no gate saw, because a regenerated file or a regen input moved and the reuse rule missed it | high | phase 2's `moved_tip_in_gated_path_regates_on_new_tip` and `reused_gates_keep_regenerated_files`; the rule itself is unchanged and already owned by the existing retry tests |
| The unslotted candidate collides with a slotted candidate of the same target (same directory, same WAL id) | medium | phase 1's `gate_candidate_needs_no_slot_and_leaves_no_chain`: built while another writer holds the slot, distinct directory, no WAL chain left after drop |
| Code lands starve under constant gate-covered moves | medium | the fallback after 3 lost races (`fourth_attempt_gates_under_the_slot_and_lands`) |
| The gate run outside the slot races the shared Cargo target with a slotted land | low | the target is already shared across concurrent lands today (paths lands and retries); Cargo's own lock serializes builds |

Rollback: `git revert` the phase 2 commit, then phase 1's; the land door returns to slot-first. Nothing outside the
repository changes.

## Outstanding questions

None
