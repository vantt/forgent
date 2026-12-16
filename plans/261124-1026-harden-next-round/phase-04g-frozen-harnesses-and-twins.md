# Phase 4g: Delete the frozen mailbox harnesses, the dispatch twins and the terminal-control facade

Layer: T9 harnesses (and T5 twins). Size: 1 agent session(s). Depends on: 3b. Wave 15.

Retires: Node ~10,600 lines (harness ~6,000, twins ~4,000, facade ~600).

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t9.md §4 T9-7, §8 Q3
- reports/phase-00-inventory-t6.md §4 S1b
- reports/phase-00-inventory-t2t3-t8.md §4 D

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `scripts/lib/mailbox-behaviour-ack.mjs`
- `scripts/lib/mailbox-behaviour-run.mjs`
- `scripts/lib/mailbox-behaviour-score.mjs`
- `scripts/lib/mailbox-behaviour-v7*.mjs`
- `scripts/lib/mailbox-live-cli.mjs`
- `scripts/lib/mailbox-live-confined.mjs`
- `scripts/lib/mailbox-role-recorder.mjs`
- `scripts/lib/mailbox-wake-probe.mjs`
- `scripts/record-mailbox-hook-fixtures.mjs`
- `test/scripts/mailbox-*`
- `test/live/mailbox-behaviour*`
- `test/fixtures/mailbox-behaviour/`
- `src/runner/dispatch/`
- `src/terminal-control/`
- `test/runner/dispatch-*`
- `test/runner/llm-accounts.test.mjs`
- `test/runner/provider-*.test.mjs`
- `test/runner/tier-cell.test.mjs`
- `test/golden-recorders/credentials.recorder.mjs`
- `test/golden-recorders/confinement-cleanup.recorder.mjs`
- `test/helpers/ownership-marker.mjs`
- `test/terminal-control/`
- `test/setup/terminal-config.test.mjs`
- `packages/component-authority/model/doors/agent-hook-table.yaml`
- `packages/component-authority/model/doors/process-facts-proc.yaml`
- `packages/component-authority/model/components.yaml`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `.fgos/config.yaml`
- `packages/component-authority/model/doors/derive-executor-facts.yaml`
- `packages/component-authority/model/doors/global-fgos-directory.yaml`

## Steps

1. Delete the frozen mailbox measurement modules, `record-mailbox-hook-fixtures.mjs`, `mailbox-live-confined.mjs` and their tests and fixtures (D-R9: the measurements are recorded; live-confined is a slow trunk-red file).
2. Delete the dispatch twins they kept alive (`tier-cell`, `provider-adapter`, `llm-accounts`, `provider-capacity`, `provider-credential-probe`, `provider-credential-renewal`, `terminal-slot`, `worker-session`, `worker-session-boot`) and `src/terminal-control/`, after `rg` shows no other caller. `src/runner/dispatch/confinement/cleanup.mjs` (moved here from 3b) goes with `provider-credential-renewal`: it imports the renewal's write-back and the renewal test builds its seat homes with it, so the two leave together with `dispatch-confinement-{reaper-fence,credential-hygiene}`, `golden-recorders/confinement-cleanup.recorder.mjs` and `test/helpers/ownership-marker.mjs` (owner: `engine/tests/confinement_cleanup.rs`); name the Rust owners (`engine` accounts, credentials, transport; `terminal-control` crate; `run-supervisor` `terminal_slot.rs`).
3. Clear the debt on `agent-hook-table.yaml` and the script entries on `process-facts-proc.yaml`; drop the deleted files from `derive-executor-facts.yaml:24-28` and `global-fgos-directory.yaml:24`; drop `src/terminal-control/` from `components.yaml`.
4. Remove `test/scripts/mailbox-behaviour-v7n.test.mjs` from the land gate in `.fgos/config.yaml:357`. The land reads main's config (`session_write_publish.rs:378,626`), so this one-file change goes to main ahead of the branch (host step `fgos land --paths .fgos/config.yaml`).

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-execution-engine -p fgos-execution -p fgos-terminal-control`
- `npm test`
- run-one `test/architecture.test.mjs`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
