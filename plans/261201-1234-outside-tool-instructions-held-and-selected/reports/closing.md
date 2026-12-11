# Closing report

Branch `plan/261201-1234-outside-tool-instructions-held-and-selected`, phases 1-9 committed, not landed. Evidence per phase is in `phase-NN-report.md`; results below are as recorded there.

| # | Mark | Status | Evidence |
|---|---|---|---|
| A1 | core | met on the integration worktree; main-checkout part **waiting** | `scan` before capture: 10 unheld (AgentKit 8, GitNexus 1, MDView 1); after capture and `npm run build:skills`: 0 units, 0 problems; held bytes found byte-for-byte in the pre-capture `AGENTS.md` (phase-08-report). Waiting: host step 11 (`fgos internal outside-text capture --root <main checkout>`), which needs a head-permission row for the supervisor (`fgos supervisor raise --kind coordination-help`). Not marked met. |
| A2 | core | met by fixtures; live run **not done** | `cargo test -p fgos --test outside_text`, `node --test test/setup/outside-labels.test.mjs`. Live: GitNexus absent; `ak kit install` needs a remote registry; `mdview doctor --fix` edits global settings and deletes files outside the worktree, so only `--dry-run` ran. |
| A3 | core | met | `cargo test -p fgos --test outside_text`, `cargo test -p fgos-agent-start-context` (phase 3, 5 reports) |
| A4 | core | met except the GitNexus half on this table | shaper places no unit in any CLI row; GitNexus not installed so the composer skips it everywhere; the "not placed for shaper" half is proven by the fixture (`cargo test -p fgos --test start_context`). `start-table.md` written. |
| A5 | core | met | `cargo test -p fgos --test start_context`; every row in the table counts each unit at most once |
| A6 | debt-ok | partly met | SessionStart hook line proven by a process-level test (`cargo test -p fgos --test outside_text`, 9 pass). Land warning is built (`run_land` warnings) but has **no test**: the land fixture is in `apps/fgos/tests/supervision_verbs.rs`, outside the footprint. Named debt: add one case there. |
| A7 | debt-ok | met | three `clash` units labelled with their in-force rule, two `reference`/`skill`; clash units placed in 0 of 105 table rows |
| A8 | core | met by fixtures | `cargo test -p fgos --test outside_text`, `cargo test -p fgos-distribution --test outside_text` (21 pass) |
| A9 | core | met as narrowed (owner decision 1A, 2026-12-10) | bee detection row, `AGENTS.md` marker read, canary and its baseline entry, `.gitignore` block removed; false claims in `work-state/spec.md` fixed. The literal `rg` still matches historical logs and bee's own state-file references in `docs/platform/**` (18 files); those are not claims about fgOS behaviour and were left. |
| 10 | core | **not met: no green gate run on this machine** | `fgos release check --worktree` answered exit 4 (only a confined head can run it). `cargo test --workspace`: 487 test binaries ok, 1 red under parallel load (`wiring::doctor::identity::tests::the_shared_directory_row_recognises_this_machines_own_events...`; file untouched by this branch; passes alone and single-threaded). `npm test` on the final tree (3rd run, short TMPDIR): 6435 pass, 29 fail of 6486, down from 97 (1st run) and 43 (2nd). Plan-caused failures (doctor row pins, Data Dictionary #7, how-to catalog, node baseline, door allowance, citation drift, doc-health pointer to the retired canary, instruction projections) were fixed and no longer appear. The 29 left name nothing of this plan: 7 test files hit the 600 s per-file watchdog (`test/direct/fgos-merge`, `merge-gate`, `test/distribution/native-addon`, `test/intake/plan`, `test/runner/loop`, `test/rust-host/fgctl-init`, `fgctl-upgrade`) and still did when rerun alone; they build a dev host inside the test (`run-rust-dev-host.mjs`) on a machine at load average 13-19. Also red: `fgos --help --json through the host...` (`null !== 0`, a timeout), `dev door ...` (`ETIMEDOUT`), `end triggers that run while a publish child is in flight` (6 vs 1) and `a manual commit that slips in before the land` (timing race; backlog row p-du5zzobkqm). Not proven on a clean base. The gate must be run by `fgos release check` on a machine with spare capacity (fg-server2 land door). |

## Waiting and debt

- Host step 11 (main-checkout capture of gitignored `.claude/rules`): waiting, needs the permission row for the supervisor.
- A6 land test: named debt, the secretary should open the backlog row.
- A10 gate: must be run by the supervisor or secretary head (or the owner with a built host and native addon).
- Conflicts expected at land with plan 261209-1119-component-authority-every-stage: `contracts.yaml`, door YAMLs (`read-a-yaml-frontmatter-block.yaml`, `packaging-doctor-judgments.yaml`), `test/architecture.test.mjs`. Left unresolved on purpose.
- `p-7eb9e65b` may narrow to hooks and `settings.json` (D11), for the secretary.

## Footprint deviations (owner-approved)

Door row for `outside_text.rs` in the frontmatter door; two numbers in the doctor registry-size test; `relabelPending` call in `instruction-projections.mjs`; `check_units` in `outside_text.rs` and `start_context/outside.rs`; `architecture-map.md` regenerated by `authority declare`; the packaging, ASC, ACE and work-state spec lines.
