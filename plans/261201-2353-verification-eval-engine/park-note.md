# Park note: verification and eval engine

Parked 2026-12-02 00:20 (Asia/Saigon) by owner order relayed by lead:SUPERVISOR: stabilization (ds-mqxkeqf44j) first,
at most two plans at once in total (`plans/standing-orders.md`, 2026-12-01 12:50). Plan status set to `draft`.

## State at park

- Phase 1: the unit ran to `pass` (ticket c-1604-1796144930573, unit run unit-run-1796144931505-998e1804).
  Its work is committed on branch `verification-eval-engine/p01` as `53ac506e54`, in worktree
  `/home/vantt/projects/forgent-worktrees/261201-2353-verification-eval-engine-p01` (clean). Not reviewed, not landed.
  The worker reports `cargo test -p fgos-execution` green, `--test check_contract` 7 passed, both contracts declared.
- Phases 2-8: not started.

## Next step on resume

1. Set the plan back to `running`, sync the p01 worktree with the trunk tip.
2. Review `git diff origin/main...verification-eval-engine/p01` with a code-reviewer against the phase 1 file. Two
   points the worker itself raised need a disposition:
   - The source walk was copied into `packages/execution/rust/src/check_contract/discover.rs` instead of lifted from
     `packages/observe/rust/src/record/registry/discover.rs` into a shared crate (phase brief and design principle 1
     forbid copying). Likely fix: widen phase 1 with `fgos supervisor widen` to the shared crate and lift it.
   - `fgos authority declare` rewrote `docs/platform/architecture-map.md`, which the worker restored, so
     `fgos authority render --check` reports drift. Widen phase 1 to that file or render it once at integration.
3. Land phase 1 with `fgos land verification-eval-engine/p01 --test packages/execution/rust/tests/check_contract.rs`,
   then run wave 2 (phases 2 and 3 in parallel).
