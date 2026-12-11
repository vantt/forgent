# Closing report

Branch `plan/261201-1234-outside-tool-instructions-held-and-selected`, phases 1-9 committed and landed on main as `land outside/int` (f4ee31a6c3, 2026-12-11 00:03); phase table set `done` 2026-12-11. The branch's last doc fix (`759bdfc58d`, work-state pointer to the retired canary) is superseded on main, which already carries the corrected line. Evidence per phase is in `phase-NN-report.md`; results below are as recorded there.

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
| 10 | core | met | Full gate green on main `e82930d61d` (contains the plan's land `f4ee31a6c3`): `fgos release run` ticket `c-1583615-1796935272161` answered `released` 2026-12-11 21:28Z, `npm test` and `cargo test --workspace` green, activated `sha256:9957da1d` (previous `7857efb4`). The earlier ticket `c-4193981` died `runner-gone`. The local runs this row recorded before (29 `npm test` failures from per-file watchdog timeouts on a machine at load 13-19, and one parallel-load red in `cargo test`) are superseded by this run. |

## Waiting and debt

- Host step 11 (main-checkout capture of gitignored `.claude/rules`): waiting, needs the permission row for the supervisor.
- A6 land test: named debt. `fgos backlog add` from the lead answered `verb-timeout` (2026-12-11 02:4x, empty detail; `backlog show` of the minted id `p-zzwkcmoj2h` then answered `unknown-item`), so the row is not open. Secretary: open it. Title "Prove the outside-text warning that fgos land prints"; done when one case in `apps/fgos/tests/supervision_verbs.rs` lands a branch whose fixture carries a changed outside unit and asserts the land succeeds and prints one warning line per changed unit (tool, file, bytes, digest); area packaging-distribution, P2. The friction record of that timeout was refused (`friction-invalid-input`, subject format) and is noted here instead.
- A10 gate: green (release ticket `c-1583615-1796935272161`, main `e82930d61d`). The plan stays `running` only until the output of host step 11 is recorded here; that step waits on owner question `q-dwz6opetly`.
- Conflicts expected at land with plan 261209-1119-component-authority-every-stage: `contracts.yaml`, door YAMLs (`read-a-yaml-frontmatter-block.yaml`, `packaging-doctor-judgments.yaml`), `test/architecture.test.mjs`. Left unresolved on purpose.
- `p-7eb9e65b` may narrow to hooks and `settings.json` (D11), for the secretary.

## Footprint deviations (owner-approved)

Door row for `outside_text.rs` in the frontmatter door; two numbers in the doctor registry-size test; `relabelPending` call in `instruction-projections.mjs`; `check_units` in `outside_text.rs` and `start_context/outside.rs`; `architecture-map.md` regenerated by `authority declare`; the packaging, ASC, ACE and work-state spec lines.
