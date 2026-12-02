# Tier 0 one-door plan: closing report

The plan is done. Phases 1-8 landed on main earlier; phase 9's full gate is now green, so phase 9 and the plan are
set `done`. Per-criterion evidence for criteria 1-11 is in `lead-261202-1340-tier-0-phase-9-handoff.md`; the earlier
red gates are in `lead-261202-1730-gate-failures.md`.

## Gate

`fgos release check --worktree <...>-p09b`, ticket `c-2311-1796236706073`, tip `89b7bcf7fc` (main through `e4cc1ac22e`
plus the 16 row closures): green. `npm test -- --test-concurrency=6` exit 0, `cargo test --workspace` exit 0
(18:38-19:13 UTC, 2026-12-02). The earlier red runs (c-10347, c-28028, c-30969) failed on a full `/tmp/r`; that
directory was gone when this run started and was recreated empty. `release.checks` still sets `TMPDIR=/tmp/r`.

## Rows (criterion 12)

16 of the 17 source rows close as `done`, each naming its land commit; their exact content is commit `c9897990d2` on
branch `261202-0538-tier-0-process-and-shared-leaves-one-door/p09b`. `p-pjc36yau3r` stays open: Windows clippy is not
clean and CI cannot reach that step (see criterion 3 debt below).

The row files are not in this land. `fgos run --writes` refused every `plans/backlog/p-*.md` path with
`write-outside-footprint`, although the plan lists each one exactly (widen `85a14521ca`), and this lead has no
`session write` grant. The secretary is asked to write the 16 rows from `c9897990d2` and land them.

Branch `p09b` itself must not be landed: its sync merge `89b7bcf7fc` turns `supervisor.maxLeads: 2` (owner order
2026-12-01 12:50) into `supervisor: {}` in `.fgos/config.yaml`.

## Named debt

- Criterion 3: the `process-containment` workflow is red on all three legs because cargo cannot clone the private
  `pkm-core` dependency of `fgos-agent-context-engine` in CI.
- Three follow-up rows, refused earlier by `backlog add` as near-duplicates while their sources were open: the Rust
  `host-runtime` `activated_host_bin` still trusts `releasePath` (`packages/host-runtime/rust/src/activation.rs:22`);
  `is_durable_temp` in `packages/execution/engine/src/credentials/store.rs:419` is a third copy of the temp-name rule;
  the CI `pkm-core` fetch failure. They open once the 16 rows are `done`.

## Cleanup

Superseded worktrees for the supervisor: `-p09`, `-p09b` (after the rows land), `-p09e`, `-p09f`, `-p09g` (empty,
from the refused run), and the earlier `-p03`, `-p03b`, `-p06`, `-p08` if still present.
