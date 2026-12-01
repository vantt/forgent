# Phase 13 closing report: integration and close

Lead `head:lead-forgent-261117-0833-standa-323fc`, 2026-11-30 (+07).

**Result:** the plan is done. All three `[core]` criteria pass with evidence below. The three `[debt-ok]` criteria (4, 5, 6) are not met and are recorded as named debt. The full gate is green on the landed tip.

## Integration

The full gate on main after phase 9 (ticket `c-26501-1796022842732`) found regressions phase 9 had caused against covered behaviour. Branch `standardize-invocation-and-account-config/p13` fixed them in three commits, landed as `4be77648b9`:

- `8c7ff581eb`: a requested invocation id resolves to the mounted default when the default replaced the entry. Before phase 9 the flat entry ignored the id.
- `b9a5aaeb2b`: `with_default_executor` again copies the default's non-launch keys (`allowCrossProvider`, `providerModel`, and the like) onto each entry it fills. Missing `allowCrossProvider` broke the spawnWorker "reports the template" test and the loop discovery-dispatch tests.
- `9e9bff5d59`: `names_default_executor` is back to its exact pre-phase-9 body. Review of `b9a5aaeb2b` had found that its extra match let an unregistered `<program>-cli` pin (for example `codex-cli`) count as the default and get past `disallowedProviders` / `disallowedExecutors`. The lookup cases in `packages/execution/contracts/planning/resolve.json` are restored, and new resolve and governance cases prove a `codex-cli` pin is refused.

Gate evidence:

| tip | ticket | result |
|---|---|---|
| `b9a5aaeb2b` | `c-5411-1796032897115` | green |
| `9e9bff5d59` (landed) | `c-7396-1796033874031` | green: `npm test -- --test-concurrency=6` exit 0, `cargo test --workspace` exit 0 |
| land of p13 | `c-10704-1796035624473` | main `4be77648b9`; land gates passed; worktree `…-p13` removed |

Review of the three commits by a reviewer subagent found no blocking finding. Its minor notes and their dispositions:

1. **Deferred (named debt below).** An entry whose single invocation equals the mounted default key for key accepts any requested invocation id, where pre-phase-9 refused an unknown id.
2. **Rejected.** A default carrying its own `invocations` loses them on the entries it fills. `core/config-schema/runner.schema.yaml` allows only `command`, `args`, `adapter` and `env` on `runner.executor`, so that shape is outside the schema.
3. **Rejected.** The missing resolve case for that shape follows from note 2.

## Live re-check on fg-server2 (2026-11-30, after the phase 11 activation)

- `fgos config check --json`: 58 findings, none `config-redundant-value` on `runner.executors.claude.invocations` or `runner.executors.gemini.invocations`.
- `~/.fgos/config.yaml`: no `runner.providers` key, and no `runner.executor` at all.
- `fgos dispatch explain --for review`: binds `agy-cli-bwrap` (source `invocation-default`).
- `fgos dispatch explain --for code:implement`: binds `agy-herdr-bwrap` (source `invocation-default`).

## Acceptance criteria

1. **[core] Passes.** The re-check above. Phase 7 report: `reports/phase-07-fg-server2-cleanup.md`.
2. **[core] Passes.**
   - Phase 9 landed `8a230fb22c`; its regressions are fixed by `4be77648b9`.
   - `rg -n 'get\("executor"\)' packages/execution/rust/src` shows no read of the default's `command`, `args`, `adapter` or `env` as entry fields. The one `runner.executor` read left (`executor_model.rs:490`) only matches names through `names_default_executor`; the other hits read a binding's executor id.
   - The global `runner.executor` was unset in phase 11 (`reports/phase-11-default-executor-global.md`).
   - The full gate is green on `9e9bff5d59`.
3. **[core] Passes.** Phase 10, landed `0ff1187ac7`.
4. **[debt-ok] Named debt.** No session ran on fg-server or design-lap inside this plan. The phase 7 and phase 11 global cleanups are still owed there.
5. **[debt-ok] Named debt.** agy accounts have no probe, so the mucdong quota quarantine cannot be lifted through its door (`reports/phase-12-live-proofs.md`).
6. **[debt-ok] Named debt.** The `agy-cli-bwrap` writer run did not happen. The same missing probe left agy quarantined, so the run fell back to deepseek (`reports/phase-12-live-proofs.md`).

## Named debt (backlog rows requested from the secretary)

- **D1 (criterion 4):** run the phase 7 and phase 11 global cleanups on fg-server and on design-lap, each from a session on that machine.
- **D2 (criteria 5 and 6):** agy accounts need a probe leg, so a quota quarantine on an agy account can be lifted through its door. Then run one real `agy-cli-bwrap` writer run, adding `--new-project` with one owning proof only if it fails without it.
- **D3 (review note 1):** `resolve_executor_config`'s mounted-default fallback (`packages/execution/rust/src/executor_config.rs`, `mounted_only`) accepts any requested invocation id when a user entry's single invocation equals the mount key for key. It should answer only that invocation's own id, as the doc comment says.

Backlog p-w7ycay7zhm is done: criterion 2 passed.

## Cleanup for the supervisor

- `/home/vantt/projects/forgent-worktrees/261117-0833-standardize-invocation-and-account-config-p12`, branch `standardize-invocation-and-account-config/p12`: holds scratch commit `ae9e7f7768`, which was never meant to land. It is not delivered to main, so `--delivered-to main` refuses it. Remove it only on the owner's or secretary's word.
- The `…-p09` and `…-p13` worktrees are already removed (p13 by its land).
- Merged branches `standardize-invocation-and-account-config/p09` and `/p13` can be deleted with `fgos worktree remove --delivered-to main`, or the branch-cleanup door.
