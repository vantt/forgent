# Tier-7 scan, 2026-11-30

Read-only Explore subagent (shaper scouting, D3), read from main e8774950a9. Spot-checked by the shaper: DF1 (src/runner/loop.mjs:68 imports ../cli/exit-codes.mjs).

I found 51 open, half-done or already-landed items on tier 7. 12 are already done on main and 21 are real work. I changed nothing, ran no `fgos` command and ran no tests, so any timing claim below is unverified. Everything was read from `main` at `e8774950a9`.

**Scope and exclusions**
- I dropped every id already listed in `scan-tier-0..6.md` and `scan-ring.md`. Those files are uncommitted in this worktree.
- After that, 127 of the 404 `proposed` rows were left to check.
- 5 of the 17 unmerged branches that touch tier-7 paths had not been reported before.

**What the eight `h-*` rows are.** Each is one `spec.md` under `docs/platform/runner/subcomponents/`. All eight have `layer: infra`, `parent: runner`, and the spec line `Implementation: Carriage only; implementation truth not certified`.

| id | what it is |
|---|---|
| h-02842f76ffd2 | Runner Data Dictionary |
| h-2e032393add1 | Runner Open Gaps |
| h-37aced3896a8 | Runner Edge Cases Settled |
| h-6979005beaf7 | Runner Business Rules (the RUL series) |
| h-6df5686d0d54 | Runner Actors & Access |
| h-ce5b9771a26a | Runner Entry Points & Triggers |
| h-d3b49ef7edf5 | Runner Visuals |
| h-f34e0d170d89 | Runner Pointers (implementation) |

Only h-2e032393add1 (DF5) and h-f34e0d170d89 (branch p07r) have items.

**Lens shorthand.** `*` means the ring is inferred, because the model has no ring field.

| code | stack / hexagon / ring / domain-scope | covers |
|---|---|---|
| WS | 7/domain/none*/core | work-state, `src/state` |
| WI | 7/use-case/router*/core | work-state intake, `src/intake` (per-file exception layer) |
| RN | 7/infra/orchestrator*/core | runner, `src/runner/*.mjs` |
| RM | 7/infra/driver*/core | runner `merge.mjs` |
| DRL | 7/infra/router*/core | domain-registry-loader; its code is really `src/state/domain-registry.mjs`, kernel exception |
| DOM | 7/domain/none*/coding or marketing | domain-components and coding-domain |
| DIST | 7/use-case/none*/core | distillery (status `retired`) |
| EDI | 7/domain/none*/core | enduser-docs-index and -authoring |

## Items

| id | kind | component | lens | origin (+how) | state | evidence | flags | blocks | disposition |
|---|---|---|---|---|---|---|---|---|---|
| p-a6yyrbo4ix | row | work-state (`hot-lock.mjs`) | WS | 2026-11 (-S → 11-18) | already-done-on-main | `9578108c20` (10-22, H23). `hot-lock.mjs:379` `finally`. Test `hot-lock-tx.test.mjs:127` "a thrown callback releases the lock and rethrows its own error"; `:198` covers releaseFailure | – | – | close-with-evidence |
| p-b91d487a | row | runner (`merge.mjs`) | RM | 2026-07 (created) | already-done-on-main | `4dc4f8f250` (07-29). `isAlreadyMerged` at `merge.mjs:436`. Test `merge.test.mjs:644` "landRunnerItem is idempotent…" | – | – | close-with-evidence |
| p-4b7dd2ed | row | coding-domain (exploring skill) + `.gitignore` | DOM/coding | 2026-07 (created) | already-done-on-main | `2bbd8f70fd` (07-28) un-ignored `/docs/history/`; `.gitignore` has no `docs/history` line now. Rule kept at `domains/coding/skills/fgos-coding-exploring/SKILL.md:62`. The row itself says "ĐÃ ĐẠT" | – | – | close-with-evidence |
| p-4c81ca74 | row | work-state (`intake/plan.mjs`) | WI | 2026-07 (created) | stale | `buildDecomposePrompt` no longer exists. Judge subprocess retired in `794df20e0f` (08-07); description and CONTEXT fed in by `4f72a9f406`. Callers now send a verdict (`plan.mjs:246` `resolveCallerPlanVerdict`) | – | – | drop (superseded) |
| p-af05e742 | row | work-state (`intake/discovery.mjs`) | WI | 2026-07 (created) | stale | `buildDiscoveryPrompt` removed in `794df20e0f`. `discovery.mjs:44-47` says the nested `claude -p` judge is gone | – | – | drop (superseded) |
| STR69b | row | work-state (`awaiting-context.mjs`) | WS | 2026-07 (-S → 07-22) | open | `awaiting-context.mjs:15` `MATERIAL_FIELDS = ['title','status']`. No event trail in the projection | – | reads STR70a | real-work S |
| STR70a | row | work-state (`replay.mjs` gates, `awaitingContext`) | WS | 2026-07 (created 07-21) | open | No `distillate` anywhere in `src/`. `replay.mjs:173` gate fold has no distillate record | – | STR70b, STR71, ds-5i3t6na4ym | real-work M |
| STR70b | row | work-state | WS | 2026-07 (created 07-21) | open (blocked on Q1) | Done-when is a decision on where raw turns live | – | waits on STR70a usage data | real-work M (deferred) |
| STR62 | row | work-state (data model) | WS | 2026-07 (created 07-19) | stale | Done-when reads "Chưa xác định" (not decided) | – | – | drop, or keep deferred |
| STR27 | row | work-state (spec §13 fleet orchestrator) | WS | 2026-07 (-S → 07-16) | open (deferred) | `docs/platform/work-state/spec.md:1176+` lists it as deferred | – | – | real-work L (only when a real fleet needs it) |
| STR36 | row | work-state (`src/evolve`), placement unverified | WS | 2026-07 (-S → 07-17) | stale | "entropy-trend" does not exist in `src/`. `frontier.mjs:238` names an `entropy.mjs` that is not on main | – | – | drop |
| p-28dd950c | row | work-state (`graph-metrics.mjs`) | WS | 2026-07 (-S → 07-27) | open | `graph-metrics.mjs:170` `goalScopedSet(view, focusId)` takes one focus only | – | – | real-work L |
| p-ixrbglli5o | row | work-state (cleanup gate; lowest tier changed) + doc write door (9) | WS | 2026-11 (created 11-06) | half-done | Item 4 landed: `4a731ffa98`, `cleanup-harness.mjs:427-436`. Plan 261127-1003 is `running`, phase 6 still open | – | measurement on real items | merge-into 261127-1003 |
| p-ed6pdv7kgn | row | work-state (`hot-lock.mjs`) | WS | 2026-11 (created 11-18) | open (idea, Work layer deferred) | Done-when only says "considered when Work resumes" | – | – | drop, or keep deferred |
| p-tnxbnqboeb | row | work-state event field (7) + verbs (9) | WS | 2026-11 (-S → 11-12) | open | `command-registry.mjs` has only 4 `source`/`caller` flag entries. No caller field in `replay.mjs` | spans 7/9; whether the stored field lives in tier 7 is unverified | Work batch (decision 78) | real-work M |
| p-rk25cfw4ct | row | runner (`merge.mjs`) | RM | 2026-11 (-S → 11-19) | open | `landRunnerItem` is still at `merge.mjs:868` and lands through `createGitLand` (`:55`), not the supervision use case in `land.rs` | hexagon-violation (driver keeps its own landing path); doing it as written makes tier 7 call supervision (tier 8): upward-dependency | – | real-work M; re-scope so the dependency does not point up |
| p-mvmu43qscr | row | runner (`operation-choice.mjs`) | RN | 2026-11 (created 11-18) | open | `operation-choice.mjs:198` reads `result.json` with plain `readFileSync`, no size bound. That this is "the run scan" is unverified | – | – | real-work S |
| p-g7yn3j7q4x | row | domain-registry-loader + runner (`work-compat.mjs`) | DRL/RN | 2026-11 (-S → 11-09) | open | `domain-registry.mjs:272` `workerContractFor` has a test caller only. `work-compat.mjs:161` builds `.claude/skills/${skillName}` with no null guard | vendor path (`.claude/`) in core | owner decision | real-work S |
| p-pgmxt7n7hx | row | domain-registry-loader (`src/state/domain-registry.mjs`) | DRL | 2026-11 (created 11-17) | half-done | Unsure-domain verdict landed: `7282fa8b89`, `core/skills/fgos-clarifying/SKILL.md:80`. Still open: fixtures `synthetic`/`triage`/`fixture-marketing` (`:103-136`) vs `domains/` (council and marketing have no `registry.yaml` or `compiled.json`); `DEFAULT_DOMAIN='coding'` at `:28` | domain-leak | STR52 | real-work M (related p-bxahsop7em, reported in another tier) |
| STR52 | row | domain-components (`domains/marketing`) + DRL | DOM/marketing | 2026-07 (created 07-18) | open | No `domains/marketing/registry.yaml`. Only the fixture domain exists. Work-state spec `:1186` lists it as pending | – | ds-33pv4loun5 | real-work L |
| p-4vjneux6wv | row | distillery (code in `core/skills/distill/`, which no component owns) | DIST | 2026-11 (-S → 11-15) | open | `distill.mjs:288` checks only a url prefix; `:245` writes `url: ${url}` by string building. Last fix `c8325c2033` covers path escape, not newlines | model gap (owner retired, code live) | – | real-work S |
| p-xzc4voe4zh | row | runner (`test/runner/loop.test.mjs`; `test/` has no owner) | RN | 2026-11 (created 11-15) | open (timings unverified) | File still has 94 `test(` cases and has not been split | – | full-suite green | real-work M |
| p-aqrzttaszj | row | runner (same file) | RN | 2026-11 (created 11-29) | duplicate | Same file and same watchdog symptom | – | – | merge-into p-xzc4voe4zh |
| STR80 | row | enduser-docs-index | EDI | 2026-07 (created 07-22) | open | No `docs/{explanation,how-to,reference,tutorials}/index.md` on main | code is in `src/report` (tier 9) | – | real-work S (low) |
| STR81 | row | enduser-docs-index | EDI | 2026-07 (created 07-22) | open (unverified) | No source-link drift check found in `src/report/enduser-index*.mjs` | – | – | real-work S (low) |
| 261127-1003 | plan | work-state (`knowledge-registry.mjs`) | WS | 2026-11 | half-done | Phases 1, 2, 3, 4, 5 and 7 are `done` (`06c6024e56`, `f835f65466`). Phase 6 is `running` but parked (plan text says 0 retrospective items) | – | p-ixrbglli5o | real-work S (measure) |
| 261021-1513 | plan | runner (`prompt-templates`) + scripts | RN | 2026-10 | open (draft) | Phase 5 still needed: `worker-prompt-skill-pointer.txt:38` imports `./src/evolve/iron-law.mjs` in a template used in every project. The doc path at `:31` now exists | core template holds a forgent-repo-only path | waits on owner manifest gate | real-work M |
| 261113-0124 | plan | work-state | WS | 2026-11 | stale | The row says plan 261127-1003 replaces it; `825a848136` records the owner choice to leave it unchanged | – | – | drop (set superseded) |
| 261020-1757 | plan | runner tests | RN | 2026-10 | stale (`running`, last touched 11-21) | Most decision rows marked done (e.g. P3 runner `9128de017`). Branch `chore/test-governance-p2-p3` still exists | – | – | close-with-evidence, or re-scope into p-xzc4voe4zh |
| ds-5gvfie2lge | discussion | work-state | WS | 2026-08 | already-done-on-main | `6e9c771565` (08-05) added `edit --verify-from-children`. `command-registry.mjs:908`, `bin/fgos.mjs:669` | – | – | close |
| ds-ah5r4zn2ab | discussion | runner | RN | 2026-08 | already-done-on-main | `1b0aa43aff` (08-12), `loop.mjs:143` cites D6. Later changed by `05c63b2bef` | – | – | close |
| ds-izwfo6f267 | discussion | work-state | WS | 2026-08 | already-done-on-main | `8266e5910d` (08-05), `graph-metrics.mjs:560`. The discussion says it converged | – | – | close |
| ds-xjmfky7ich | discussion | work-state | WS | 2026-08 | already-done-on-main | `d75f1eb8ea` (08-10), `graph-harness.mjs:302` `mergeTree` | – | – | close |
| ds-gxwp2msl7g | discussion | work-state | WS | 2026-08 | half-done | Schema landed: `421766d92b`, `replay.mjs:173` `statusCategory`. The other tasks are unverified | – | – | re-triage, then close |
| ds-jy5wi6oh3s | discussion | work-state intake | WI | 2026-08 | stale | Cites `src/intake/decompose.mjs` and `src/state/workflow-stage-graphs.mjs`; neither is on main | – | – | drop, or re-open fresh |
| ds-pr6dpmhutx | discussion | runner (merge) | RM | 2026-08 | stale (whether it landed is unverified) | Cites `src/runner/main-checkout-lock.mjs`, which is not on main | – | – | re-triage |
| ds-qwsd77h3dx | discussion | runner / evolve (Iron Law gate) | RN | 2026-08 | open (converged, landing unverified) | No `ask`/`warn` mode found in `iron-law-gate.mjs` | – | – | re-triage → real-work M |
| ds-5i3t6na4ym | discussion | work-state (gate ask/answer) | WS | 2026-08 | open | Holds STR70a, STR71 and the distillate design | – | STR70a | keep; plan via STR70a |
| ds-33pv4loun5 | discussion | domain-components (marketing) | DOM/marketing | 2026-08 | open | Last edited in round 6 (08-16) | – | STR52 | merge-into STR52 |
| ds-2uvyt2sey5 | discussion | enduser-docs-authoring / work-state | EDI | 2026-08 | stale (untouched since 08-11 apart from the 11-21 migration commit) | Its round 8 withdrew an earlier conclusion | – | – | re-triage against plan 261127-1003 |
| delete-dead-node-execution-closure/p07r | branch | h-f34e0d170d89 + executor-model doc | RN | 2026-11 | already-done-on-main | `git cherry` shows 2 commits not picked, but `executor-model-vectors` has 0 hits under `docs/platform/runner/` on main, and `064280a0c1` landed the test half | – | – | drop branch |
| h2-step2-core-write-door/p01 | branch | work-state | WS | 2026-11 | already-done-on-main | Landed in a different form as `06c6024e56`; `knowledge-registry.mjs:240` `normalizeLocate(..., {grown})` | – | – | drop branch |
| h2-step2-core-write-door/p04 | branch | coding-domain | DOM/coding | 2026-11 | already-done-on-main | Same subject landed as `f835f65466` | – | – | drop branch |
| harden/t8-p05-source-doctrine | branch | coding-domain | DOM/coding | 2026-11 | already-done-on-main | Same subject landed as `adb9cc2041` | – | – | drop branch |
| shape/work-data-model | branch | runner decisions doc | RN | 2026-11 | already-done-on-main | `D-ADR0082` is at `docs/platform/runner/decisions/h-36d872fbb0e5.md:2032` | – | – | drop branch |
| DF1 | defect | runner | RN | unknown | open | `src/runner/loop.mjs:68` imports `../cli/exit-codes.mjs`, which is host-surface (tier 9) in the model. That file calls itself "a kernel leaf" (`exit-codes.mjs:2`) | upward-dependency (or a model mistake) | – | real-work S (move the file down a tier, or add a model exception) |
| DF2 | defect | runner template | RN | – | open | Same as plan 261021-1513 phase 5 | forgent-repo-only path in a core template | – | merge-into 261021-1513 |
| DF3 | defect | work-state | WS | unknown | open | `frontier.mjs:238` names `entropy.mjs`, which does not exist | – | – | real-work S |
| DF4 | defect | runner / DRL | RN | – | open | `work-compat.mjs:45` hard-codes `'fgos-coding-implement'`; `domain-registry.mjs:28` sets `DEFAULT_DOMAIN='coding'` | domain-leak | – | merge-into p-pgmxt7n7hx |
| DF5 | defect | h-2e032393add1 | RN | – | open | Open Gaps lists items that are already settled: `spec.md:29` ("no longer hardcoded", via `detectTrunk`) and a struck-through entry at `:54` | – | – | real-work S (doc) |
| DF6 | defect | distillery (model) | DIST | – | open | Status is `retired` and `paths: []`, but `src/state/porting.mjs`, `porting-store.mjs` and `core/skills/distill/` are live. `distillery/spec.md:153` points at the projection `.agents/skills/distill/...` instead of `core/` | model gap | p-4vjneux6wv | real-work S |

## Unmapped
These rows are not on tier 7, or I could not place them:
- **STR71** (quality of gate questions): only skill prose changes; no code target named. **STR73**: about `bee-*` skills that are not in this repo. **p-58f890f3**: skill text only.
- **Rows that belong to other tiers but were not in those scans:**
  - p-73d99989 and p-qkrdwo5xj6 change `src/runner/worktree.mjs`, which is a tier-2 exception. Tier 2 should re-check them.
  - p-51f4eb7e is `runner/contracts/routing-handoff.md`, owned by executor-model (tier 5).
  - p-764oahrzmy looks like the execution engine (tier 5); unverified.
  - p-bv4xcs2xdl, p-26c4a4fd, p-09351985, p-810b034e, p-xpc327btjz, STR38 and p-f75u7xnkp5 are tier 9.
- **p-uagjwlfowo** (a door for running the full suite): no owner found.
- **ds-4pnwlztwq7** (supervisor review, paused): tier 8.

## Model gaps
- **Files under these directories that no component's `paths` cover:**
  - `docs/platform/runner/{README.md, spec.md, architecture/*, decisions/*, operations/*}`.
  - `docs/platform/work-state/*` appears only as `source` of the two enduser-docs components, not under work-state.
  - `core/skills/distill/`, `docs/distillery/` and `scripts/build-domain-registry.mjs`.
- **domain-registry-loader:** `source: domains/` overlaps domain-components. Its real loader is `src/state/domain-registry.mjs` (inside work-state) plus `src/util/domain-dirs.mjs` (tier 0).
- **enduser-docs-authoring and -index:** they name `docs/platform/work-state/` as source, but the code is `src/report/enduser-index*.mjs` (tier 9).
- **group-thinking:** points at the projection `.agents/skills/…`; the source is `core/skills/fgos-group-thinking/`.
- **`src/report/knowledge-resolver.mjs`:** has a per-file `tier: 7` exception inside a tier-9 directory. `cleanup-harness.mjs:55` imports it.
- **`src/runner/`:** mixes tiers 0, 1, 2 and 5 through per-file exceptions. I found no upward imports from those lower-tier files.
- **Status vs spec:** every tier-7 spec says implementation is not certified while the model says `live`. distillery is `retired` with live code (DF6).

## Method notes
- 4 of the 11 open discussions say they have converged but are still `open`. All 11 were last touched by the 11-21 migration commit `a1022572a8`. "Done" for discussions rests on one commit and one file line each.
- The rows' `area` field was often wrong: p-ixrbglli5o says "documentation", p-a6yyrbo4ix says "state".
- Program board `261017-1313` is `running` and names runner files; it is a board, not a work plan, so I left it out.

## Not reached
- Full read of the 8 runner `h-*` specs beyond headings and Open Gaps.
- Every task row inside ds-2uvyt2sey5, ds-pr6dpmhutx and ds-gxwp2msl7g.
- Remote-only branches.
- The 185 no-path rows I judged off-tier by title and Done-when only. I grepped symbols for the tier-7 candidates, not for every row.

tier-7 scan: 51 items (25 rows / 4 plans / 11 discussions / 5 branches / 6 defects), 12 already done, 21 real work