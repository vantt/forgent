# Phase 2 report: branch land gates outside the slot

## Change (packages/supervision/rust/src/land.rs)
- `branch_attempt`: with `retries < MAX_RETRIES` and no reusable `Gated`, it builds an unslotted gate candidate
  (phase 1 `gate_candidate`) through the new `gate_outside_slot`, which runs the door/widen files, regeneration
  (twice-stable check kept), plan-marker, tests check and the gates, then `require_clean_candidate`. Only then
  `prepare` (slot) runs on the same tip; `land-target-changed` returns `RemoteMoved(Some(fresh))` so the retry
  keeps the gates. The attempt at `retries == MAX_RETRIES` is today's order (slot first, gate under it).
- `drive` gets `optimistic`: in that mode a slotted step whose gates are not reusable releases the slot and counts
  a lost race instead of gating (the merge slot is never held across a gate in the optimistic path).
- `Gated` now carries `source` and `regenerated` (the regenerated `LandFile`s). A reuse re-applies them to the
  slotted merge result (one re-prepare); the fallback attempt records them too, so a rejected push no longer
  loses them (the plan's "found while tracing" item).
- `reusable(gated, source, target)`: new rules, both strict additions. Gates passed on another branch tip are
  never reused (a retry re-reads the branch). A tip equal to the gated one reuses regardless of gate `when`
  (before, an empty `when` meant "any move", which also refused a no-move reuse). Moved-path rules unchanged.
- `regenerate` takes a `&LandCandidate` (it used the session only for that), shared by both candidates.
- `LandOutcome.slot_held_ms`: a `SlotClock` adds the segments from each `prepare` return to the matching drop
  (abandon, release, unsettled); a re-prepare gap is not counted. A paths land reports take-to-end.

## Decisions
- Untracked leftovers (replaced, see follow-ups: the Git door's own discard now cleans them; the supervision
  `scrub_gate_worktree` and its runner-based `git clean` are gone). A gate output can never reach the landed tree: the slotted candidate is a fresh worktree
  merged from commits.
- Candidate rebuilds (door files, regeneration) drop the old gate candidate first; each build uses a fresh id.
- Retry counting: every `RemoteMoved` (rejected push, slotted `land-target-changed`, a non-reusable slotted
  re-read) counts one. Three optimistic attempts (0,1,2), the fourth gates under the slot.
- `session_write_publish.rs` needed no change: `LandPorts` gained no member.
- Test change, not weakening: `a_publish_that_fails_after_the_push_...` made the publish fail by a gate editing a
  main-checkout file. The gate now runs before the slotted prepare, which refuses that edit up front
  (`main-checkout-dirty-overlap`, nothing pushed). The test now edits the file right after the push through the
  existing `after_push` shim; the asserted behaviour (publish refusal after a push names recover, not retryable,
  the operation stays) is unchanged. Two `LandOutcome` literals gained `slot_held_ms: 0`.

## Blast radius
GitNexus not queried (rg cross-check). `reusable`, `drive`, `branch_attempt`, `land_branch`, `regenerate` are
private to `land.rs`; each caller is inside it. `LandOutcome` literals: tests only. The public effect is order of
work in a branch land, the new `slot_held_ms` field, and gate side effects now happening before the slot and
before `prepare`: a gate that dirties a main-checkout path the land writes is refused at `prepare` (earlier,
safer). Risk: high area, mitigated by the proofs below.

## New proofs (packages/supervision/rust/tests/land.rs)
`slot_is_free_while_branch_gates_run`, `moved_tip_outside_gates_lands_without_regating`,
`moved_tip_in_gated_path_regates_on_new_tip`, `a_branch_tip_that_moved_during_the_gate_is_gated_again`,
`fourth_attempt_gates_under_the_slot_and_lands`, `reused_gates_keep_regenerated_files` (mutation-checked:
disabling the carry fails it with the stale `base` bytes), `moved_regeneration_input_regenerates_on_the_new_tip`,
`files_a_gate_leaves_untracked_neither_land_nor_strand_its_candidate`,
`a_failing_gate_that_leaves_untracked_files_leaves_no_candidate`. No existing test retired.

## Could not verify / open
- `slotHeldMs` is not in the head-ticket JSON: that JSON is built in `apps/fgos/src/wiring/supervision.rs`
  (about line 3770), outside this phase's files. One line there (`"slotHeldMs": landed.slot_held_ms`) is needed
  for plan criterion 5.
- `fgos_git::GateCandidate` is not re-exported from `packages/git/rust/src/lib.rs`; the supervision code works
  with the inferred type. Exporting it is cosmetic.
- (superseded by the review follow-ups below.)
- Timing asserts (`slot_held_ms` below a 2 s gate hold) could flake on a very loaded machine.
- Phase 9 of 261205-1653 (cargo test gate) not applied; the same-file merge is for land time.
- Not run: `npm test`, workspace-wide cargo tests, `fgos release check`.

## Review follow-ups
1. Re-prepare gaps removed (finding 1). Every attempt settles its merge-result files outside the slot in a gate
   candidate (`plan_outside_slot`, modes Gate, Files, Carried): door files, settled widens, regeneration, or the
   regenerated files an earlier attempt carried. `Gated` carries those `files`; a land on the same trunk and tip
   prepares once with exactly them. `drive` re-prepares only when the slotted candidate shows a file those lack
   (`already_in`), which the deterministic settle makes rare. A target moved by another writer before the slot is
   held returns the new `Attempt::TargetMoved` (no gate lost): optimistic attempts count it as before; the
   slot-first attempt re-reads the target without spending a retry, at most `MAX_REREADS` (16) times.
   Proof: `a_branch_land_that_adds_regenerated_files_never_releases_the_slot_between_its_steps` (a second writer
   queued on the slot moves the target the first instant the slot is free; mutation-checked: forcing the old
   re-prepare makes the land refuse `land-target-ahead`). Not directly tested: the `TargetMoved` re-read loop of
   the slot-first attempt (it needs a local ref move between that attempt's plan and its prepare).
2. `git clean` hand-roll removed (finding 2). The Git port's `discard_gate_checkout` (reset to the target,
   `git clean -ffdq`, worktree removal with ignored bytes discarded) runs through the driver, whose environment is
   scrubbed of `GIT_*`; identity guards (linked worktree of this repository under `git-candidates`) match the
   existing ignored-bytes discard. Proof: `gate_candidate_with_untracked_gate_output_is_removed_on_drop`,
   `discarding_a_gate_candidate_never_acts_on_the_repository_the_environment_names` (child process with
   `GIT_DIR`/`GIT_WORK_TREE` naming another repository; it stays untouched).
3. Leaked `gc-*` candidates (finding 3, verified): nothing swept them (`rg git-candidates`/`gc-`: only creation
   and the drop). Fixed: the builder writes a process record (`<common>/fgos/git/gate-owners/<dir>.json`);
   `GitDriver::free_dead_gate_candidates` removes candidates whose builder the process-facts judge finds `Dead`
   (the same judge a pending chain's writer uses); the supervision closing step calls it and reports in
   `retainedNote`. Proof: `a_gate_candidate_whose_builder_died_is_freed_and_a_live_builders_is_not` (git),
   `a_gate_candidate_a_dead_land_left_is_freed_by_the_next_land` (supervision). Open: `fgos git recover`
   (`incidents.rs`, outside this change's files) does not call the sweep; documented in the Git spec.
4. `slot_held_ms` now starts at the instant `prepare_land` took the slot (`LandSession::slot_taken`), so the
   candidate build under the slot counts.
5. Spec wording softened to what is proven (supervision spec, Lead to land).
