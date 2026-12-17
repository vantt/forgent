# Work-item leftovers after HARDEN next round: reconciliation

Planner pass for umbrella row `p-3ulx4375vx`, 2026-12-16. Code facts are read on `f751cc10c4` (tip of
`plan/hnr-lp2`, HNR land point 2, which contains land point 1 and `origin/main` `e69ffc92a5`). `git log
f751cc10c4..plan/hnr-lp2` and `..origin/plan/hnr-lp2` are empty at the time of writing.

"LP1" = the commit is an ancestor of `origin/main` (land point 1, already on main). "LP2" = the commit is on
`plan/hnr-lp2` only and reaches main when land point 2 lands. Every LP2 disposition below holds only after LP2 is
on main; the backlog actions are applied after that land.

## Summary

| Row | State at end of HNR | Disposition |
|---|---|---|
| p-5ofiiuacok (Work verb use cases to Rust) | all five verbs deleted, not ported; `bin/fgos.mjs` deleted | close as done-by-HNR (verbs removed) |
| p-wqd7c2tfii (six gate-door adapter imports) | all six importers and the adapter deleted; no gate-door edge left | close as done-by-HNR |
| p-ldv3buicjb (Work's unrelated stores out of src/state) | every named store deleted or given an owner; `src/` deleted | close as done-by-HNR; one note residue taken by phase 3 |
| p-pdh4ucw27i (main traffic under 10% plans-only) | untouched by HNR; earliest date 2026-12-21 | keep, rewrite (report location, window, program split); phase 2 |
| p-razedv4um5 (query verbs over 100 ms) | untouched by HNR (query path is Rust; p18 is on main) | keep, rewrite the stale note; phase 1 |

## p-5ofiiuacok: extract the Work verb use cases (add, submit, cleanup, take, return)

**State at the end of HNR.** The row asked for use-case functions for five Node verbs so their CLI tests could
move down. HNR deleted the verbs instead of porting them (HNR decision 78, D-R2 in
`plans/261124-1026-harden-next-round/reports/phase-00-recount.md`):

| Verb | Deleted by | Land point |
|---|---|---|
| `take`, `return` (with `pick`, `unclaim`, the runner loop) | `6943966d04` refactor(runner): delete take, pick, return, unclaim and the fgos-runner loop (phase 5d) | LP1 |
| `add`, `submit` (with `discover`, `plan`) | `471aa547aa` refactor(intake): delete add, submit, discover and plan (phase 5g) | LP1 |
| `cleanup` (with `move`, `edit`, retrospective) | `0cc9002e66` refactor(work): delete move, edit, retrospective and cleanup with their gateway routes (phase 5h) | LP1 |
| `bin/fgos.mjs` itself | `84d165f7ae` refactor(distribution): delete the Node entry, move the dev host to manifest v2 (phase 5p) | LP2 |

The slow tests the row named, `test/cli/fgos-return.test.mjs` and `test/cli/fgos-claim.test.mjs`, were deleted in
`6943966d04` (LP1). At the tip, `packages/host-runtime/contracts/command-routes.json` has no `add`, `submit`,
`cleanup`, `take`, `return`, `claim` or `pick` key, and `grep -c '"legacy-cli"'` on it prints 0. The item-creation
job lives in `fgos backlog add` (work-item row) and the claim job in `fgos backlog claim`.

**Remaining scope.** None. Only `cleanup` was a candidate; its job (stage `cleanup` of a Work item) was retired with
the Work statuses (D20), not moved.

**Disposition.** Close as done-by-HNR. Backlog action (after LP2 is on main):
`fgos backlog set p-5ofiiuacok --status done --reason "Delivered by deletion in plan 261124-1026-harden-next-round: take/return 6943966d04 (5d), add/submit 471aa547aa (5g), cleanup 0cc9002e66 (5h), bin/fgos.mjs 84d165f7ae (5p). No verb left to port; the slow CLI tests went with the verbs."`
(If the door refuses `done` without a closing plan, use `--status withdrawn` with the same reason.)

## p-wqd7c2tfii: retire the six Work/Workflow imports of the human-gate door adapter

**State at the end of HNR.**

| File | Deleted by | Land point |
|---|---|---|
| `src/intake/discovery.mjs`, `src/intake/plan.mjs` | `471aa547aa` (5g) | LP1 |
| `src/verbs/state/read.mjs` | `ff458fddbb` refactor(work): delete the legacy read verbs and the view computations only they used (5i) | LP1 |
| `src/workflow/case-admission.mjs`, `src/workflow/case-verbs.mjs` | `8841d6acb0` feat(workflow): src/workflow deleted but the kernel trio (3j) | LP1 |
| `src/runner/iron-law-gate.mjs` | `4b667b497c` refactor(runner): delete approve, sync-root and merge (harden 5f) | LP2 |
| the adapter `src/native/human-gate-door.mjs` | `4b667b497c` (5f) | LP2 |

At the tip, `git ls-files 'src/*' 'bin/*'` prints nothing, `grep -rl human-gate-door` over `*.mjs`, `*.rs`, `*.yaml`
and `*.json` outside `plans/` finds nothing, and no file outside `plans/` cites `p-wqd7c2tfii`, so the authority
exceptions the gate plan added for it (`plans/261030-1029-harden-gate-door-two-levels/reports/closing-261215.md`,
item resolved by `781a4936f8`) are gone with their files. `fgos authority check --all` run in the worktree reports
21 violations, none of them a hexagon/order-downward edge into a gate door adapter (the only human-gate line is a
`consumer-without-edge` of the event-store payload contract, unrelated to this row).

**Remaining scope.** None.

**Disposition.** Close as done-by-HNR. Backlog action (after LP2 is on main):
`fgos backlog set p-wqd7c2tfii --status done --reason "All six importers and src/native/human-gate-door.mjs deleted by plan 261124-1026-harden-next-round: 471aa547aa, ff458fddbb, 8841d6acb0 (LP1), 4b667b497c (LP2). No exception cites the row; authority check --all has no edge to a gate door adapter."`

## p-ldv3buicjb: move Work's unrelated stores out of src/state

The row named five modules; the HNR outcome added four more jobs that lived in Work's files. Store by store:

| Store (old path) | End state | Commit, land point | Owner now (component-authority row) |
|---|---|---|---|
| knowledge registry `src/state/knowledge-registry.mjs` | ported to Rust, Node copy deleted | fold `e9e0648f2c` (5j, LP1), write verbs `00e0f0835d` (5k, LP1), Node delete `c59e306753` (5m, LP2) | `document-identity` (`packages/documentation/rust/src/knowledge/`); host wiring `apps/fgos/src/wiring/knowledge.rs` under `host-surface` |
| porting `src/state/porting.mjs`, `porting-store.mjs` | moved out of the platform into the distill skill | `e12649b6f1` (5c, LP1), owner decision 5c option D, 2026-12-15 | none by design: `core/skills/distill/scripts/porting.mjs` is skill code; `docs/platform/distillery/spec.md` keeps a pointer. No component row is the intended answer (mission boundary), not a gap |
| `src/state/graph-metrics.mjs` | deleted with the Work store core (only Work used it) | `c59e306753` (5m, LP2) | none needed: the job went with Work |
| `src/state/hot-lock.mjs` | Node writer deleted; reader and cleaner are Rust | Rust `203e44c263` (LP1), Node delete `c59e306753` (5m, LP2) | `holder-lock` (`packages/holder-lock/rust/src/hot_record.rs`) |
| decision-question check `src/state/decision-question.mjs` | Rust hook, Node copy deleted | Rust `febe22b011` (LP1), Node delete `5853beff05` (5l, LP2) | `questions` (`packages/questions/rust/src/free_text.rs`), hook wiring under `host-surface` |
| worker-slot ceiling `src/state/worker-slots.mjs` | retired; the worker seat pool replaced it | `05c63b2bef` (LP1, 2026-11-19) | the `lane` lock row of `packages/holder-lock/contracts/lock-registry.v1.json`, run-supervisor `lanes.rs` |
| main-checkout reset `src/runner/main-checkout-reset-guard.mjs` | Rust verb | `a3c9f91f9c` (LP1) | `git` / `host-surface` (`apps/fgos/src/wiring/main_checkout_reset.rs`) |
| the rest of `src/` | deleted | `f751cc10c4` (LP2): "delete the last src modules; every door row names an owner or lasting" | n/a |

The `work-item` row in `packages/component-authority/model/components.yaml` (at the tip) lists only
`packages/work-state/`, `packages/work-item/`, `docs/platform/work-state/` and one check script; its `owns` list holds
item identity, facts, the backlog door, claims, the checkpoint and a read-only observation source over the frozen
Work stream. No unrelated store is left under it, which is the row's done-when.

The umbrella's extra check ("knowledge-registry, porting and porting-store each have an owning component-authority
row"): knowledge-registry yes (`document-identity`); porting and porting-store no, by the owner's 5c decision that the
platform stops carrying porting.

**Residue (taken by phase 3).** `packages/holder-lock/contracts/lock-registry.v1.json` row `porting-events` still
carries the note `v1 source: src/state/porting-store.mjs`, while the `state` row's note was rewritten by 5m to say no
writer takes it and why the row stays. `docs/platform/holder-lock/spec.md` §15 already says both rows stay for records
an older release left behind. The `e12649b6f1` message names this as a follow-up ("the porting-events hot-lock
resource has no user any more"). The fix is one note string, aligned with the `state` row; the row, the contract
`hot-lock.v1.json` and `hot_record.rs` stay (an older release can still leave a `porting-events.hot` record).

**Outside the repo (not plan scope).** `docs/platform/distillery/spec.md` says the outside project forgent-workshop
imported `forgent/state/porting-store` and must switch to the skill script. That is a change in another repository;
if nobody holds it, the secretary may open a row there.

**Disposition.** Close as done-by-HNR once LP2 is on main (phase 3's note fix is residue, not the row's done-when).
Backlog action: `fgos backlog set p-ldv3buicjb --status done --reason "Every named store has an owner or was retired by plan 261124-1026-harden-next-round: knowledge e9e0648f2c/00e0f0835d (documentation), porting e12649b6f1 (distill skill, owner 5c option D), graph-metrics and hot-lock c59e306753 (holder-lock hot_record.rs), decision-question febe22b011/5853beff05 (questions), worker-slot 05c63b2bef, main-checkout reset a3c9f91f9c; src/ deleted f751cc10c4. Work-item row owns only the record."`

## p-pdh4ucw27i: measure main traffic after the work-item door

**State at the end of HNR.** HNR did not touch it; it depends on no code. The earliest date is 2026-12-21.

**What changed since the row was written.** The week after 2026-12-14 is dominated by two programs: HNR (LP1 landed
in that week, LP2 is about to) and the land redesign (`plans/261215-1220-land-trunk-transaction-only`, plus its
`hnr-verify` merges). Their commits are a one-off spike of code and plan files, so a ratio over all commits says
little about the steady state the work-item door was meant to change.

**Preliminary count (not the measure).** On `origin/main` at 2026-12-16 23:58, first-parent, 2026-12-14..now, 258
commits: HNR 60 (48 code, 12 plans-only), land redesign 16 (14 code, 2 plans-only), others 182 (115 code, 19 docs,
42 plans-only, 6 backlog-only). Plans-only share: 62/258 = 24% over all, 48/182 = 26% without the two programs. On
this trend the 10% target will not be met; phase 2 measures the real week and reports it either way.

**Remaining scope.** Phase 2: measure the week 2026-12-14 00:00 to 2026-12-21 00:00 (Asia/Saigon), classify by
path as ds-aj3jnoasai §3 row 19, attribute HNR and land-redesign commits, and report both ratios. The verdict uses the
ratio without the two programs.

**Disposition.** Keep; rewrite the done-when so this plan holds it. Backlog action (now or after land):
prose is not a door fact; edit the row file `plans/backlog/p-pdh4ucw27i-*.md` "Done when"
through the secretary's prose land to: "`plans/261216-2346-work-item-leftovers-after-harden/reports/main-traffic-week.md`
classifies `git log origin/main --first-parent --since=2026-12-14T00:00+07:00 --until=2026-12-21T00:00+07:00
--name-only` by path (ds-aj3jnoasai §3 row 19), separates HNR and land-redesign commits, and reports the plans-only
share with and without them; the target is below 10% without them.". The plan's frontmatter `source` already names the row, which is how a plan
cites a row (the `link` verb has no plan relation).

## p-razedv4um5: backlog query verbs over 100 ms

**State at the end of HNR.** Not touched by HNR: the query path was Rust before HNR
(`apps/fgos/src/wiring/backlog_door.rs` `Door::query` over `Door::view`, which folds `self.log.read_since(0)` each
call). The row's note "carries the unlanded branch domain-agnostic-item-component/p18 (7b3867e8ba)" is stale: `7b3867e8ba`
is an ancestor of `origin/main` (landed as `a509fc7c0a`, see
`plans/261125-2137-domain-agnostic-item-component/phase-18-query-read-path.md`), and it changed `show`, not `query`.
The last proper measure (`plans/261125-2137-domain-agnostic-item-component/reports/query-bench.md`, release
293fa5dac01b) is 106 to 114 ms medians; causes named there: a full fold of about 15 MB of events per run, a bwrap
probe per process (about 9 ms), and a bwrap wrapper around each of four Git children.

A spot run on 2026-12-16 23:5x with the activated release (`fgos 0.2.0`, main checkout) gave medians of about
130 to 140 ms, but the 5-minute load average was 63, so it is not a measure; `fgos --version` alone took 5 ms.

LP2 removes Node from the release but not from this path, so no improvement is expected from LP2 alone; phase 1
re-measures on the LP2 release before cutting.

**Remaining scope.** Phase 1: measure on the activated LP2 release, break one query's time down (process start,
sandbox probe, each Git child, read, fold, query, output), and cut only inside the existing path: no repeated probe
the existing config memo (`66524523b5`, `packages/git/rust/src/driver/config_memo.rs`) can serve, no Git child the
query does not need, no fold of events the work-item view does not read. A view snapshot or a change to how Git
children are confined would be a new mechanism or a trust-boundary change; phase 1 stops and asks before either.

**Disposition.** Keep; rewrite the note. Backlog action: in the row file's Notes, replace the p18 sentence with "p18
(7b3867e8ba) landed as a509fc7c0a and changed `show` only; held by plan 261216-2346-work-item-leftovers-after-harden
phase 1." (the plan's `source` names the row). The row stays open until
phase 1's live measure passes (its criterion is `[core][live-proof: fg-server2]`).

## Umbrella p-3ulx4375vx

Close when this plan is done (its done-when: every linked row delivered with evidence or recorded as named debt with
an owner). After LP2 lands, three of its five rows close on the evidence above; the other two are this plan's phases.

## Observations outside the rows (not plan scope; listed, not done)

1. `docs/reading-map.md` at the tip still names 31 `src/` or `bin/` paths that HNR deleted (for example line 207,
   `src/state/hot-lock.mjs`). It is HNR program-close residue (phase 5r) or a docs row, not a work-item leftover.
2. `packages/work-state/rust` (the `work-item` row) still reads the frozen Work event stream for the metrics and
   observation sources (`apps/fgos/src/wiring/metrics_sources.rs`, `WorkSource`). Retiring it is a feature removal
   (metrics over pre-HNR history) and needs an owner choice; see the plan's ideas section.
