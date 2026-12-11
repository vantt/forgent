# Closing report: component authority acts at every stage

Branch `component-authority-every-stage`, base `d7982ffa54`, six commits of work plus two support commits. Nothing landed or released; the land and the gate are left to the land machine.

## Criteria

| # | Mark | Result | Evidence |
|---|---|---|---|
| 1 | core | met | `rg "authority check --diff"` finds the line in the implement skill, the rule unit and the worker contract; `cargo test -p fgos --test authority_check` green (linked-worktree refusal test included) |
| 2 | core | met | status-without-code and code-without-live-status tests in `check_rules.rs`; `graph` and `resource-referee` corrected to `live`; `check --all` reports 0 problems |
| 3 | core | met | consumer-without-edge test; 26 consumer entries removed from `contracts.yaml` (list in `phase-02-mismatches.md`); real non-code routes proposed as a backlog row in `phase-02-report.md` |
| 4 | core | met | `architecture.test.mjs` extended (stale `allowed` entry, `plugins` root), `rename.sh` reads the id through `fgos identity`, `bash -n` passes |
| 5 | core | met | spec §2.2 rule, `exception-on-subcomponent-path` refusal and `split-candidate` warning, one test each in `declare.rs`; two split candidates listed in `phase-05-split-candidates.md` |
| 6 | core | met | spec §3.3 two-step order; failure reproduced with an unknown field on the activated host; `an_unknown_field_is_refused` asserts the pointer |
| 7 | core | met | the `git grep` loop for every moved or deleted file prints nothing; `src/util` keeps `slug`, `normalize-path`, `unique-tmp-tag`, `refuse-symlink`, `store-error` with `platform-foundations`; `authority check --diff` ok, 0 new violations |
| 8 | core | met | principle 2 names `fgos authority check`; `AGENTS.md` regenerated |
| 9 | core | met on the branch, gate left to land | `authority check --all`: 588 violations (base 588), 0 problems. `cargo test --workspace` and `npm test` were run; failures seen were disk, `/tmp` quota and shared-target artifacts (see `triage-failures.md`); after the fix every file passes except `mailbox-live-confined` tests 10 and 11, which fail identically on base. `fgos release check --worktree` was not run here (land door) |
| 10 | debt-ok | none needed | `store-error.mjs` stayed as a T0 leaf (moving it to work-state added an upward edge, 588 to 590) |

## Left for the land machine (fg-server2)

- `fgos release check --worktree <path>`, the full gate, once on a quiet machine with free disk.
- Backlog rows proposed in the phase reports (not opened here): consumers that reach a provider by exec/event/document (phase 2); split candidates work-state (`store.mjs`) and runner (`loop.mjs`) (phase 5); the hexagon-exception reasons cite `p-3kjg52xfaa`.
- Rebase note: `src/session-host/head-plan.mjs` and `scripts/event-store/forge-probe.sh` import moved util files; other ready plans touching them need one import line changed.
- `/tmp` has old `mbx-confined-*` and `fgos-test-run-*` directories (about 3 GB) that exhaust the tmpfs quota; clear them before the gate.
- Do not share one `CARGO_TARGET_DIR` between two worktrees.

## Unresolved

- `apps/fgos/src/wiring/authority.rs` got one line outside the phase file list (`warnings` in the declare answer); needed for the warning to reach the answer.
- `rename.sh` now prefers `fgos` on PATH over the project shim, with a `node bin/fgos.mjs` fallback.
