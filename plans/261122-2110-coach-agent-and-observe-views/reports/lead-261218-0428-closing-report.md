# Closing report: coach head and observe views (phases 1-7)

Plan `plans/261122-2110-coach-agent-and-observe-views/`, branch `plan/coach-int`, rebased on `origin/main` at
`16483a629e` (already current; no conflict). Phase commits: `2dc32ee89e` p1, `f271452d2b` p2, `0c6b5d7167` p3,
`63547d9525` p4, `579a83d25b` p5, `c61e6ae447` p6; phase 7: `1455308374` (docs, skill, regenerated surfaces),
`655b82958b` (two gate fixes) and the commit carrying this report. Land and push are the owner's.

## Acceptance criteria

| # | Mark | Status | Evidence |
|---|---|---|---|
| 1 | core | met | `cargo test -p fgos-supervision --test all definitions`: 14 passed |
| 2 | core | met | `cargo test -p fgos-session-host --test permissions`: 24 passed |
| 3 | core | met | `cargo test -p fgos-observe --test all coach_views`: 2 passed (every view on name, version and rows; every reused definition answers or names `unmeasured`) |
| 4 | core | met | `cargo test -p fgos-observe --lib private_detail`: 3 passed (after the ignore file moved to the Durable File door) |
| 5 | core | met | `cargo test -p fgos --test all owner_reaction_hook`: 3 passed |
| 6 | core | met | `cargo test -p fgos-observe --test all transcript_citations`: 5 passed |
| 7 | core, live-proof: lead | follow-up | see Live-proof below; not run (no live coach run against the real project) |
| 8 | debt-ok | debt | text curation not built; see Debt below |
| 9 | core | met on merge evidence; release check is the lead's | `changelog.d/261218-0100-coach-and-private-detail.md` names the coach and trigger, the `coach.*` keys, `--private-detail` and the store, the owner-reaction hook. `fgos coding verify --base origin/main` (second run, after the two gate fixes): authority, fmt and citations pass; tests red only on trunk red and environment, see Checks `fgos release check --worktree` is the lead's host step, not run here |

## Checks

- Crate suites (`cargo test -p <crate>`, all targets): fgos-observe 208, fgos-supervision 315, fgos-config 124,
  fgos-session-host 147, fgos-distribution 367, fgos 1275 (incl. `--test all`, `supervision_verbs` 52, bin unit
  tests 750); 0 failed.
- `cargo fmt --all --check` clean before each commit; `cargo clippy -D warnings` on the six touched crates clean.
- `npm run build:skills`: surfaces, AGENTS.md and `rules.json` committed; a second run leaves no drift.
- Mutation census regenerated (`node scripts/git-one-door-scan.mjs --root . --write-census`): 0 undeclared sites.
- `fgos coding authority check --diff origin/main`: 0 new violations.
- `node scripts/check-decision-citation-drift.mjs`: no new findings (76 baselined).
- `fgos coding plan check plans/261122-2110-coach-agent-and-observe-views`: ok.
- `fgos coding verify --base origin/main`, run 1: two real reds, both fixed in `655b82958b` (the fsync door row of
  `test/architecture.test.mjs`; the missing authority row for `owner-signals.v1.json`). Run 2: Node 978 of 981
  passed plus 2 red files; Rust 3630 passed, 1 red. Each red rerun alone:
  - `test/cli/fgos-workflow-propose.test.mjs` (2 cases): red alone too. Trunk red, not this plan: the fixture plan
    has no `status` and the plan-contract check at takeover from `16483a629e` (osp phase 13, on `origin/main`)
    refuses it `plan-contract-broken`; this branch touches no workflow, coding or test-helper path.
  - `fgos-git --test publication historical_ledger_over_admission_bound...`: `No space left on device` (/tmp
    inodes); passes with `TMPDIR=/var/tmp/coachint`.
  - Run 1 also: `execution-outcome-exit-codes` (a dev-host addon digest race) and `e2e-consumer-noncoding`; both pass
    alone.
- `cargo test --workspace --no-fail-fast` (TMPDIR=/var/tmp/coachint, so the crates after the cargo stop also ran):
  250 suites, 6398 passed, 1 failed (`wiring::mailbox_body` load flake; passes alone, 5 of 5).

## What phase 7 changed

- `core/skills/fgos-coach/SKILL.md`: step 2 runs the views of `references/views.md` (all at once with
  `--def core/coach/observe/definitions`) and follows `references/curation.md`, replacing phase 2's
  `friction rank` fallback. The `coach-query-gap` friction takes layer `tool`: the published layer list
  (`packages/observe/rust/friction-kinds.json`) has no `observe`, and phase 4 already recorded its gap under `tool`;
  phase files 2 and 4 say the same now.
- Friction duty text (`core/skills/_shared/friction-capture.md`, `core/instructions/record-friction-and-metrics.md`):
  a project may track friction records in git; private text goes with `--private-detail`.
- `packages/observe/contracts/observe.friction.v1.json` `$comment` names `fgos.friction.detail_ref`.
- Settled facts: Observe spec (private store, `--private-detail`, `fgos.friction.unsettled`,
  `fgos.transcript.citation`, the coach views directory and version-in-name rule, a decision line for
  `ds-abplbwphmm`); Supervision spec §5 "Coach due"; Session Host coach persona; `core/watcher/README.md` coach-due
  rows; reading map entry.
- Gate fixes found by `fgos coding verify`: the private store's `.gitignore` was fsynced outside the fsync door
  (architecture door test); it is now `fgos_durable_file::install_once`. The phase 6 contract
  `packages/observe/contracts/owner-signals.v1.json` had no authority model row; declared (provider `observe`,
  consumer `host-surface`) and the views re-rendered.

## Deviations

- Files written outside phase 7's footprint, each a loose end the earlier phases left: `core/watcher/README.md`,
  `packages/observe/contracts/observe.friction.v1.json`, `packages/observe/rust/src/private_detail.rs`,
  `packages/component-authority/model/contracts.yaml`, `docs/platform/architecture-map.md` (rendered),
  `packages/git/contracts/mutation-census.v1.json` (regenerated), `AGENTS.md` and
  `.fgos/instructions/effective/rules.json` (regenerated from the instruction unit), and phase files 2 and 4 (layer
  name).
- Phase 7 step 3 (live curation case in `test/live/coach-run.live.mjs`) not added: Q1 took its default.
- Phase 2 step 2 (sandbox probe) was not run in phase 2 and is not run here; folded into the live-proof follow-up.

## Live-proof follow-up (one item)

Criterion 7 is marked `[core][live-proof: lead]` in `plan.md`, so its owner is the lead, not the supervisor. The one
follow-up: after the release carrying this plan is activated, the supervisor runs the host steps of the plan's
Unattended run (`fgos session start coach --name probe`, then stop; then `fgos session start coach --name
live-proof`) and the lead runs `node --test test/live/coach-run.live.mjs` once (`FGOS_LIVE_COACH=1`). It covers
phase 2's skipped sandbox probe (can a confined coach run `metrics query --def`, `friction rank`,
`questions --answered`?) and criterion 7. Not run here because a coach's `on_wake` lands its report on the real
main. Backlog row to be opened by the secretary.

## Debt

- Criterion 8 (`[debt-ok]`), text curation of transcripts and memory: owner question Q1 is unanswered, default B
  applied. Built: the count part (citation source, `rule-evidence.v1`, `curation.md`). Missing: per-transcript
  analysis, the consolidating pass and the proposed memory version; `coach.maxTranscriptsPerRun` is registered but
  unread. Unlocks with Q1 answered A (a read grant for the `coach` persona). Detail:
  `reports/debt-261218-0409-text-curation.md`. Backlog row to be opened by the secretary.
- Beyond-the-rule items still carry no minted `q-` ids (plan's Unattended run table); needed before `ready`.

## Notes for the owner

- Backlog row `p-kmavlfevvu` reads `done` although nothing of the coach was built before this plan; the owner fixes
  the row status.
- Trunk red seen, not caused here: `test/cli/fgos-workflow-propose.test.mjs` (2 cases) after `16483a629e`. Not
  raised from this session (no writes to the project's event store were in scope); the lead raises it with
  `fgos supervisor raise --kind coordination-help --reason "trunk red: fgos-workflow-propose"`.
