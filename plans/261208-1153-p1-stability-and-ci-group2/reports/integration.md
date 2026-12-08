# Integration report (no gate run here)

Per the owner's instruction, the full gate (`fgos release check`), land and release are left to the land machine (fg-server2). This report covers what was done and proven in the worktree.

## What the plan found at execution time
Phases 1 and 7 to 11 had nothing left to do: the base already held commit `2462cb1268` (all proposed rows reconciled, 230 sections). Phase 12 therefore only closed rows and removed sections of closed rows.

## Results per row
| Row | Result | Proof |
|---|---|---|
| p-xwlnza4fsz | done | `node scripts/check-backlog-reconciliation.mjs` prints OK for 225 proposed rows |
| p-h4iivn52op | done | pi 1.4.0 has no cap flag; per-account `models.json` override observed to bound the request (`reports/pi-facts.md`); documented in agent-confinement spec 13.1 |
| p-jiiyn2oteu | done | `test/repo/ci-workflow-advisory-legs.test.mjs` (2 tests pass); spec bullet |
| p-auypprszfz | done | gap found and fixed in `rotation/measure.rs` (stale sidecar quota kept); `cargo test -p fgos-session-host --lib rotation` 35 of 35 |
| p-hmgeirtvfb | stays proposed | no real update-banner screen could be recorded (`reports/codex-banner-facts.md`); no vector invented |
| p-24dxhwq7zr | stays proposed, Why narrowed | two definitions added; council identity is not in the store (`reports/council-instability.md`) |

## Rows for the secretary to open
Drafts for items 2 to 4 are in `reports/row-drafts/` (see its README).

1. Capture a real codex update-banner screen when one appears, then add the `StartBanner`/`setup_markers` entry and vector (p-hmgeirtvfb remainder; step timeout appears to fire by reading, not confirmed live).
2. Attempt record should carry the failure reason (27 execution-failure and 13 blocked attempts have none).
3. Unit and attempt records should carry workflow, pattern and council seat name.
4. Mark a resume or reopen on the attempt it re-runs.
5. Record one real Stop-hook payload from a quota-stopped turn (owner-side; whether the hook fires then is unproven).
6. pi: the runner pool names `deepseek/deepseek-v4.1-flash`, which the local `pi --list-models` does not list; the owner matches ids when writing `models.json`.

## Notes for the land machine
- Test `a_session_opened_by_hand_gets_the_rules_scoped_to_hand_opened_sessions_as_its_one_additional_context` fails in a linked worktree with "the project has no name" (no untracked `.fgos/config.yaml` there) and passes in the main checkout; not caused by this change.
- `plans/backlog.md` index still shows the closed rows as proposed; it is regenerated at land.
- Not run here: `fgos release check`, `cargo test --workspace`, `npm test`.

## Owner ideas (unchanged from plan)
Reconciliation check stays red after any new row; one verb to stop and settle a single run.
