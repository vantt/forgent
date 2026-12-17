# Phase 1: capture worker-discovered work at settle

## Inputs
- `plan.md` (this plan), Outcome 1.
- Prior art: `git show 6943966d04^:src/runner/loop.mjs` (`parseDiscoveredBlocks`, `captureDiscoveredWork`).
- RUL45: `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md#business-rules`; CTR003 in
  `packages/component-authority/model/contracts.yaml`; `core/instructions/untrusted-input.md`.
- Reused: `packages/execution/engine/src/steps/settle_attempt.rs` (`record_claim_frictions`),
  `apps/fgos/src/wiring/portfolio.rs` (`add_backlog_row`), `apps/fgos/src/wiring/backlog_door.rs` (`Door::add`).

## Footprint
See the phase table in `plan.md`, row 1.

## Steps
1. `run_result/discovered.rs`: `parse_discovered_blocks(text)` (fail-safe, never throws), `DISCOVERY_CAP`,
   `log_title(title)`, and `capture_list(texts)` that caps and dedupes by lowercased title within one run.
2. Brief: the claim instructions (the one place shared by prompt and brief) gain one line naming the channel.
3. Engine: `DiscoveredWorkSink` port beside `FrictionSink`; `StepPorts.discovered`; after the outcome is written the
   settle step reads `stdout.log` and the valid agent report, and hands each kept block to the port with the run's
   source (work id, else the Unit's plan dir). Every answer is a warning line with the sanitised title.
4. Host: `wiring/discovered_work.rs` resolves the source item (the work id when it names an item; else the plan's
   `source:` ids, used only when exactly one names an item), skips a title already captured from that source, and
   adds the row through `add_backlog_row` with `discoveredFrom`; `Door::add` writes the link in the `created` event.
5. CTR003 and RUL45 text name the settle step and the door.

## Verify
`cargo test -p fgos-execution --test run_result discovered`, `cargo test -p fgos-execution-engine --test settlement`,
`cargo test -p fgos --test backlog_add`, `--test backlog_door`, `--test backlog_checkpoint`, then
`node scripts/test-affected.mjs run --base origin/main`.

## Rollback
`git revert` the phase commit.
