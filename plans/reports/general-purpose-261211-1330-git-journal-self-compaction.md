# Git journal self-compaction in the supervision sweep

Date 2026-12-11. Branch worktree-agent-af165be485d28a368.

## Prior art (reused / missing)
- Reused: `compact_git_journal` (packages/git/rust/src/incidents.rs), `Wal::compact_finished`, `Wal::archive_old_ledger`, `worktree_chain_in_use` as the keep rule, `journal_counts` idea (count without reading), the `tend_disk` sweep (apps/fgos/src/wiring/supervision.rs), `span_record` + `RecordDoor`, `observe-kinds.json` of supervision.
- History (`git log -S`): 02c9281695 introduced the verb, 35867816df ledger archive guard, 8e1ecbf63a per-pass cap for worktree/refs chains inside their own doors. No earlier automatic caller of the verb existed.
- Missing: a bound on a housekeeping pass, a cheap "is it crowded" question, any caller other than the verb. `fgos git compact` holds no operation lock: only the activation fence (GitDriver::new) and chains that already ended, so the sweep holds exactly the same.
- Callers: `compact_finished` <- `compact_git_journal` only; `compact_git_journal` <- the verb (git_incidents.rs) and 3 tests, all moved. GitNexus: `.gitnexus/run.cjs` is absent in this worktree, so impact was done with rg (blast radius confirmed by caller listing above). `list_retained_land` was not changed.

## Design
1. Trigger: new step `journal` in `tend_disk` (one line in supervision.rs); body in new `apps/fgos/src/wiring/git_housekeeping.rs` (no scheduler).
2. Safety: same function as the verb, so same keeps (checkout/registration still exists, unfinished chains, unknown-outcome transfers). Unfinished chains are kept whoever owns them. A foreign writer's FINISHED chain is compacted, as the verb always does (otherwise a dead writer's chains would pile up). Never called from land.
3. Threshold: more than 256 operation directories (one readdir, no chain read). Floor after full compaction was 106, bad point 1886; 256 is 2.4x the clean floor. Not proven for land. At most one pass per 5 min (stamp `.fgos/runtime/git-housekeeping.stamp`), because live worktrees keep chains above the floor. Bound per pass: 20 s, 300 chains, 5000 ledger moves (0.23 s/chain measured, so ~85 chains/pass under load; backlog of 1886 clears in about 2 h).
4. Visibility: `fgos.git.journal-pass` (subject kind `repository` added) with duration, chains compacted/kept/refused, ledger archived, trigger, pass_end. No doctor row: no new state class; doctor journal row stays a read-only warning (warns at 64, so it can warn in the 64-256 band; unchanged).
5. Overlap with branch worktree-agent-a98e681bb7d9e746d: supervision.rs gets two touches (one line in `tend_disk`, `span_record` made `pub(super)`); land.rs untouched. `packages/supervision/rust/observe-kinds.json` may also be edited by the tailSteps work (kinds/measures lists) - a textual merge conflict is possible there.

## Proof
- `the_sweeps_pass_compacts_finished_chains_only_when_crowded_within_its_bound_and_keeps_unfinished_ones` (packages/git/rust/tests/incidents.rs): at threshold nothing runs; one pass stops at its bound (`stoppedAtBound`); the next finishes; pending, foreign-writer unfinished and unknown-outcome chains stay. It is a separate test, not an extension of the verb's test: it owns threshold + bound, the verb test keeps owning the drain semantics; live-checkout keep is owned by the existing worktree.rs compaction test through the shared keep closure.
- `a_pass_stamp_younger_than_the_interval_holds_the_next_pass_back` (git_housekeeping.rs).
