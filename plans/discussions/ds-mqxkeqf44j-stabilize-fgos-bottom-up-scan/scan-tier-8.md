# Tier-8 scan, 2026-11-30

Read-only Explore subagent (shaper scouting, D3), read from main e8774950a9. Spot-checked by the shaper: D3 (land.rs hard-codes CARGO_TARGET_DIR).

The tier-8 scan is done. I found 46 items on `supervision`. 5 of them are already done on main, 29 are real work, 6 are stale and 5 should be merged into other items. One discussion stays paused.

Everything was read from `main` at `e8774950a9`. I changed nothing, ran no `fgos` verb and no tests. Where a ring cause already covers an item, I link it as "ring #N" and don't repeat its evidence.

**Scope.** `supervision` is the only tier-8 component (`components.yaml:632-655`). Its code is `src/portfolio/` (one file, `plan-sections.mjs`) and `packages/supervision/rust/` (11 source files, 9 test files).

**What I left out:**
- Items already in `scan-tier-0..6.md`: p-imgwkzc7zs, p-dgsxugpdgd, p-ip5m4sbzyd, p-k6apgwaddh, p-5nma4otpmf, p-qyngb673pm, p-2xeig6lt7n, p-ufv3u65p3s, p-tep6reiuef, p-gnx7adt4xt, p-avjhx3gxas, p-5pdhc3hexl, p-xz3rns7o52.
- Plans 0719, 0940, 1125, 2137 and 2110, and branches `stop-wake-never-fire/p06`, `/p08`, `landing-load-dirty-main/*`, `sv/*` and `work-data-model/p05h`.

**Rows the lower tiers passed up to supervision**, which I report here: p-24daj7rjgg, p-tr2u3bdlce, p-pcfbembv6e, p-nqftk5hypy, p-u45wrvmnre, p-guquezcx6b, p-dcntoale6b, p-c34xgdfike, p-rv6ulfgb2k, p-kvqp2ih4mf.

**Lens shorthand** (`*` means the ring is inferred, because the model has no ring field):
- **S** = `8/kernel/orchestrator*/core`: plans, admission, keeper, watcher, wake.
- **L** = `8/kernel/dispatcher*/core`: the land door, `land.rs`.

## Items

| id | kind | component | lens | origin (+how) | state | evidence | flags | blocks | disposition |
|---|---|---|---|---|---|---|---|---|---|
| p-24daj7rjgg | row | supervision (`portfolio.rs` `order`) | S | 2026-11 (created 11-30) | open | `portfolio.rs:356-370` still sorts by priority, then `created`, then directory name | – | ring #15; owner's "finish November first" order (p-jfa2jsuhil) | real-work S |
| p-tr2u3bdlce | row | supervision (`wake.rs` admission) | S | 2026-11 (created 11-28) | open | `wake.rs:544-548` records only `publish-failed:{code}`. No check anywhere for a ready plan whose source cites a done item (grep of `portfolio.rs`, `wiring/supervision.rs`, `plan-contract-check.mjs` is empty) | – | ring #15 | real-work M |
| p-cufo443yoe | row | supervision keeper; the fix lands in `apps/fgos/src/wiring/supervision.rs` (no component covers it) | S | 2026-11 (created 11-30) | open | `wiring/supervision.rs:2344-2358` puts only stderr into `keeper-door-exit-N`. No run-id → session resolution | hexagon-violation (the run-id → session decision would go into the adapter; see D10) | ring #13 | real-work S |
| p-du3gbevrs5 | row | supervision (`watcher.rs`) | S | 2026-11 (created 11-23) | open | The fallback at `watcher.rs:499-506` skips only `StartReview`. `Action::None` kinds still wake (`watcher.rs:26-31`) | – | ring #13; p-ogziciqtrb's measurement waits on it | real-work S |
| p-ogziciqtrb | row | supervision (watcher `session-no-result`) | S | 2026-11 (created 11-23) | open | No written rule and no measurement found. The ring's method notes say the meaning is unverified | – | – | real-work S (measure first) |
| p-xpeg4jshiu | row | supervision (`core/watcher/pace/watcher-active.query.json`, `watcher.rs:334-350`) | S | 2026-11 (created 11-19) | open | The pace query matches only `fgos.plan.to = running` or a live lead. A plan going `ready` does not make the next tick a full one | – | detection delay up to `idleIntervalSec` (900 s) | real-work S |
| p-u45wrvmnre | row | supervision (`wake.rs`, `keeper.rs`) | S | 2026-11 (created 11-30) | open | `967d6f6067`: 0719 phase 6 closed without code (`phase-06-urgent-yield.md:48,59`). No "yield" in `packages/supervision/rust/src` | – | P0 plans held `held-no-lane` | real-work M (design first) |
| p-6csvjy3oqv | row | supervision | S | 2026-11 (created 11-26) | already-done-on-main | `ee32aa55bd` (11-30), `portfolio.rs:206-213` `all_parked`. Tests: `tests/portfolio.rs:748`, `tests/sources.rs:416` | row still `proposed` | – | close-with-evidence |
| p-xuazywhh56 | row | supervision (`sources.rs` `Discussions`) | S | 2026-11 (created 11-20) | already-done-on-main | `7ad8424d5a` (11-30), `sources.rs:119-154`. Test `tests/sources.rs:523` `a_settled_discussion_with_no_plan_is_one_standing_planner_start…` | spec lags (D2) | – | close-with-evidence |
| p-g6heszkdc7 | row | supervision keeper + sleep | S | 2026-11 (created 11-23) | already-done-on-main (tests); live proof pending | `91e8828fe4` (11-30). Tests `tests/keeper.rs:129` `a_wait_holds_its_record_until_its_until_passes…` and `apps/fgos/tests/sleeping_lead_worktree.rs:43`. The live check is 0719 phase 9 (`draft`) | – | – | close-with-evidence once 0719 phase 9 is recorded |
| p-pcfbembv6e | row | supervision (admission) + contract check | S | 2026-11 (created 11-20) | already-done-on-main (superseded) | `2b6d62f18f` (11-27): overlap never holds admission (`portfolio.rs:387`). Tests `tests/portfolio.rs:79`, `tests/wake.rs:1005`, `test/scripts/plan-contract-check.test.mjs:256` (warn only). Spec `:72,:297` | – | – | close-with-evidence |
| p-w2ixr4lyqh | row | supervision (`portfolio.rs` planner claim) | S | 2026-11 (created 11-28) | half-done | Branch `any-agent-row-and-planner-claim/p02` holds `a4f7490049`, `67123580b3` (`git cherry` `+`). 0940 phase 2 is `parked` (`589711d189`) | – | 0940 phase 3; one topic planned by two machines | real-work S (land p02 when 0940 is unparked) |
| p-5iq6tnsjdl | row | supervision (widen/admission) | S | 2026-11 (created 11-26) | open | Left out by 261127-0143 (`plan.md:116`, D2) and 261126-2318 (`plan.md:102`). No wait or rebase logic in `portfolio.rs:530-704` `widened_text` | – | ring #1 (widen) | real-work M |
| p-kvqp2ih4mf | row | supervision (admission capacity) | S | 2026-11 (created 11-26) | open | `wake.rs:532-535` compares against the fixed `max_leads` and `free_lanes`. No capacity gate | – | ring #6 | real-work L |
| p-nyqgn6nfwl | row | supervision crate (lint) + land config | L | 2026-11 (created 11-26) | open (whether clippy is clean is unverified) | CI already runs `cargo clippy … -D warnings` (`.github/workflows/ci.yml:414-415`, since `1cd91c992e`, 10-18). The land gates (`.fgos/config.yaml:326-350`) have no clippy step | – | – | real-work S |
| p-nqftk5hypy | row | supervision (`land.rs` gates) | L | 2026-11 (`-S` → 11-19) | open | `land.rs:8-11`: "unconfined, as the owner … Confined gates are not built here". `ShellRunner` at `land.rs:202-215` | – | – | real-work L |
| p-guquezcx6b | row | supervision (`land.rs` ports) | L | 2026-11 (created 11-29) | open | `land.rs:196` defaults `writer_is_dead` to false. `LandPorts` (`:273-301`) has no liveness field | – | ring #3 | real-work S |
| p-c34xgdfike | row | supervision (land door) | L | 2026-11 (created 11-26) | open | No branch deletion in `land.rs` (grep empty). The Git door `refs.rs:572` `delete_ref` already exists, so no tier-2 change is needed | – | – | real-work S |
| p-dcntoale6b | row | supervision (refuse by name) or git (2) / write-scope (0) | L | 2026-11 (created 11-19) | open | `land.rs:2901-2905` answers `land-paths-empty`. The cause is `scoped_commit.rs` `is_store_path` (261126-2324 `reports/integration.md:15-17`) | same cause as p-gnx7adt4xt | ring #5 | merge-into p-gnx7adt4xt |
| p-rv6ulfgb2k | row | supervision (`land.rs` `plan_dir_of`) + contract check | L | 2026-11 (created 11-25) | open | `land.rs:639-653` turns any file under `plans/<dir>/`, including the board's `log.md`, into a `{plans}` gate argument, so the board's legacy plan is checked | same cause as p-eldzmhlkl5 | ring #5 | merge-into p-eldzmhlkl5 |
| p-r3qqgwtcai | row | supervision (merge queue) | L | 2026-11 (`-S` → 11-19) | open | No queue or verdict binding in `land.rs`. 0056 `plan.md:164` kept it as its own row. Waits on T7 of ds-4pnwlztwq7 | domain-leak risk (G9) | – | real-work L |
| p-xdgjxoqluw | row | supervision spec/skills (T0 of ds-4pnwlztwq7) | S | 2026-11 (`-S` → 11-19) | half-done | Fixed: F2 (`core/agents/supervisor.yaml:3-6`), F3 (spec `:8` "Implementation: Live"). Open: F1 (`core/skills/fgos-lead/SKILL.md:92` still says "rebase"). F4 is tier 3 (p-duxnm52lzh). G7 unverified | – | – | real-work S |
| p-bmrmckasdn | row | supervision (naming) | S | 2026-11 (created 11-28) | open | "supervision queue" still appears in `docs/platform/supervision/spec.md` (3×) and `core/skills/fgos-supervisor/SKILL.md` (3×). "attention queue" appears nowhere | – | – | real-work S |
| p-u4gmg3dqfx | row | supervision reader (plan data) | S | 2026-11 (date in the row title: 11-21) | half-done (unverified) | Every `plans/*/plan.md` on main now has a vocabulary status (my loop over 217 directories found none outside `plan-vocabulary.v1.json:3`). The unreadable count from `supervisor plans` is unverified (verb not run). The row's Done-when is just "M" | Done-when broken | ring #15 | real-work S (re-measure, fix Done-when) |
| p-dkiyey4ttl | row | supervision (review) | S | 2026-11 (created 11-19) | already-done-on-main | `d0fcd1ee22` (11-19): `plans/discussions/ds-4pnwlztwq7-supervisor-review/advice.md:1-4`. Follow-up rows exist (p-xdgjxoqluw, p-r3qqgwtcai) | – | – | close-with-evidence |
| p-755psfxpmh | row | supervision (owner's release order) | S | 2026-11 (created 11-25) | stale | Named plans: 0004, 1558 ×2, 1557, 2143, 0056 and 2108 are `done`; 1556 is `withdrawn`; 1853 is `draft`. The 11-30 standing orders replace it | – | – | drop |
| 261118-1117-external-ui-integration-multica | plan (draft, P3) | supervision (admission as a port) | S | 2026-11 | open, no phases | `plan.md:15,30`: "No phase is written yet". Admission becomes a port | – | – | real-work L (deferred) |
| 261117-1430-portfolio-driving-draft | plan (draft) | supervision | S | 2026-11 | stale | Replaced by 261118-1045-project-supervisor (`status: done`). Last touched 11-18 | – | – | drop (withdraw) |
| ds-4pnwlztwq7-supervisor-review | discussion (paused) | supervision | S | 2026-11 | open (by design) | `DISCUSSION.md:14-16`: parked on purpose, its outcome lives in rows. Open: T0 (p-xdgjxoqluw), T2 harness preflight (row unverified), T3 (p-r3qqgwtcai), T6 (second doors). G9 at `:~105` | domain-leak (G9) | – | keep paused |
| ds-e6j4mqobei-land-and-release-build-once | discussion (open) | supervision land gates + packaging-distribution (9) | L | 2026-11 | open | `DISCUSSION.md:40,53,114-116` (A: time each land step; B+G: skip a rebuild when the input is unchanged). Sources p-vyzy7isj3z, p-7ww4jlg745 | – | ring #6 | real-work M |
| ds-64l3h22msc-gateway-cluster | discussion (open) | mostly gateway (9); supervision only via D4 (rename) and D20 (claim) | S | 2026-11 | open | `DISCUSSION.md:94,117` | – | – | merge supervision parts into p-bmrmckasdn and p-w2ixr4lyqh |
| any-agent-row-and-planner-claim/p02 | branch | supervision | S | 2026-11 | half-done | `git cherry` `+a4f7490049`, `+67123580b3` (9 files, including `portfolio.rs`) | – | p-w2ixr4lyqh | merge-into p-w2ixr4lyqh |
| heads-stable-and-able/p07d | branch | supervision land | L | 2026-11 | stale | Landed as `49c4081c54` (11-22) | – | – | drop |
| work-data-model/p06b | branch | supervision land | L | 2026-11 | stale | Rebuilt on main as `d74c7fb907`, then `ede8129656`. `close_cited_items` is at `land.rs:2403` | – | – | drop |
| shape/secretary-supervisor-powers | branch | supervision (docs) | S | 2026-11 | stale | On main as `ds-nmk2mz6vkk` (settled, `a1022572a8`) | – | – | drop |
| shape/supervisor-review-2 | branch | supervision (docs) | S | 2026-11 | stale | Round 2 (SR-D6..SR-D10) is on main in ds-4pnwlztwq7 | – | – | drop |
| D1 | defect | supervision | S | unknown | open | Spec `:72` lists every admission hold code except `lead-role-unavailable`, which `wake.rs:542` emits | – | – | real-work S |
| D2 | defect | supervision | S | 2026-11 | open | Spec `:82` gives the default `schedulingSources` as `plans, workflow-cases`; `core/config-standard/watcher.yaml` has `[plans, workflow-cases, questions, discussions]`. Spec `:178` says a settled discussion becomes a supervisor wake; the code makes it a keeper standing record (`sources.rs:119`). 0719 phase 8 (`ready`) owns the spec | – | – | merge-into 0719 phase 8 |
| D3 | defect | supervision | L | 2026-11 | open | `land.rs:30,1232-1234` hard-codes `export CARGO_TARGET_DIR` in the core land door. ds-4pnwlztwq7 G9: merge, gate and push are coding mechanics in the domain-free layer (`land.rs`, 3097 lines) | domain-leak | – | real-work M |
| D4 | defect | supervision | S/L | unknown | open | The model says `layer: kernel`. The crate depends on infra crates (`Cargo.toml`: fgos-git 2, event-store 3, observe 3, identity 1, holder-lock 1) and spawns `sh` (`land.rs:206`) | hexagon-violation | – | real-work S (fix the model layer) or L (split land out) |
| D5 | defect | supervision | S | 2026-11 | open | Two plan readers: `portfolio.rs:1033` `read_phase_table` / `:176` `read_parked`, and `scripts/plan-contract-check.mjs:146-165` `findPhaseTable` ("Mirrors the supervisor's reader") / `:168` `PARKED_LINE` | second door (L9) | the check-vs-admission drift that caused p-pcfbembv6e | real-work M |
| D6–D9 | defect | supervision model/spec | S | – | open | See Model gaps G1-G4 | – | – | real-work S each |
| D10 | defect | supervision wiring | S | 2026-11 | open (how bad is unverified) | `wiring/supervision.rs:2310-2342` decides wake targets (session proven dead, project match) in the adapter. Spec `:78` says the keeper decides and the wiring only executes | hexagon-violation (possible) | p-cufo443yoe | real-work S |

No upward dependency: only `apps/fgos` (tier 9) depends on `fgos-supervision`. No TODO, FIXME, `todo!` or `unimplemented!` in the component's paths, spec or `core/watcher`.

## Unmapped
- **The script `scripts/plan-contract-check.mjs`, which no component covers:**
  - **p-eldzmhlkl5:** legacy plans are refused under `--plan` but only warned under `--all`. The `legacy plan:` prefix is at `:537`. Ring #5.
  - **p-pijh7txeft:** `activeOverlaps` at `:504-508` ignores `blockedBy`. It is now only a warning, so it is probably stale.
  - **p-qvgaqip4tj:** plan 261125-1259 was withdrawn and overlap now only warns, so it is probably stale.
- **p-qetjbjkmwr:** area says supervision, but the work is in `scripts/run-tests.mjs`, the systemd and doctor rows (`apps/fgos`) and tmpfs cleanup. Possibly resource-referee (tier 0); unverified. Ring #6.
- **p-oirxsdlu3y:** skill text in `core/skills`, which no component covers. Ring #3.
- **p-6ock5utzfd and p-xnu3jnds2u:** grants in the session-host permission table (tier 3). The tier-3 scan missed them. ds-nmk2mz6vkk is settled.
- **p-rk25cfw4ct:** runner (tier 7) owns it. `src/runner/merge.mjs:870` would call the supervision landing use case, which itself does not change.
- **No supervision code to change:**
  - p-jfa2jsuhil (an instruction rule)
  - p-2qle2tjflb (HARDEN order, T8 = supervision)
  - p-z5cxep5x6h (`apps/fgos/tests/supervision_verbs.rs`, no component)
  - p-fllz2aajji (`apps/fgos/src/wiring/questions.rs`, spec `:267`)

## Model gaps
- **G1 (D6), files no component covers:**
  - `packages/supervision/contracts/` (3 files) and `packages/portfolio/contracts/` (3 files); `contracts.yaml:1242-1853` says "path prefix did not cover".
  - `core/watcher/` (20 files), although spec `:11` names it in Source.
  - `apps/fgos/src/wiring/supervision.rs` (4633 lines, which spec `:78,:160` calls the executable authority), plus `wiring/portfolio.rs` and `wiring/doctor/supervision.rs`.
  - `core/config-standard/{supervisor,watcher}.yaml` and `core/skills/fgos-supervisor/`.
  - Also, `paths: [src/portfolio/]` is a single 81-line file, while the crate appears only in `source`.
- **G2 (D7):** `layers.yaml:25` names tier 8 "Skill and Domain (no file today)", but supervision sits there.
- **G3 (D8):** the model's `admission` (tier 9) is documentation admission. Plan admission lives in supervision (`wake.rs`, `portfolio.rs`, spec `:72`). The ring scan (#15, "admission (9)") and the 0719 authority map use the wrong id.
- **G4 (D9):** spec `:47,:101,:105,:108` still say "(planned)" for files that exist (spec `:32` says these marks are historical). The "Interim" note at spec `:119` points to 0056, which is `done`.
- **G5 (D4):** the `kernel` layer contradicts the crate's infra dependencies and process I/O.

## Method notes
- **Row selection:** I filtered the 404 proposed rows by keyword, then by symbol (supervisor verbs, keeper, watcher, land and admission terms). Rows with no path and no supervision symbol could be missed.
- **Already-reported test:** I counted an item as already reported only if a lower-tier scan has it as a table row. A prose hand-off ("supervision land door") counted as not reported. p-avjhx3gxas was handed over as already done in `scan-tier-2.md:83`; I did not re-check it.
- **Land items:** these split between `land.rs` (supervision), the uncovered `scripts/plan-contract-check.mjs`, and `.fgos/config.yaml` gates. Ownership depends on which fix is chosen (p-dcntoale6b, p-rv6ulfgb2k, p-eldzmhlkl5).
- **Not run:** I ran no clippy, cargo or node tests, so test names are cited but not run. The `supervisor plans` unreadable count (p-u4gmg3dqfx) and G7 of ds-4pnwlztwq7 are unverified.

## Not reached
- T2 (harness preflight) of ds-4pnwlztwq7: I did not check whether a backlog row exists for it.
- G7 (enabling the watcher must not wake the supervisor): not checked in `doctor --fix` code.
- Old August discussions (ds-pr6dpmhutx, ds-xjmfky7ich, ds-izwfo6f267, ds-ah5r4zn2ab): I skipped them as legacy Node merge and orchestration and did not read them closely.

tier-8 scan: 46 items (26 rows / 2 plans / 3 discussions / 5 branches / 10 defects), 5 already done, 29 real work