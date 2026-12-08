---
contract: plan-v1
title: "Group 2 stability and CI rows: reconcile the backlog check, bound the pi and codex seat faults, close what is already done, measure council instability"
status: done
priority: P1
blockedBy: []
keepOpen:
  - p-xwlnza4fsz
footprint:
  - plans/261208-1153-p1-stability-and-ci-group2/**
  - docs/history/backlog-execution-reconciliation/RECONCILIATION.md
  - plans/backlog/p-*.md
  - docs/platform/agent-confinement/spec.md
  - core/config-standard/runner.yaml
  - packages/agent-protocol/rust/src/terminal/codex.rs
  - packages/agent-protocol/contracts/fixtures/terminal/codex/**
  - packages/agent-protocol/rust/tests/terminal_vectors.rs
  - docs/platform/agent-protocol/spec.md
  - packages/session-host/rust/src/rotation/decide.rs
  - packages/session-host/rust/src/rotation/measure.rs
  - apps/fgos/src/wiring/session_rotation_hook.rs
  - docs/platform/session-host/spec.md
  - test/repo/ci-workflow-advisory-legs.test.mjs
  - docs/platform/packaging-distribution/spec.md
  - core/observe/definitions/council-attempts-by-outcome.query.json
  - core/observe/definitions/council-retry-share.query.json
  - docs/platform/observe/spec.md
  - changelog.d/261208-1153-pi-output-bound.md
  - changelog.d/261208-1153-codex-start-banner.md
  - changelog.d/261208-1153-head-quota-stop.md
  - changelog.d/261208-1153-council-attempt-definitions.md
base: a15dbd862413176d5423c962344eaa7512f4d903
host: fg-server-sqs7es
source:
  - p-xwlnza4fsz
  - p-h4iivn52op
  - p-hmgeirtvfb
  - p-auypprszfz
  - p-jiiyn2oteu
  - p-24dxhwq7zr
  - plans/reports/handoff-261208-1148-throughput-planners.md
created: 2026-12-08
---

# Group 2 stability and CI rows

Answers the plannable P1 rows of throughput group 2, in the owner's rank order. Each row was first checked against
current main (read at `a15dbd8624`, 2026-12-08); two rows are already done in code and one is half done, so this plan
spends its work where the evidence says a gap remains. No land-door or gate-door file is written here (`land.rs`,
`wal.rs`, `.fgos/config.yaml`, `ci.yml` stay with the other plans).

## Evidence read at plan time

| Row | What main shows | Plan consequence |
|---|---|---|
| p-xwlnza4fsz | `node scripts/check-backlog-reconciliation.mjs` fails with 222 problems over 226 proposed rows, not 278: 207 rows have no section, 15 sections belong to rows that are now `done` (7) or `dropped` (8). The check runs only through `npm run check:before-merge`, not the land gate or CI, so it nags and does not block. Proposed rows arrive fast (61 created in December), so green holds only at land time. | Phases 1, 7-11, 12 |
| p-h4iivn52op | First defect (402 ends the walk) fixed and proven by plan 261201-1536 (closing report 2026-12-02, criterion 5 named debt). Remainder: bound pi's `max_tokens`. `pi --help` on v1.4.0 still shows no launch flag; the bound lives in the account's `models.json` (`maxTokens`, `modelOverrides`), which is the owner's file and absent from `~/.pi/accounts/openrouter`. | Phase 2: facts, then the documented per-account setting; no new mechanism |
| p-hmgeirtvfb | Codex profile `terminal/codex.rs` has `start_banners: &[]` while the door already exists and works (agy uses it: dismiss key before the brief). The `hooks need review` dialog, the other half of the 2026-11-17 hang class, is already a `setup_markers` entry. No fixture shows a codex update banner. `--timeout` exists on `fgos run`; no single-run stop verb exists (`fgos dispatch recover` is the nearest). | Phase 3: banner through the existing door; the stop verb is left as an idea |
| p-auypprszfz | Plan 261122-2307 (done) already rotates a head at `sessionRotation.quota` 0.9 with reason `weekly-quota-near-limit`, quarantines the account until `resetsAt`, and makes the head bind read the quarantine (`rotation/decide.rs`, `docs/platform/session-host/spec.md` Stop section). Both dependencies, p-kghvlvmj6s and p-hzzcgzhrv6, are done. The owner's `accounts.yaml` already has one `claude` pool of several accounts. Open: a quota stop that arrives before the head ever reads 0.9. | Phase 4: prove or close that one gap |
| p-jiiyn2oteu | Already built (plan 261204-2320, `be14cec3c3`): `.github/workflows/ci.yml` has `cross-os-macos` and `cross-os-windows`, `needs: [test, rust-workspace]`, `continue-on-error: true`, `if: ${{ !cancelled() }}`, rust-cache. Latest main run 47972350806: both legs ran after `test` and failed at `cargo test`; Linux jobs failed independently. No test pins the advisory property. | Phase 5: pin it with one test, record in the spec, close the row |
| p-24dxhwq7zr | Measurement landed (ops-metrics). `fgos metrics query --kind fgos.run.attempt` holds 100 attempts (97 `producer`, 2 `reviewer`, 1 `red-team`; outcomes include 13 `blocked`, 27 `execution-failure`), none since 2026-12-01, so council seats are barely represented. The codex hooks dialog cause is fixed (`setup_markers`). | Phase 6: named definitions plus a measured report; fix only what the numbers support |

## Outcome

- `node scripts/check-backlog-reconciliation.mjs` exits 0 on the integrated tree: every proposed row has a
  verdict section with the evidence the rule asks, closed rows carry none, and rows found already fixed are closed.
- The pi seat has a documented, checked way to bound `max_tokens` per account (or a launch flag when one exists).
- A codex seat whose pane shows the update banner dismisses it before the brief, proven by a recorded screen.
- A head quota stop that arrives before 0.9 is either shown handled or handled, with a fixture.
- The CI cross-OS legs are pinned as advisory by a test and described in the spec.
- Council instability has two named query definitions and a report with real counts, plus rows or fixes for the
  top causes.
- Rows p-h4iivn52op, p-hmgeirtvfb, p-auypprszfz, p-jiiyn2oteu and p-xwlnza4fsz are `done`; p-24dxhwq7zr is `done`
  only if its fixes land, otherwise narrowed to named rows.

## Acceptance criteria

1. [core] `node scripts/check-backlog-reconciliation.mjs` exits 0 on the integrated tree (phase 13 reruns it after
   merging main), and `node --test test/scripts/doc-health.test.mjs` still passes unchanged.
2. [core] Each of the 15 sections of closed rows is gone from `RECONCILIATION.md`, and no section was written
   without the evidence its verdict needs (`resolved`/`partial` cite a `tsk-*` id and `path:line`; `stale` cites a
   `path:line` or a sha); the rule text in `scripts/check-backlog-reconciliation.mjs` is not edited.
3. [core] `docs/platform/agent-confinement/spec.md` states the per-account `models.json` setting that bounds a pi
   seat's output tokens, with the pi version it was checked on, and `reports/pi-facts.md` shows the check; if pi
   has a launch flag by then, `core/config-standard/runner.yaml` passes it instead and no document is needed.
4. [core] `cargo test -p fgos-agent-protocol --test terminal_vectors` passes with a codex vector built from a real
   screen showing the update banner (recorded, not typed): the profile dismisses it before the brief.
5. [core] `reports/head-quota-facts.md` states, from `stop-trace.jsonl` and the hook code, whether a head can hit a
   quota stop below the 0.9 threshold; if it can, `cargo test -p fgos-session-host rotation` holds a fixture that
   rotates it and quarantines the account, if not the spec says why the existing path covers it.
6. [core] `node --test test/repo/ci-workflow-advisory-legs.test.mjs` passes and fails when a `cross-os` job loses
   `continue-on-error: true` or another job `needs` it.
7. [core] `fgos metrics query --def core/observe/definitions --json` runs the two council definitions, and
   `reports/council-instability.md` gives per-seat attempts, outcome classes and retry share from real records,
   or states `unmeasured` with the count and the missing field.
8. [debt-ok] The top causes the council report names are fixed at their source; any not fixed in this plan become
   rows opened by the secretary, listed in the closing report.
9. [debt-ok] Rows found `partial` without a `tsk-*` id are recorded as `open` with a first body line naming what is
   already fixed and the sha; the count is listed in the closing report.
10. [core] Rows p-h4iivn52op, p-hmgeirtvfb, p-auypprszfz, p-jiiyn2oteu and p-xwlnza4fsz carry `status: done` and a
    Notes line naming the proof, or a narrowed Why naming what stays open.

## Non-goals and dispositions of rows not planned here

| Row | Disposition | Reason |
|---|---|---|
| p-sejldapfcy | Not planned | Code is on main; it waits only for the owner's `land.gates` write (question q-u2iwvx2cct) |
| p-g3btj3bpqc | Not planned | Plan 261205-1709 phase 1 is running and holds it |
| p-vyzy7isj3z | Not planned | Build once needs a design and numbers; ds-e6j4mqobei is paused; runs after group 1 ranks 1-6 |
| p-i33nf2avje | Not planned | Gateway cluster: ds-64l3h22msc is not settled |
| p-r3qqbow2zp | Not planned | Merge queue is out of scope per the umbrella; plan 261207-1357 covers throughput |
| p-52uy2agwoq | Not planned | A standing order, not work |

Also left out: the Rust fixes that make the macOS and Windows legs compile (p-j3hk6ybfvs, p-255ethjzzt,
p-uaodratg6d; they touch `head_request.rs` and `wal.rs`, both in other plans' footprints); promoting a leg to
required (owner's pick, asked when a leg is green); a verb that stops one run (the row's fourth clause, see Ideas);
writing to `~/.pi/accounts/*` (the owner's files).

## Ideas for the owner (RUL104: listed, not planned)

1. **Reconciliation check stays red after any new row.** Problem: proposed rows arrive at roughly 10 a day and each
   needs a hand-made section, so green lasts until the next row; evidence: 61 December rows, 207 unreconciled today.
   Benefit of fixing: the check would stay meaningful. Options: reconcile at `fgos backlog add`, or accept a plan
   directory and `p-` id as the item reference (the check demands `tsk-*`, which modern work no longer mints). Owner
   chooses; this plan keeps the rule as it is.
2. **One verb to stop and settle a single run** (clause of p-hmgeirtvfb). Evidence: 2026-11-17 hang ended by SIGTERM
   then `fgos dispatch recover`. A new verb is a new surface; `recover` may already be enough with a flag.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| codex start banner entry | agent-protocol | existing `start_banners` door of the terminal profile; no new module |
| head quota-stop fixture (and fix if a gap shows) | session-rotation | existing `rotation/decide.rs` and Stop hook |
| two council query definitions | observe | named definitions under `core/observe/definitions`, existing door |
| pi `models.json` documentation | seat-binding | documents the account login directory contract; no code |
| advisory-legs test | workflow | repository test only, no runtime component |
| reconciliation sections and row closes | component-authority | no new thing: data in `RECONCILIATION.md`, the check is unchanged |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Measure the reconciliation set and drop closed rows' sections](phase-01-recon-measure-and-clean.md) | - | docs/history/backlog-execution-reconciliation/RECONCILIATION.md, plans/261208-1153-p1-stability-and-ci-group2/reports/recon-measure.md, plans/261208-1153-p1-stability-and-ci-group2/reports/recon-ids.txt | 1 | draft |
| 2 | [Bound the pi seat's output tokens](phase-02-pi-output-bound.md) | - | docs/platform/agent-confinement/spec.md, core/config-standard/runner.yaml, backlog/p-h4iivn52op-a-pi-seat-that-gets-http-402-ends-the-fallback-walk.md, changelog.d/261208-1153-pi-output-bound.md, plans/261208-1153-p1-stability-and-ci-group2/reports/pi-facts.md | 1 | draft |
| 3 | [Dismiss the codex update banner before the brief](phase-03-codex-start-banner.md) | - | packages/agent-protocol/rust/src/terminal/codex.rs, packages/agent-protocol/contracts/fixtures/terminal/codex/**, packages/agent-protocol/rust/tests/terminal_vectors.rs, docs/platform/agent-protocol/spec.md, backlog/p-hmgeirtvfb-a-codex-seat-hangs-when-its-pane-shows-a-codex.md, changelog.d/261208-1153-codex-start-banner.md, plans/261208-1153-p1-stability-and-ci-group2/reports/codex-banner-facts.md | 1 | draft |
| 4 | [Prove or close the head quota stop below the threshold](phase-04-head-quota-stop.md) | - | packages/session-host/rust/src/rotation/decide.rs, packages/session-host/rust/src/rotation/measure.rs, apps/fgos/src/wiring/session_rotation_hook.rs, docs/platform/session-host/spec.md, backlog/p-auypprszfz-a-head-that-hits-its-account-quota-rotates-onto-another-account.md, changelog.d/261208-1153-head-quota-stop.md, plans/261208-1153-p1-stability-and-ci-group2/reports/head-quota-facts.md | 1 | draft |
| 5 | [Pin the CI cross-OS legs as advisory](phase-05-ci-advisory-legs-proof.md) | - | test/repo/ci-workflow-advisory-legs.test.mjs, docs/platform/packaging-distribution/spec.md, backlog/p-jiiyn2oteu-ci-runs-macos-and-windows-as-a-separate-non-blocking-stage-after-linux-so-feature-lanes-keep-moving-on-linux-while-platform-compatibility-is-fixed-ci-priority-high-owner-2026-12-04.md | 1 | draft |
| 6 | [Measure council instability](phase-06-council-instability-measure.md) | - | core/observe/definitions/council-attempts-by-outcome.query.json, core/observe/definitions/council-retry-share.query.json, docs/platform/observe/spec.md, backlog/p-24dxhwq7zr-councils-cost-many-tokens-because-they-are.md, changelog.d/261208-1153-council-attempt-definitions.md, plans/261208-1153-p1-stability-and-ci-group2/reports/council-instability.md | 1 | draft |
| 7 | [Reconcile batch 1](phase-07-recon-batch.md) | 1 | plans/261208-1153-p1-stability-and-ci-group2/reports/recon-batch-1.md | 2 | draft |
| 8 | [Reconcile batch 2](phase-07-recon-batch.md) | 1 | plans/261208-1153-p1-stability-and-ci-group2/reports/recon-batch-2.md | 2 | draft |
| 9 | [Reconcile batch 3](phase-07-recon-batch.md) | 1 | plans/261208-1153-p1-stability-and-ci-group2/reports/recon-batch-3.md | 2 | draft |
| 10 | [Reconcile batch 4](phase-07-recon-batch.md) | 1 | plans/261208-1153-p1-stability-and-ci-group2/reports/recon-batch-4.md | 2 | draft |
| 11 | [Reconcile batch 5](phase-07-recon-batch.md) | 1 | plans/261208-1153-p1-stability-and-ci-group2/reports/recon-batch-5.md | 2 | draft |
| 12 | [Merge the fragments, close fixed rows, run the check](phase-12-recon-integrate.md) | 2, 3, 4, 5, 6, 7, 8, 9, 10, 11 | docs/history/backlog-execution-reconciliation/RECONCILIATION.md, plans/backlog/p-*.md | 3 | draft |
| 13 | [Integration: merged tree and full gate](phase-13-integration.md) | 12 | plans/261208-1153-p1-stability-and-ci-group2/reports/integration.md | 4 | draft |

Phases 7 to 11 share one phase file and differ only by batch number (the batch number is in the phase id minus 6).
Footprint disjointness inside each wave was checked by reading: wave 1 phases own disjoint paths (phase 1 owns the
reconciliation document, no other wave 1 phase does; the row files each own are explicit and distinct); wave 2 owns
five distinct report files; phase 12 is the only writer of the document and the row glob in wave 3. Phase 12 also
waits on the wave 1 phases so that rows they close are not reconciled twice. Run `fgos resource-check --plan` and
`--portfolio` before `ready`; their output replaces this reading.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| plan shape check | node scripts/plan-contract-check.mjs --plan plans/261208-1153-p1-stability-and-ci-group2 | lead |
| footprint referee for the plan | fgos resource-check --plan plans/261208-1153-p1-stability-and-ci-group2 | lead |
| footprint referee against other plans | fgos resource-check --portfolio --plan plans/261208-1153-p1-stability-and-ci-group2 | lead |
| live codex seat with the update banner present (phase 3, only if no recorded screen shows it) | fgos run "reply with the single word ok" --provider openai --timeout 5m --json | lead |
| list council attempts (phase 6) | fgos metrics query --def core/observe/definitions --json | lead |
| full gate on the integrated tree | fgos release check --worktree <integration worktree path> | lead |

The plan-contract-check row's argv does not start with `fgos`; if the validator rejects it, the lead runs the same
check as `npm run` through the repo scripts and the row is moved to a phase's own verify step. The live codex row and
the release check need `fgos can-i` answers at plan time (not run by this planner); a `deny` keeps the plan from
`ready`.

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Smallest parallel pieces (type 1): six independent wave 1 phases plus five wave 2 reconciliation batches, because
each owns disjoint files and none needs a staged release; the reverse path is a plain revert of the integration
branch, since no phase touches state outside the worktree.

## Owner questions

None. The per-row choices the evidence settles are made above; two ideas are listed for the owner and ask nothing yet.

## Risks and rollback

- Backlog grows while the plan runs, so the check can be red again at land. Phase 13 reruns it on a tree merged with
  fresh main and the lead reconciles stragglers inline before landing.
- Reconciling 207 rows by reading code can mislabel a row. A section's evidence is machine-checked only for shape;
  the batch reports carry the sha or `path:line` so a reviewer can spot-check; a wrong `open` costs nothing, a wrong
  close is reverted by the row file's one-line status.
- The pi and codex facts depend on installed CLI versions (pi 1.4.0, codex 0.161.0 on this machine, profile pinned
  0.166.0); phase reports record the version, and a vector built from a real screen is not retyped.
- Rollback: revert the integration branch; row status flips and report files revert with it. Nothing outside the
  worktree is written (`~/.pi` and `~/.fgos/private` are never touched).
