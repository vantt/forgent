# Coach Learning Loop Report (2026-12-19)

- **Run ID:** `head-coach-forgent-261219-1810`
- **Role:** `head:coach-forgent`
- **Budget:** `coach.maxSignatures=3`, `coach.maxProposals=3`, `coach.maxTranscriptsPerRun=20` (`coach.yaml:12-18`)
- **Open owner questions at start:** 6 open (`q-rplvo2hfpn`, `q-6hnjp63h4s`, `q-afuhc4nckx`, `q-fhiabx3rlg`, `q-l45atkvat3`, `q-3l2mtvpik2` — asked by `head:supervisor-forgent` and shaping session `claude-olc4@fg-server`); none pending for coach.
- **Step 7 (Settle what was filed):**
  - Prior coach report (`plans/reports/coach-261218-1523-learning-loop-capacity-land-window.md`) Proposal 1 (`capacity-held`) opened backlog row `p-koquzbgoiq` (`fgos backlog show p-koquzbgoiq`: status `backlog`/`proposed`).
  - Executed `fgos friction resolve --class capacity-held --reason filed:p-koquzbgoiq --by coach --json`: count **20 -> 0** (`resolved: 20`).
  - Prior Proposals 2 & 3 (`q-5zwzenv25c`) were auto-cancelled at `2026-12-18T08:37:29Z` (`plan 261122-2110-coach-agent-and-observe-views is done`) before the owner saw them, so `land-checkpoint-unreadable` remains unfiled and is re-proposed below.
- **Outputs of this run:**
  - Proposal 1 (`land-checkpoint-unreadable`): batched owner question `q-k7ooonwdzc` (`--ref discussion:ds-abplbwphmm-coach-agent-and-observe-views#Q1`, avoiding `done`-plan auto-cancel).
  - Proposal 2 (`land-paths-empty`): `coordination-help` event `290f2b3fa0a20b5c`.
  - Proposal 3 (`unexplained-id`): `coordination-help` event `578ae8948c3fdbf2`.
  - Step 8: prior `coach-query-gap` (`rnd:5af65b64b714976301d6a5163a3f6a7a`) remains open and unfixed; no new query gap recorded twice.

## 1. Goal Compass & Landscape Summary

Goals come from `core/instructions/product-priority-order.md:21-27`, `core/instructions/mission-boundary.md:18-22`, `docs/platform/vision.md:53-56`, and `docs/platform/platform-foundations.md:45-57`:

1. **Ship Faster** (`core/instructions/product-priority-order.md:21`, `:27`; `docs/platform/vision.md:53`):
   - `fgos friction rank --json` (after resolving `capacity-held`): 521 unsettled records across 197 signatures. Outside legacy Aug–Sep 2026 signatures (`retrospective-door-docDeferral` [64], `retrospective-door-routing` [29], `verify-miss` [24]), already-done backlog rows (`land-gate-failed` [31, `p-ein2j3mkf7` done], `git-output-limit` [18, `p-w5meuxhkgy` done]), and open `proposed` backlog rows (`main-checkout-dirty-overlap` [13, `p-kz4ijtwdda` / `p-6gir6iutxi`], `untested-cli-version` [11, `p-7r4yxkqx3e`], `workflow-propose-output-truncated` [10, `p-a3pwwllx27`], `land-reverse-load-refused` [10, `p-s2isys3hlh` / `p-vu3bl6xbfu`], `merge-consent-missing` [7, `p-nbgjswut6j` / `p-ieorhtfdmv`]), the highest unfiled wait/retry signatures are **`land-checkpoint-unreadable`** (11) and **`land-paths-empty`** (9).
   - `token-waste.v1` (1,767 matched, 1,683 missing `ref:plan`): 241,394,534 wasted tokens across 84 failed/blocked/limited runs (`execution-failure`: 52 runs, 213,348,730 tokens; `blocked`: 20 runs, 28,045,804 tokens; `provider-limit`: 10; `policy-refusal`: 2).
   - `plan-no-progress`: 7 plans (`plans/261208-1813-release-land-no-false-fail`, `plans/261217-2011-macos-node-suite-portable`, `plans/261218-2326-fast-p-zbv4rdykvd`, `plans/261219-0124-macos-holder-lock-driver`, `plans/261219-0244-macos-event-store-writes`, `plans/261219-1050-fast-p-zzljnwthbk`, `plans/261219-1634-fast-p-7t2jdbzscj`).
2. **Release con người** (`core/instructions/product-priority-order.md:22`; `docs/platform/vision.md:54`):
   - `fgos questions --answered --json`: 29 answered questions (`28/29` matched recommended option; `q-lt67lzxqcw` was the sole non-recommended choice). Operational precedents: `stage=window` 4/4 `"Do not run it"` (`q-xj5pq3sjnl`, `q-4dinwx2io5`, `q-xaiaxdvrqb`, `q-znoa7x5seu`) and `stage=gate` 8/8 `"approve"` (`q-iitfsbttyl`, `q-ii7rebq2u2`, `q-s6stwhhw4v`, `q-q77h2ceqcj`, `q-56dmtaeaw6`, `q-kqmgzjgx5t`, `q-6m6zctrfl6`, `q-w2snn3cszz`; tracked by `p-nbgjswut6j` and `p-pvtvpzcj3t`).
   - `m2-owner-wait`: 303 question rows (896 matched); `m3-interventions` / `plan-owner-wait`: 88 plan rows (303 matched, 52 missing `ref:plan`).
   - `producer-silence.v1`: 17 layers active; `owner-communication` rose from 1 to 8 records (6 **`unexplained-id`**, 1 `misread-goal`, 1 prior); `fgos.observe.health` shows 6 subjects with `rejected > 0` (`pid-2050990`: 1, `pid-2878440`: 1, `pid-304442`: 1, `pid-3842518`: 1, `pid-398617`: 2, `pid-918911`: 1).
   - `coach-outcomes.v1`: 1 row (`q-5zwzenv25c`, count 1, asked `2026-12-18T08:26:39Z`, cancelled `2026-12-18T08:37:29Z`).
3. **DoD** (`core/instructions/product-priority-order.md:24`; `docs/platform/vision.md:55`):
   - `failure-rate-by-executor` (2,442 matched runs): `claude` (388 pass, 984 blocked, 39 execution-failure, 2 policy-refusal), `deepseek` (115 pass, 176 execution-failure, 155 provider-limit, 2 blocked, 1 policy-refusal), `gemini` (128 pass, 264 provider-limit, 29 execution-failure, 20 blocked, 2 findings, 1 policy-refusal), `glm` (3 pass, 36 execution-failure, 40 provider-limit), `openai` (32 pass, 8 blocked, 3 execution-failure), `xai` (9 pass, 3 execution-failure, 2 findings).
4. **Rule & Memory Curation** (`references/curation.md`):
   - `rule-evidence.v1`: 160 needles (71 nonzero: 35 memory, 36 rule; 89 zero). `fgos.observe.health` for `transcript-citations` reported `transcript-scan-cut: read 52438272 bytes, cap 52428800 (coach.transcriptScanMaxBytes); 1144829405 bytes in 63 transcripts not read, so a zero citation count may be a miss`. Per `references/curation.md:23-24`, zero counts are misses and **no rule or memory deletion is proposed**. Shortening the window to `--since 2026-12-18T12:00:00Z` produced 0 health errors, 35 nonzero rule needles, and 0 nonzero memory needles (125 zero needles in that 24h window).
   - Chosen needle text audit (for Problem 3 below): `owner-communication` — 8 transcripts total (`a888c131`, `65f5abb9`, `e34619d8`, `f3896cab`, `4205fa4e`, `d58156b8`, `831d8659`, `305ce4fa`), 8 read, 0 left (`coach.maxTranscriptsPerRun=20`). All 8 followed `owner-communication` (one turn in `f3896cab` listed bare `p-*` IDs without per-row glosses, while its 3 `unexplained-id` hook fires were keyword false positives); notes and `consolidated.md` stored under `.fgos/observe/private/coach/head-coach-forgent-261219-1810/`.

### Unmeasured / Error Views

- `m4-scope-fidelity` (`domains/coding/observe/definitions/m4-scope-fidelity.query.json`): **unmeasured** (`no-source: fgos.plan.scope.checked`).
- `m5-plan-defects` (`domains/coding/observe/definitions/m5-plan-defects.query.json`): **unmeasured** (`no-source: fgos.plan.defect.found`).
- `m6-detection-latency` (`domains/coding/observe/definitions/m6-detection-latency.query.json`): **unmeasured** (`kind-undeclared: fgos.plan.defect.detected`).
- `plan-land-time` (`domains/coding/observe/definitions/plan-land-time.query.json`): **unmeasured / query error** (`'attr:fgos.land.outcome' is not a declared attr or measure, a join measure or a record field`).
- `transcript-citations` (`fgos.observe.health`): **truncated** (`transcript-scan-cut`, 1,144,829,405 bytes in 63 transcripts unread).
- Empty views (0 rows, not `unmeasured`): `friction-returned.v1` (617 matched, all missing `fgos.friction.class`), `m7-first-pass` (3 matched, missing `ref:plan`), `m2-recheck-time` (1 matched, missing `ref:plan`).

---

## 2. Selected Problems (3 of 3) & Proposals (3 of 3)

### Problem 1: `land-checkpoint-unreadable` from bare directory path in planning skill

- **Signature:** `land-checkpoint-unreadable` (`count`: 11, `distinctRefs`: 14, `2026-12-12` to `2026-12-16`; weekly trend in `fix-effect.v1`: `2026-12-07`: 1, `2026-12-14`: 10)
- **Goal hurt:** **Ship Faster** — `core/instructions/product-priority-order.md:21`, `docs/platform/vision.md:53` (causes a 3–4 s refusal and retry cycle on new plan landings across planners and leads).
- **Diagnosis:**
  - `apps/fgos/src/wiring/backlog_checkpoint.rs:1629-1636` reads each named path with `std::fs::read_to_string`, refusing a bare directory with `land-checkpoint-unreadable` (`Is a directory (os error 21)`).
  - Both `domains/coding/skills/fgos-coding-planning/SKILL.md:162` (`fgos land --paths plans/<dir>`) and `core/instructions/head-first-step-planner.md:19` (`land via fgos land --paths`) still instruct or omit the `"plans/<dir>/**"` glob on `main`, because prior coach question `q-5zwzenv25c` was auto-cancelled 11 min after asking (`plan 261122-2110-coach-agent-and-observe-views is done`) before the owner saw it.
  - Every retry using `"plans/<dir>/**"` or explicit file paths succeeded. No backlog row exists for `land-checkpoint-unreadable`.
- **Proposal 1 (small skill/instruction text — batched owner question `q-k7ooonwdzc`):**
  - `Goal: Ship Faster — core/instructions/product-priority-order.md:21`
  - Proposed diff (new version; regenerate rendered skill copies via `npm run build:skills` on apply):

```diff
--- a/domains/coding/skills/fgos-coding-planning/SKILL.md
+++ b/domains/coding/skills/fgos-coding-planning/SKILL.md
@@ -159,7 +159,7 @@
    Write `host` (an Identity machine id) only when the discussion or the owner names the machine that must run the
    plan; otherwise leave it out, so any machine may claim it.
 3. Run `fgos coding plan check plans/<dir>` and fix every error.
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
 
-Read the discussion or the backlog row you are bound to, write plans/<dir>/plan.md and its phase files per the plan contract, run fgos coding plan check plans/<dir>, and land via fgos land --paths.
+Read the discussion or the backlog row you are bound to, write plans/<dir>/plan.md and its phase files per the plan contract, run fgos coding plan check plans/<dir>, and land via `fgos land --paths "plans/<dir>/**"`.
```

---

### Problem 2: `land-paths-empty` refuses no-op `fgos land --paths` calls after holding the merge slot

- **Signature:** `land-paths-empty` (`count`: 9, `distinctRefs`: 9, `2026-12-13` to `2026-12-18T04:38:33Z`; weekly trend in `fix-effect.v1`: `2026-12-07`: 1, `2026-12-14`: 8)
- **Goal hurt:** **Ship Faster** — `core/instructions/product-priority-order.md:21`, `docs/platform/vision.md:53` (wastes 4–30 s per call taking the merge slot and syncing trunk, only to fail and emit instability friction when the named paths already match `main`).
- **Diagnosis:**
  - Producers across the 9 records: `supervisor-forgent` (5), `land` (2), `secretary-miu` (1), `lead-forgent-261216-1419-land-n-f0961` (1); durations ranged from 3,786 ms to 29,940 ms.
  - In `packages/land/rust/src/land.rs:1886-2002`, `land_paths` acquires the target's merge slot (`take_slot`), runs `sync_target`, runs `preflight_commit`, and runs `scoped_commit`; only when `result.oid` is `None` (`land.rs:1997-2002`) does it return `Err(refuse("land-paths-empty", ...))` and emit an instability friction.
  - `apps/fgos/src/wiring/backlog_checkpoint.rs:910` already treats `land-paths-empty` as a clean no-op (`Err(why) if why.code == "land-paths-empty" => answer.paths.clear()`), whereas direct `fgos land --paths` callers receive an error and instability friction. No backlog row exists for `land-paths-empty`.
- **Proposal 2 (`coordination-help` event `290f2b3fa0a20b5c`):**
  - `Goal: Ship Faster — core/instructions/product-priority-order.md:21`
  - Raise `coordination-help` for the supervisor/secretary to file a backlog row: make `fgos land --paths` check/handle unchanged paths cleanly (returning a clean no-op outcome without error or instability friction, matching `apps/fgos/src/wiring/backlog_checkpoint.rs:910`, and avoiding holding the merge slot / syncing trunk when local working tree has no changes on `writes`, or settling `land-paths-empty` as an idempotent no-op in `packages/land/rust/src/land.rs:1886-2002`).

---

### Problem 3: `unexplained-id` (`owner-reaction-hook` + `owner-signals.v1.json`) produces high false-positive rate

- **Signature:** `unexplained-id` (`count`: 6, `distinctRefs`: 4, `2026-12-18T14:22` to `2026-12-19T02:16:29Z`; weekly trend in `fix-effect.v1`: `2026-12-14`: 6; `layer`: `owner-communication`, `producer`: `owner-reaction-hook`)
- **Goal hurt:** **Release con người** — `core/instructions/product-priority-order.md:22`, `docs/platform/vision.md:54`, `references/goal-compass.md:25` (noises the `owner-communication` signal stream with non-ID prompts and system notifications, hiding real unexplained-ID cases).
- **Diagnosis (checked all 6 records via `fgos friction show` without copying private text):**
  - `rnd:caa7e7ed` (`session:0bc12c27-d587-46ca-a393-d789f4852caf`): fired on a Claude Code `<task-notification>` XML block injected on `UserPromptSubmit`, not an owner prompt. `apps/fgos/src/wiring/owner_reaction_hook.rs:144-174` parses `prompt` without filtering `<task-notification>` blocks.
  - `rnd:b8aec76f` (`session:475236c9-eef5-4fb5-9c92-0ad0956d1c93`), `rnd:cae54447` (`session:f3896cab-ef05-4c85-b1dc-5e9622beb98d`), `rnd:68810364` (`session:96bc38ac-9459-480e-8317-32c670b677cf`), and `rnd:776dd413` (`session:f3896cab-ef05-4c85-b1dc-5e9622beb98d`): 4 of 5 remaining records are false positives matched by broad Vietnamese phrases in `packages/observe/contracts/owner-signals.v1.json:6` (`"là gì"`, `"cái nào"`, `"khoan"`) when the owner asked which list items remained, what follow-up items arose, what the session's task was, or paused to redirect a config design.
  - `rnd:f10e1dee` (`session:f3896cab-ef05-4c85-b1dc-5e9622beb98d`): matched `"ai"` when asking who started a lead (though the prior agent message also listed bare `p-*` IDs).
  - `packages/observe/contracts/owner-signals.v1.json:3` and `core/skills/_shared/owner-communication.md:196` explicitly mark these phrases provisional for the coach to refine from friction records. No backlog row exists for refining `owner_reaction_hook.rs` / `owner-signals.v1.json`.
- **Proposal 3 (`coordination-help` event `578ae8948c3fdbf2`):**
  - `Goal: Release con người — core/instructions/product-priority-order.md:22`
  - Raise `coordination-help` for the supervisor/secretary to file a backlog row (since `owner_reaction_hook.rs` embeds `owner-signals.v1.json` via `include_str!` at `apps/fgos/src/wiring/owner_reaction_hook.rs:21` and needs a Rust code/build change):
    1. In `apps/fgos/src/wiring/owner_reaction_hook.rs:144-174`, skip non-human injected prompts starting with `<task-notification>` (or XML system notifications).
    2. In `packages/observe/contracts/owner-signals.v1.json:6` (and matching table row `T3` in `core/skills/_shared/owner-communication.md:202`), replace bare `"là gì"`, `"ai"`, `"cái nào"`, `"khoan"` in `T3` (`unexplained-id`) with ID/name-specific ask-backs (e.g., `"id nào"`, `"mã nào"`, `"là id gì"`, `"row nào"`, `"tên viết tắt"`), and move `"khoan"` out of `T3` (it is a `T4` pull-back/pause, not an unexplained ID).

---

## 3. Other Notable Signals (Outside This Run's 3-Signature Budget)

- `stage=window` 4/4 `"Do not run it"` precedent & `lead-worktree-remove-not-granted` (4 records, last `2026-12-18T16:11:03Z`): prior Proposal 3 (`q-5zwzenv25c`) was auto-cancelled on `plan:261122-2110`; open backlog row `p-t6poctxken` (`proposed`, P2) already owns reconciling `core/skills/fgos-lead/SKILL.md:99` with `head-permissions.v1.json` (and fast-lane report-only plans not creating unused worktrees).
- `workflow-propose-output-truncated` (count 10, last `2026-12-19T10:04:53Z`): actively tracked by `p-a3pwwllx27` (`proposed`, P1); newest failure on `261219-0124-macos-holder-lock-driver` shifted from 1,024-char truncation (`host-output-unreadable`) to `reply-too-large` (225,464 bytes > 60,000-byte head reply cap for `fgos-process` verify-scope expansion).
- `stage=gate` 8/8 `"approve"` precedent: tracked by `p-nbgjswut6j` (`proposed`, P1) and `p-pvtvpzcj3t` (`proposed`, P1).
- Unsettled legacy records whose backlog rows are `done`: `land-gate-failed` (31, `p-ein2j3mkf7` done) and `git-output-limit` (18, `p-w5meuxhkgy` done).
- Question-ask schema note: `packages/questions/contracts/questions-input.v1.json:20` allows only `discussion:`, `plan:`, or `case:` refs (no `report:` ref), which caused prior coach question `q-5zwzenv25c` (referencing `plan:261122-2110-coach-agent-and-observe-views`) to be auto-cancelled by `fgos-supervisor` Step 2.
