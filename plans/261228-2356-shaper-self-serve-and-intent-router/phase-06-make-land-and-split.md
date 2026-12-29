# Phase 6: A shaper lands and splits what it made

Capability: `code:implement`. Decisions: D1 to D6, D9, D18. Criteria: 1, 3 (landing half), 8 (at land).

## Inputs
- §6.1. Phases 3 to 5. `preparation` (`packages/supervision/rust/src/pull_order.rs`), `is_own_discussion` (`packages/questions/rust/src/refcheck.rs`),
  the shaper's refusal events (`packages/run-supervisor/rust/src/head_request.rs`, the `coordination-help` raise).

## Files
As the phase table.

## Steps
1. **"Own" is what the role's claims say.** For a head on a row: the discussions this role holds the claim of. Never "any directory that names the
   row": another discussion may name it too.
2. First land of a head on a row: exactly one new directory must name the row under `source` (none or several: refused by name). Before anything is
   published, claim `discussion:<ds id>` on origin for the same role. If the land then fails, the claim stays with the same role and
   the next land uses it. Other machines, older releases too, already respect that claim.
3. Later lands: own directories by claim, plus new ones by phase 3's rule.
4. The keeper, for an open discussion whose claim a shaper role holds, names that role as the one to start. So it restarts the same lineage,
   with its branch, and never a second shaper.
5. Approval, `session finish` and `questions answer` of such a head work on its claimed discussion. `is_own_discussion` compares branch and
   directory today; the host hands it the claimed directories instead.
6. `land --branch` of a head with its own worktree runs phase 4's refresh first, inside the land's ticket. A conflict refuses
   `land-branch-conflicted`, names the files and leaves the merge open. Add the code to the refusals that raise no `coordination-help`.
7. **Split.** The code is phase 3's scope; here is the proof. A landed discussion with no recorded status is not read as `open` by the pull, and
   nothing records it later. So the order after the land is: `fgos backlog set discussion:<ds id> --status open`, link, dependencies, and last
   the child's `ceiling`. Each command can be repeated after a stop. A child row without a `ceiling` stays still.

## Verify
`cargo test -p fgos --test all head_relay`, `cargo test -p fgos --test all head_session`, `cargo test -p fgos --test supervision_verbs`,
`cargo test -p fgos-supervision`, `cargo test -p fgos-questions`, `cargo test -p fgos-run-supervisor --test all head_relay`, then
`fgos coding test run --base shaper-self-serve-and-intent-router/plan`. Cases: criterion 1 end to end on a real repository, asserting that no question
was filed and that main holds the full content before and after the land; two lands from one head on a row, with someone else's
discussion naming the same row; two clones and one origin, where the second machine's keeper starts no shaper; a keeper pass that
opens the child's shaper after the ceiling and not before; a kill between claim and land.

## Rollback
Revert. Release the claims of phase 5's kind, and `discussion:<ds id>` the same way.
