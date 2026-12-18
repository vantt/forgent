# Coach Learning Loop Report (2026-12-18)

- **Run ID:** `head-coach-forgent-261218-1525`
- **Role:** `head:coach-forgent`
- **Budget:** `coach.maxSignatures=3`, `coach.maxProposals=3`, `coach.maxTranscriptsPerRun=20` (`coach.yaml:12-18`)
- **Open owner question at start:** `q-qmfoj45uwe` (`head:planner-p-fitrhijwu5`, `plan:261218-1502-review-findings-and-red-origin#phase-02`); none pending for coach.
- **Step 7 (Settle what was filed):** No prior coach report exists in `plans/reports/` (`coach-outcomes.v1` matched 0 rows), so 0 signatures were resolved as `filed:<row id>`. (Note: top recent signature `land-gate-failed` [31] already has open row `p-ein2j3mkf7` filed 2026-12-18 outside a prior coach report.)
- **Outputs of this run:**
  - Proposal 1 (`capacity-held`): raised `coordination-help` event `90ccd897cd56af08` (opened backlog row `p-koquzbgoiq`).
  - Proposals 2 & 3 (`land-checkpoint-unreadable`, `stage=window`/`lead-worktree-remove-not-granted`): batched owner question `q-5zwzenv25c` (later auto-cancelled by moot-question drain because `plan:261122-2110-coach-agent-and-observe-views` is `done`).
  - Step 8 (`coach-query-gap`): recorded `rnd:5af65b64b714976301d6a5163a3f6a7a`.
  - Landing status: initial ticket `c-5842-1797582340365` refused `main-checkout-dirty-overlap` on `.fgos/config.yaml`; re-landed after `.fgos/config.yaml` cleared on `main`.

## 1. Goal Compass & Landscape Summary

Goals come from `core/instructions/product-priority-order.md:21-27`, `core/instructions/mission-boundary.md:18-22`, `docs/platform/vision.md:53-56`, and `docs/platform/platform-foundations.md:45-57`:

1. **Ship Faster** (`core/instructions/product-priority-order.md:21`, `:27`; `docs/platform/vision.md:53`):
   - `fgos friction rank --json`: 493 unsettled friction records across 182 signatures. Outside pre-cutover legacy signatures (`retrospective-door-docDeferral` [64, last 2026-09-11], `retrospective-door-routing` [29, last 2026-09-11], `verify-miss` [24, last 2026-09-07]) and already-filed `land-gate-failed` ([31], `p-ein2j3mkf7`), the highest unsettled wait/retry frictions are `capacity-held` (19, last 2026-12-17), `git-output-limit` (18, last 2026-12-15; `p-w5meuxhkgy` done), `main-checkout-dirty-overlap` (11, last 2026-12-18; `p-kz4ijtwdda` proposed), `land-checkpoint-unreadable` (11, last 2026-12-16, unfiled), `untested-cli-version` (11, last 2026-12-16; `p-7r4yxkqx3e` proposed), `land-paths-empty` (9, last 2026-12-18, unfiled), and `land-reverse-load-refused` (9, last 2026-12-15; `p-s2isys3hlh` proposed).
   - `token-waste.v1` (1,841 matched records; 1,754 missing `ref:plan`): 254,650,219 wasted tokens across 87 failed/blocked/limited runs (`execution-failure`: 54 runs, 226,604,415 tokens; `blocked`: 21 runs, 28,045,804 tokens; `provider-limit`: 10; `policy-refusal`: 2).
   - `plan-no-progress`: 2 plans (`plans/261208-1813-release-land-no-false-fail` [2026-12-08], `plans/261217-2009-macos-event-store-native-file-identity` [2026-12-18, parked on `261217-2007` per supervisor wake report]).
2. **Release con người** (`core/instructions/product-priority-order.md:22`; `docs/platform/vision.md:54`):
   - `fgos questions --answered --json`: 23 answered questions; 22/23 answered with the recommended option (`q-lt67lzxqcw` was the sole non-recommended choice). Two operational classes recur with 100% identical owner answers:
     - `stage=window` (`May lead run: ...`): 4/4 answered `"Do not run it"` (`q-xj5pq3sjnl`, `q-4dinwx2io5`, `q-xaiaxdvrqb`, `q-znoa7x5seu`).
     - `stage=gate` (`Approve this merge step?`): 3/3 answered `"approve"` in <1 s (`q-iitfsbttyl`, `q-ii7rebq2u2`, `q-s6stwhhw4v`; now tracked by `p-nbgjswut6j` and `p-pvtvpzcj3t`).
   - `m2-owner-wait`: 289 matched question pairs; `m3-interventions` / `plan-owner-wait`: 83 plan rows (289 matched, 44 missing `ref:plan`).
   - `producer-silence.v1`: 17 layers active; `owner-communication` has 1 unsettled record (`2026-12-13`); `fgos.observe.health` shows 2 subjects with `rejected > 0` (`pid-304442`: 1, `pid-398617`: 2).
3. **DoD** (`core/instructions/product-priority-order.md:24`; `docs/platform/vision.md:55`):
   - `failure-rate-by-executor` (2,665 matched runs): `claude` (533 pass, 1,011 blocked, 57 execution-failure, 3 policy-refusal), `deepseek` (122 pass, 201 execution-failure, 158 provider-limit, 2 blocked, 1 policy-refusal), `gemini` (123 pass, 264 provider-limit, 29 execution-failure, 20 blocked, 2 findings, 1 policy-refusal).
4. **Rule & Memory Curation** (`references/curation.md`):
   - `rule-evidence.v1`: 160 needles (61 nonzero, 99 zero). `fgos.observe.health` for `transcript-citations` reported `transcript-scan-cut: read 52430870 bytes, cap 52428800 (coach.transcriptScanMaxBytes); 1130510468 bytes in 64 transcripts not read, so a zero citation count may be a miss`. Per `references/curation.md:23-24`, zero counts are misses and **no rule or memory deletion is proposed**. Shortening the window to `--since 2026-12-17T00:00:00Z` showed 25 nonzero rule needles and 135 zero needles (0 memory needles cited in that 1-day window).
   - Chosen needle text audit (for Problem 3 below): `ready-plan-runs-unattended` — 5 transcripts total (`65f5abb9`, `4205fa4e`, `d58156b8`, `831d8659`, `305ce4fa`), 5 read, 0 left (`coach.maxTranscriptsPerRun=20`). All 5 followed `ready-plan-runs-unattended.md:20`; notes and `consolidated.md` stored under `.fgos/observe/private/coach/head-coach-forgent-261218-1525/`.

### Unmeasured / Empty Views

- `m4-scope-fidelity` (`domains/coding/observe/definitions/m4-scope-fidelity.query.json`): **unmeasured** (`no-source: fgos.plan.scope.checked`).
- `m5-plan-defects` (`domains/coding/observe/definitions/m5-plan-defects.query.json`): **unmeasured** (`no-source: fgos.plan.defect.found`).
- `m6-detection-latency` (`domains/coding/observe/definitions/m6-detection-latency.query.json`): **unmeasured** (`kind-undeclared: fgos.plan.defect.detected`).
- `plan-land-time` (`domains/coding/observe/definitions/plan-land-time.query.json`): **unmeasured / query error** (`'attr:fgos.land.outcome' is not a declared attr or measure, a join measure or a record field`).
- `transcript-citations` (`fgos.observe.health`): **truncated** (`transcript-scan-cut`, 1,130,510,468 bytes in 64 transcripts unread).
- Empty views (0 rows, not `unmeasured`): `coach-outcomes.v1` (0 matched; first coach run), `friction-returned.v1` (617 matched, all missing `fgos.friction.class`), `m7-first-pass` (1 matched, missing `ref:plan`), `m2-recheck-time` (1 matched, missing `ref:plan`).

---

## 2. Selected Problems (3 of 3) & Proposals (3 of 3)

### Problem 1: `capacity-held` blocks `fgos land --paths` during low disk

- **Signature:** `capacity-held` (`count`: 19, `distinctRefs`: 19, `2026-12-13` to `2026-12-17`; weekly trend: `2026-12-07`: 2, `2026-12-14`: 17)
- **Goal hurt:** **Ship Faster** — `core/instructions/product-priority-order.md:21`, `docs/platform/vision.md:53` (blocks lands in 16–34 ms and stalls status/checkpoint/report propagation across plans).
- **Diagnosis:**
  - `apps/fgos/src/wiring/land.rs:250-257` and `packages/land/rust/src/land.rs:1170-1172` invoke `worker_start_hold(root)` (`supervisor.diskFreeFloorGb: 20` per `.fgos/config.yaml:448`; `supervisor.memoryFreeFloorMb: 1024`) before **every** land, including `fgos land --paths`.
  - In `fgos friction list`, at least 11 of the 19 `capacity-held` refusals were `(paths)` or `(status)` lands (producers `supervisor-forgent` [3], `land` [9], `lead-*` [6], `planner-*` [1]; latest `run:c-3396756-1797529594636` on `2026-12-17T17:46:35Z`). Transcript `65f5abb9:L8753-L8754` also shows `held-low-disk: 3 GiB free, floor 20 GiB` blocking land/status work.
  - Unlike branch lands (which create a candidate worktree and may run Cargo builds), `fgos land --paths` writes one direct commit on the target without creating a worktree (`packages/land/rust/src/land.rs:1838-1900`). Applying the 20 GiB worktree/build floor to `--paths` stalls plan status updates, checkpoints, and reports that help recover disk/state. No backlog row currently owns `capacity-held`.
- **Proposal 1 (`coordination-help`):**
  - `Goal: Ship Faster — core/instructions/product-priority-order.md:21`
  - Raise `coordination-help` for the supervisor/secretary to file a backlog row: separate `fgos land --paths` from candidate-creating branch lands in `apps/fgos/src/wiring/land.rs:250-257` and `packages/land/rust/src/land.rs:1170-1172` so `--paths` lands are exempt from `supervisor.diskFreeFloorGb` (or bounded by a minimal direct-commit floor), while branch lands keep the full disk/memory floor.

---

### Problem 2: `land-checkpoint-unreadable` from bare directory path in planning skill

- **Signature:** `land-checkpoint-unreadable` (`count`: 11, `distinctRefs`: 14, `2026-12-12` to `2026-12-16`; weekly trend: `2026-12-07`: 1, `2026-12-14`: 10)
- **Goal hurt:** **Ship Faster** — `core/instructions/product-priority-order.md:21`, `docs/platform/vision.md:53` (causes a 3–4 s refusal and retry cycle on new plan landings across planners and leads).
- **Diagnosis:**
  - `apps/fgos/src/wiring/backlog_checkpoint.rs:1629-1636` reads each named path with `std::fs::read_to_string`, refusing a bare directory with `land-checkpoint-unreadable` (`Is a directory (os error 21)`).
  - Five planner/lead friction records (`plan:261216-1503-rows-duplicate-threshold-measured-with-advice`, `plan:261216-1419-land-never-drops-conflicting-rust-edits`, `plan:261215-2006-plan-close-brings-source-rows-to-done`, `run:c-5672-1797306116339`, plus 6 land-side refusals) name the exact trigger: `domains/coding/skills/fgos-coding-planning/SKILL.md:162` literally instructs:
    `4. Land the plan directory with fgos land --paths plans/<dir> --message "...", with status: draft`
    and `core/instructions/head-first-step-planner.md:19` says `land via fgos land --paths` without showing the glob `plans/<dir>/**`.
  - Every retry using `plans/<dir>/**` or explicit file paths succeeded. No backlog row currently owns `land-checkpoint-unreadable`.
- **Proposal 2 (small skill/instruction text — batched owner question):**
  - `Goal: Ship Faster — core/instructions/product-priority-order.md:21`
  - Proposed diff (new version; regenerate rendered skill copies via `npm run build:skills` on apply):

```diff
--- a/domains/coding/skills/fgos-coding-planning/SKILL.md
+++ b/domains/coding/skills/fgos-coding-planning/SKILL.md
@@ -159,7 +159,7 @@
    Write `host` (an Identity machine id) only when the discussion or the owner names the machine that must run the
    plan; otherwise leave it out, so any machine may claim it.
 3. Run `node scripts/plan-contract-check.mjs --plan plans/<dir>` and fix every error.
-4. Land the plan directory with `fgos land --paths plans/<dir> --message "..."`, with `status: draft`, then set
+4. Land the plan directory with `fgos land --paths "plans/<dir>/**" --message "..."` (use `plans/<dir>/**` or explicit files, never a bare directory `plans/<dir>`), with `status: draft`, then set
    `status: ready` through the work-item door: `fgos backlog set plan:<dir> --status ready`. `ready` is a fact of the
    artifact, not a second land of `plan.md`; it is what wakes the supervisor, so it comes after the files are on
    `main`. The plan's frontmatter and the phase table are renders that the next `fgos backlog checkpoint` writes and lands.
```

```diff
--- a/core/instructions/head-first-step-planner.md
+++ b/core/instructions/head-first-step-planner.md
@@ -16,4 +16,4 @@
     - planner
 ---
 
-Read the discussion or the backlog row you are bound to, write plans/<dir>/plan.md and its phase files per the plan contract, run node scripts/plan-contract-check.mjs, and land via fgos land --paths.
+Read the discussion or the backlog row you are bound to, write plans/<dir>/plan.md and its phase files per the plan contract, run node scripts/plan-contract-check.mjs, and land via `fgos land --paths "plans/<dir>/**"`.
```

---

### Problem 3: `stage=window` repeated `"Do not run it"` precedent & `lead-worktree-remove-not-granted`

- **Signature / Precedent:**
  - `stage=window` answered questions (`fgos questions --answered --json`): 4/4 (`q-xj5pq3sjnl`, `q-4dinwx2io5`, `q-xaiaxdvrqb`, `q-znoa7x5seu`, `2026-11-30` to `2026-12-14`) answered `"Do not run it"` (100% recommended option) when leads asked to run `fgos supervisor queue` (2) or `fgos worktree remove` (2).
  - `lead-worktree-remove-not-granted` (`count`: 3, `distinctRefs`: 2, `2026-12-16` to `2026-12-18T05:26:48Z`; `kind`: `doc`/`missing`, `layer`: `skill`/`tool`).
- **Goal hurt:** **Release con người** (`core/instructions/product-priority-order.md:22`, `docs/platform/vision.md:54`) and **Ship Faster** (`core/instructions/product-priority-order.md:21`).
- **Diagnosis:**
  - `core/skills/fgos-lead/SKILL.md:99` still instructs leads: `remove its worktree at once (fgos worktree remove <path> --delivered-to <plan slug>/plan)`.
  - This directly contradicts `core/instructions/ready-plan-runs-unattended.md:20` ("At close the lead lists its superseded worktrees ...; the supervisor removes them through `fgos worktree remove --delivered-to <ref>`") and `packages/session-host/contracts/head-permissions.v1.json:47-67` (which has no `worktree remove` row for `lead`, so `permissions::decide` returns `ask`, opening one owner question per call as seen in `q-xaiaxdvrqb`, `q-znoa7x5seu`, and `plan:261217-2011-macos-node-suite-portable` today at `2026-12-18T05:26Z`).
  - All 5 transcripts citing `ready-plan-runs-unattended` (`65f5abb9`, `4205fa4e`, `d58156b8`, `831d8659`, `305ce4fa`) followed `ready-plan-runs-unattended.md:20` on the supervisor/operator side.
  - Meanwhile, open row `p-t6poctxken` (`status: proposed`, P2) already tracks the permission-table discrepancy (`head-permissions.v1.json:140` also restricts `supervisor` to `--delivered-to main`), so updating `fgos-lead/SKILL.md:99` now aligns the skill with `ready-plan-runs-unattended.md:20` and eliminates the `stage=window` owner interrupts immediately.
- **Proposal 3 (small skill/instruction text — same batched owner question):**
  - `Goal: Release con người — core/instructions/product-priority-order.md:22`
  - Proposed diff (new version; regenerate rendered skill copies via `npm run build:skills` on apply; also notes `head-permissions.v1.json` `deny` precedent for `lead` on `fgos supervisor queue` / `fgos worktree remove` when `p-t6poctxken` is executed if `lead` is not granted):

```diff
--- a/core/skills/fgos-lead/SKILL.md
+++ b/core/skills/fgos-lead/SKILL.md
@@ -95,8 +95,9 @@
 4. Review each result with a `code-reviewer` subagent on the phase's own diff (`git diff <plan slug>/plan...HEAD` of a
    parallel phase's branch, the phase's commit on the plan branch for a sequential one), with the phase file as the
    spec. Fix blocking findings through another unit (reusing the phase worktree). When a parallel phase passes the
    phase verification its domain doctrine names and its review, merge its branch into the plan branch (a unit in the
-   plan-branch worktree), remove its worktree at once (`fgos worktree remove <path> --delivered-to <plan slug>/plan`),
-   and push the plan branch. After a wave, the plan branch carries the integration verification of
+   plan-branch worktree) and push the plan branch. Do not call `fgos worktree remove` from a lead head (no lead grant
+   exists yet; calling it opens a `stage=window` owner question): raise `coordination-help` for the supervisor or leave
+   delivered worktrees to `fgos land` / close-time cleanup per `ready-plan-runs-unattended` (`p-t6poctxken`). After a wave, the plan branch carries the integration verification of
    `../_shared/plan-contract.md` section 4 on the combined tree.
 5. **Land point.** The plan branch lands on the target with `fgos land <plan slug>/plan`, after the pre-land
```

---

## 3. Other Notable Unfiled / Active Signals (Outside This Run's 3-Signature Budget)

- `land-paths-empty` (`count`: 9, last `2026-12-18T04:38:33Z`, 5 from `supervisor-forgent`, 0 backlog rows): `packages/land/rust/src/land.rs:1944-1949` refuses `land-paths-empty` after taking the merge slot and syncing target, whereas `apps/fgos/src/wiring/backlog_checkpoint.rs:908` already treats `land-paths-empty` as a clean no-op. Candidate for the next coach run if still active.
- `main-checkout-dirty-overlap` (`count`: 11, last `2026-12-18T07:14:52Z`): `p-kz4ijtwdda` (`proposed`, P2) covers early refusal; recent cases on `(paths)` / `fix/supervision-wake-start-race` indicate overlapping edits are still occurring at prepare time.
