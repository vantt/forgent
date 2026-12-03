# Phase 9: Tier-4 model rows and specs

Hold (written as a hold, not a park: a parked phase blocks admission of the whole plan, backlog p-qo6dsjzbfu): do not start until `261203-0930` is `done`; it shares `components.yaml` with tier-2 phase 13 and tier-3 phase 10, and `contracts.yaml` with tier-3 phases 3 and 10.

Capability: `code:implement`. Wave 4, after phases 1-8 (the specs describe the final code). The lead lifts it, with
a land that sets the row to `ready`, once `261203-0930` is `done`. Scan defects D1 (spec rest), D2 (spec), D3, D4,
D5, D7.

## Inputs

- `plan.md` Outcome 9, criterion 10; phases 1-8 reports.
- `packages/component-authority/model/components.yaml`: launch-gate paths (1328-1329) hold only
  `packages/run-supervisor/rust/src/gate/` (`unix.rs`, `windows.rs`); `gate.rs`, `go_pipe.rs`, `go_channel.rs` fall
  only under run-supervisor (439-441); run-supervisor `owns` (444-447) lacks the head-request route; neither
  `docs/platform/run-supervisor/` nor `docs/platform/agent-mailbox/` is in any component's paths. Line numbers move
  after tiers 2 and 3; find the rows by id.
- `packages/component-authority/model/contracts.yaml`: 17 "path prefix did not cover" notes for run-supervisor
  contracts (near 1359-1535 at `cc491b3018`).
- `docs/platform/run-supervisor/spec.md`: Node wording at 8, 11, 53, 227-229; `cancel-registry.mjs` at 66;
  `runtime-dir.mjs` at 357; "Last reviewed" at 18; the head-request route at 176, 196, 238.
- `docs/platform/agent-mailbox/spec.md`: Source line 12 names `codex_head.rs` (now `payload_head.rs`); 10 "Owner …
  (proposed)"; 171 "planned and does not exist yet".

## Files it may write

`packages/component-authority/model/components.yaml`, `packages/component-authority/model/contracts.yaml`,
`docs/platform/run-supervisor/spec.md`, `docs/platform/agent-mailbox/spec.md`, and its report.

## Steps

1. launch-gate's paths add `gate.rs`, `go_pipe.rs` and `go_channel.rs`; run-supervisor `owns` names the head-request
   route; each component gets its `docs/platform/<id>/` directory the way questions does. Use `fgos authority declare
   update` where it serves.
2. Drop the run-supervisor "path prefix did not cover" notes from `contracts.yaml`.
3. Rewrite the run-supervisor spec's Implementation and step lines to Rust where Rust runs, drop the two Node twins
   (phase 8), name the trust lock (phase 1), the ceiling and output measure (phase 2), settle-on-read (phase 5) and
   the layout door (phase 7). Fix the mailbox spec's Source, Owner and "planned" lines.

## Verify

`node --test test/architecture.test.mjs test/scripts/doc-health.test.mjs`; the `rg` checks of criterion 10. Pass
condition: criterion 10.

## Rollback

Revert the phase's merge commit.
