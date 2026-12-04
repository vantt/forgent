# Lead progress: 15 of 17 phases on main, full gate green, parked on phase 14

Lead `head:lead-forgent-261204-1134-tiers-f3bc3`, 2026-12-05 02:28 (Asia/Saigon).

## Where the plan stands

Phases 1-11, 13, 15 and 16 are landed and set `done`. Phase 17's code is landed. Phases 12 (close) and 17's live
proof wait on the two items under "Waiting on".

The full gate is green on main at `5bf4b5a828`: `fgos release check --worktree
/home/vantt/projects/forgent-worktrees/261204-1134-tiers-0-8-late-rows-p12c`, ticket `c-49548-1796410506894`. Both
`npm test` and `cargo test --workspace` exit 0.

The first gate at `0883aade84` (ticket `c-44522-1796408376317`) was red. The red came from this plan's own new checks
catching real problems:

- Phase 7's widened leftover check caught three leaking test files: `codex-auth-guard-*`, `ort-static-*` and
  `rot-store-*`. They were fixed in `tiers-0-8-late-rows/p12b`, report `phase-12-fix-a-report.md`.
- Phase 8's case-count check over-counted a skipped suite, `install-ps1.test.mjs`. It was fixed in
  `tiers-0-8-late-rows/p12`, report `phase-12-fix-b-report.md`.
- Phase 7 also broke one existing runner test that leaks on purpose. Phase 8's fix round repaired it.
- `fgctl`'s `git_wal_activation_gate` NotFound was a shared cargo-target race. It passed on rerun and in the second
  gate.

Footprint widens made with `fgos supervisor widen`:

| Phase | Paths added | Why |
|---|---|---|
| 3 | `provision.rs`, `work_create.rs`, `orphan.rs`, `packages/git/rust/src/worktree.rs` and its test | cover unit worktrees; git door verb `mark_skip_worktree` |
| 9 | `scripts/test-select-mutate.mjs` | caller of the new addon layout |
| 2 | `land_crash_matrix.rs` | the old refusal assertion is now the intended success |
| 11 | `apps/fgos/src/wiring/supervision.rs` | production source of the new event |
| 17 | `supervise.rs`, its fixture, `settle_attempt.rs`, `settlement.rs`, `writer.rs` | phase 16's out rows that serve Outcome 15 and p-atqxw6gly4 |
| 12 | the leak and regression sites above | criterion 12 |
| 14 | `.fgos/config.yaml` | no effect: see "Waiting on" |

## Waiting on

1. **Phase 14, the owner (q-kvn3wc5dbv).** Branch `tiers-0-8-late-rows/p14`, tip `3aa0be699f`, holds exactly the one
   `land.gates` entry of q-bazhsottln A. It measured a median of 0.646 s and a slowest run of 0.972 s over five runs.
   Both the confined run door and the land door refuse `.fgos/` paths as outside the footprint (row p-v5ee3ud76g),
   so the land needs the owner's own `fgos land tiers-0-8-late-rows/p14`.
2. **Phase 17, a release activation, then the lead.** Criterion 17's live units mean something only on an activated
   release that carries `b94181da91` and `29358a48b5`. Restoring the route order (step 4) writes `.fgos/config.yaml`,
   so it also waits on 1.

## Findings and dispositions

- **Phase 13.** The fresh-login clear was narrowed to `auth-token`. Accepted and fixed to cover every
  provider-capacity quarantine.
- **Phase 3.** Three findings, all accepted and fixed:
  - live unit worktrees were not covered;
  - orphan relocation refused the placed config;
  - a direct `git` spawn broke the one-door scan.
- **Phase 9.** `unlinkSharedDirs` left the per-checkout addon root behind. Accepted and fixed.
- **Phase 17 review.** Four findings accepted and fixed:
  - the meter test could not tell JSON from text;
  - the tool-result check sniffed bytes;
  - the decision-table rows were missing;
  - the accounts test was folded into the existing one.

  One finding was rejected: "worker closed" is implied, because settlement runs after `supervise` returns and the
  adopt path checks closed state at `start.rs:965`.
- **Phase 15.** The verdict is **stop**. The secretary was mailed, because on stop the plan has her ask the owner.

## For the closing report

- **Remaining risk.** Phase 3 marks the tracked `.cargo/config.toml` skip-worktree in new worktrees. If trunk changes
  that file, a merge into a phase branch may conflict.
- **Door gaps seen, each already on its own row or raised:**
  - the `.fgos/` footprint match (p-v5ee3ud76g);
  - a refusal without an operation id (p-m5m2gjh2mt);
  - the runner leaves a blocked unit's in-scope edits uncommitted for the next unit (mailed to the supervisor);
  - a gate spawn `ENOENT` on two worktrees.
- **Worktrees kept by lands (`worktree-dirty-preserved`):**
  - `-p03`, holding a report edit already carried to main;
  - `-p12`, holding a regenerated `mutation-census.v1.json` (a test side effect);
  - `-p12c`, the clean gate worktree.
