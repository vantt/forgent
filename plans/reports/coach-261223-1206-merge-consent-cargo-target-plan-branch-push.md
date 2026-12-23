# Coach run — 2026-12-23 12:06 (+07), fg-server2

Start ritual: two open owner questions were pending (`q-q2u77u7leb` and `q-fehn5s65kr`), neither from the coach, so no earlier question was resumed.

Three unfiled problems worked, three backlog rows opened and linked, three prior coach signatures settled, and zero owner questions asked this run.

## What this run read

- Goal compass and views — `core/skills/fgos-coach/references/goal-compass.md`, `views.md`, `curation.md` (read at run time alongside `.agents/skills/fgos-coach/SKILL.md`).
- Goal sources — `core/instructions/product-priority-order.md:21` (Ship Faster), `:22` (Release con người), `:24` (DoD), `core/instructions/definition-of-done.md`, `core/instructions/mission-boundary.md`, `docs/platform/vision.md`, `docs/platform/intent-preservation-ledger.md`, `docs/platform/platform-foundations.md`, and `fgos backlog query goals --json` (18 owner-ordered goals).
- Friction — `fgos friction rank --limit 300 --json` (273 unsettled classes before step 7), `fgos friction classes --json`, `fgos friction list --json` (1,410 total records across 281 classes), and `fgos friction show` for `session:571c7c75-5e21-45c0-8268-4286ac83c604`, `session:5fdf0f01-2505-42ba-b33a-fde40dc361b8`, `session:d19b3c1b-09ea-4702-bafd-19b65b445368`, `session:7e8ad62b-bf5d-4a89-b125-dd99e61658e1`, `session:19758387-976f-46d5-b9ac-38b5fc64c117`, and `session:65287fcf-77e3-4559-9461-6e8a1863cb79` (private text read for diagnosis only, never quoted here).
- Owner questions — `fgos questions --json` (2 open initially), `fgos questions --answered --json` (50 answered), `fgos questions show q-pxyjpyxwqy --json`, `fgos questions show q-3qc67rv74i --json`.
- Backlog and code — `plans/backlog.md`, `fgos backlog show` on prior coach rows (`p-gfclyktgb4`, `p-v3hn7ffvxg`, `p-aofy7g2yyx`, `p-msuve5yyy6`) and related rows (`p-5yh2vvo5r6`, `p-nbgjswut6j`, `p-orrtgr5733`, `p-3p4v2masrz`, `p-oklrfq6t22`, `p-khuepjz5uk`, `p-zxccxoyqpj`), `packages/session-host/contracts/head-permissions.v1.json`, `apps/fgos/src/wiring/questions_hook.rs`, `packages/questions/rust/src/usecase.rs`, `packages/execution/engine/src/confinement/policy/resolver.rs`, `apps/fgos/src/wiring/plan_branch_push.rs`, `packages/run-supervisor/rust/src/head_request.rs`, `apps/fgos/src/wiring/owner_reaction_hook.rs`, `packages/observe/contracts/owner-signals.v1.json`, `core/skills/fgos-lead/SKILL.md`, and `domains/coding/AGENTS.md`.
- Prior reports — `plans/reports/coach-261221-1835-dirty-overlap-approved-answer-read-gap.md`, `plans/reports/coach-261221-1455-question-loop-three-gaps.md`, and `plans/reports/supervisor-261221-1849-wake-coach-findings.md`.

## Views status: all `unmeasured`

`fgos metrics query --def core/coach/observe/definitions --json` (`views.md:4`) still cannot run from the coach persona: `packages/session-host/contracts/head-permissions.v1.json` has no `metrics query` rule on `head` or `coach`, so the call answered `{"ok":false,"code":"asked","detail":"q-elegycox75"}` (and a single-definition test on `friction-hot.v1.query.json` answered `{"ok":false,"code":"asked","detail":"q-ddovlqqy53"}`). Both accidental window questions were cancelled at once. Because `p-aofy7g2yyx` is still `proposed`, every view named in `goal-compass.md`, `views.md` (U1–U11), and `curation.md` (U13–U14) is `unmeasured` for this run:

- Coach definitions (`core/coach/observe/definitions/`): `friction-hot.v1`, `friction-cases.v1`, `friction-by-ref.v1`, `fix-effect.v1`, `friction-returned.v1`, `token-waste.v1`, `startup-tokens.v1`, `producer-silence.v1`, `coach-outcomes.v1`, `rule-evidence.v1` (plus `fgos.observe.health`) — all `unmeasured` (missing permission/socket route `p-aofy7g2yyx`).
- Reused domain and attention definitions (`goal-compass.md` and `views.md` U6–U9): `phase-time`, `plan-lead-time`, `plan-land-time`, `plan-no-progress`, `m2-worker-time`, `run-tokens`, `plan-tokens`, `m2-owner-wait`, `plan-owner-wait`, `m3-interventions`, `m7-first-pass`, `m5-plan-defects`, `m4-scope-fidelity`, `plan-failure-rate`, `failure-rate-by-{provider,model,account,executor}` — all `unmeasured` (same missing route `p-aofy7g2yyx`).

U13–U14 (rule and memory curation) could not run without `rule-evidence.v1` and `fgos.observe.health`. Ranking and diagnosis below come from `fgos friction rank`, `fgos friction list`, `fgos friction show`, `fgos questions`, and direct code inspection.

## How the three were picked

Rank = (goal hurt in `core/instructions/product-priority-order.md:21-24`), then unsettled count, excluding problems already owned by an open backlog row. `coach.maxSignatures` = 3.

| Choice | Signature(s) | Goal rank | Unsettled count | Why picked (not already filed) |
|---|---|---|---|---|
| Problem 1 | `merge-consent-missing` (10) + `askuserquestion-answer-not-recorded` (1) | 1 and 2 | 11 across 11 subjects | No row owns the silent `AskUserQuestion` `PostToolUse` hook drop (`questions_hook.rs:431-458`). |
| Problem 2 | `read-only-cargo-target` (3) + `cargo-target-read-only` (2) + `integration-test-target-layout` (1) | 1 and 3 | 6 across 4 runs (4 in last 12 h) | No row owns `seat_target_resource` omitting a writable target for `workspace: read-only` checker seats (`resolver.rs:525-533`). |
| Problem 3 | `plan-branch-push-resolves-main-checkout` (2) + `plan-branch-push-from-main-checkout` (1) | 1 | 3 across 3 plans today (2026-12-23) | No row owns `plan-branch-push` resolving `FGOS_HEAD_CWD` (main checkout) instead of the lead's plan worktree. |

---

## Problem 1 — `AskUserQuestion` `PostToolUse` hook fails silently, leaving merge consent open

**Signatures:** `merge-consent-missing` (10 unsettled, 10 distinct refs, `2026-12-16` → `2026-12-23T04:04:05Z`) and `askuserquestion-answer-not-recorded` (1 unsettled, `2026-12-22T15:53:00Z`).
**Goal:** Ship Faster — `core/instructions/product-priority-order.md:21` ("ít chờ đợi": 10 branch lands refused at `prepare`, including repeat attempts on `fix/propose-test-scan-expansion` and `fix/census-regen`), and Release con người — `core/instructions/product-priority-order.md:22` ("giải phóng con người": owner answered an `AskUserQuestion` prompt and had to re-answer at a terminal).

**Diagnosis.** In `session:65287fcf-77e3-4559-9461-6e8a1863cb79` (`q-pxyjpyxwqy`, `fix-green-trunk`, `2026-12-22T15:53:00Z`), the owner selected `approve` in `AskUserQuestion` with the `[q-pxyjpyxwqy]` marker, yet `fgos land fix/green-trunk` still refused `merge-consent-missing` and the `PostToolUse` hook printed no diagnostic. `q-pxyjpyxwqy` stayed `open` (asked `15:50:36Z`) until the owner ran `fgos questions answer` directly at `15:55:21Z`.

Reading `apps/fgos/src/wiring/questions_hook.rs:414-462` (`answer_tool_result`) shows two silent drop paths:
1. Lines `431-433` compare `payload.session.as_deref()` (Claude Code's raw `session_id`) against `fgos_identity::resolve::resolve_current().id.to_string()`, and return `Vec::new()` with zero output on mismatch. By contrast, `q-pxyjpyxwqy` records `asked.asker.sessionId` with a machine prefix (`fg-server2-jdp2bv/<uuid>`).
2. Lines `455-461` call `questions.answer_from_tool_result(&id, &selected, &caller.session_id).ok()`, discarding every refusal (`not-asker`, `question-unclear`, `question-not-open`, `event-store-lock-timeout` in `packages/questions/rust/src/usecase.rs:502-540`) without printing or recording why the answer was ignored.

Seven of the ten `merge-consent-missing` refusals also occurred on `fix/*` branches lacking a plan footprint, where `AskUserQuestion` or terminal answer is the only path after `land` mints the consent question.

**Proposal 1 — opened backlog row `p-cyozl74xji` (linked `--related p-nbgjswut6j`).**
`Goal: Ship Faster and Release con người — core/instructions/product-priority-order.md:21-22.`
Record `AskUserQuestion` `PostToolUse` answers across matching session formats (with or without machine prefix) and surface or record a clear diagnostic instead of dropping errors silently with `.ok()`. Near-row warning `p-7p7ocbfnpy` is distinct (pre-commit hook refusal vs `AskUserQuestion` `PostToolUse`).

---

## Problem 2 — Read-only checker seats fail `cargo test` on `.cargo-build-lock` (`os error 30`)

**Signatures:** `read-only-cargo-target` (3 unsettled, 11 refs, `2026-12-22T17:34Z` → `2026-12-23T03:39Z`), `cargo-target-read-only` (2 unsettled, 7 refs, `2026-12-16` → `2026-12-23T03:56Z`), and `integration-test-target-layout` (1 unsettled, `2026-12-23T03:56Z`). Four of the six records occurred in the last 12 hours across three plans (`261222-1831`, `261223-0017`, `261223-0703`).
**Goal:** Ship Faster — `core/instructions/product-priority-order.md:21` ("không đoán mò": checkers waste turns hitting read-only build failures) and DoD — `core/instructions/product-priority-order.md:24` ("reproducibly verifiable result": verification seats cannot compile or run Cargo tests against the branch changes).

**Diagnosis.** In `packages/execution/engine/src/confinement/policy/resolver.rs:520-564`, `seat_target_resource` creates and binds `.fgos/runtime/seat/cargo-target` `read-write` with `CARGO_TARGET_DIR` **only** when `writes` is true (`grant_of(&input.grants, "workspace")` is `"write"` or `"read-write"`, lines `525-527`). Checker seats (`reviewer`, `red-team`) hold `workspace: read-only`, so `seat_target_resource` returns `None`. When those seats run `cargo test` (or a Node test wrapper staging a Rust host), Cargo tries to open `debug/.cargo-build-lock` inside the read-only mounted target and fails immediately with `Read-only file system (os error 30)`. Checkers then fall back to replaying prebuilt test binaries (unable to test freshly edited code) or static code inspection without runtime proof.

**Proposal 2 — opened backlog row `p-p3k655czmx` (linked `--related p-3p4v2masrz`).**
`Goal: Ship Faster and DoD — core/instructions/product-priority-order.md:21,24.`
Give confined read-only verification seats a writable `CARGO_TARGET_DIR` / lock path isolated from the land target so `cargo test` can compile and run branch changes without `os error 30`. Near-rows `p-zxccxoyqpj` (merged into `p-2iiybjxz35`: mid-run release target trim) and `p-2otxfl4rm2` (unbounded outside Cargo calls) are distinct.

---

## Problem 3 — `fgos plan-branch-push` resolves `FGOS_HEAD_CWD` (main checkout) and refuses every confined lead

**Signatures:** `plan-branch-push-resolves-main-checkout` (2 unsettled, `2026-12-23T00:20Z` → `02:46Z`) and `plan-branch-push-from-main-checkout` (1 unsettled, `2026-12-23T04:56Z`), across three plans (`261222-1720`, `261223-0017`, `261223-0703`).
**Goal:** Ship Faster — `core/instructions/product-priority-order.md:21` ("giao nhanh hơn": leads follow doctrine and hit a guaranteed refusal, leaving plan branches unpushed on one machine).

**Diagnosis.** `core/skills/fgos-lead/SKILL.md:112` and `domains/coding/AGENTS.md:28` instruct every lead to push its rebased plan branch with `fgos plan-branch-push`, and `packages/session-host/contracts/head-permissions.v1.json:59` allows `plan-branch-push` on `lead`. However:
1. `packages/run-supervisor/rust/src/head_request.rs:5224` sets `FGOS_HEAD_CWD` (`HEAD_CWD_ENV`) to `&cfg.cwd`, which for a lead session is always the **main checkout** (`refs/heads/main`), not its linked plan worktree.
2. `apps/fgos/src/wiring/plan_branch_push.rs:54-73` (`project_push_request`) reads `HEAD_CWD_ENV` while explicitly rejecting any positional argument (`if !call.parsed().positional.is_empty()`), and `plan_branch` (`:77-99`) refuses `"refs/heads/main is not a plan branch: only <plan slug>/plan may be pushed"`.

As a result, `fgos plan-branch-push` cannot succeed from any confined lead session, even when run with shell `cwd` inside the plan worktree.

**Proposal 3 — opened backlog row `p-rpukmgbse6` (linked `--related p-oklrfq6t22`).**
`Goal: Ship Faster — core/instructions/product-priority-order.md:21.`
Allow a confined lead calling `fgos plan-branch-push` to push its own `<plan slug>/plan` branch (by resolving the lead's bound plan worktree or accepting a scoped plan worktree path checked against the lead's role), while still refusing non-plan branches. Near-row `p-oklrfq6t22` is the sister bug for `fgos coding test run` in a linked worktree.

---

## Read, and not worked (with the reason)

- **`verb-timeout` (22 unsettled, last `2026-12-23T04:10Z`)** — 12 recent supervisor failures are `fgos backlog checkpoint` (`p-b2gs5epuy2`), 7 earlier records are `fgos backlog add` (`p-s452niazmd`), and `workflow propose` is `p-nozjvg2be3`. All already filed (`proposed`).
- **`untested-cli-version` (15 unsettled, last `2026-12-23T01:44Z`)** — still breaking `session type` and `mailbox --wake` as Claude CLI updated from `2.1.340` to `2.1.355` and `2.1.356`; already filed as `p-7r4yxkqx3e` (`proposed` since `2026-12-10`).
- **`unexplained-id` (13 unsettled, `2026-12-22` → `2026-12-23T04:31Z`) and `misread-goal` (10 unsettled, last `2026-12-23T03:09Z`)** — `p-5yh2vvo5r6` (`proposed`) owns `owner-reaction-hook` false positives. Inspecting the 6 recent sessions showed: 2 real T3 ask-backs in `session:5fdf0f01` where a bare plan id was not explained (`owner-communication.md:51` already requires explaining ids on first mention); 2 `<pasted_content>` handoff prompts in `19758387` and `65287fcf` plus 1 `<task-notification>` in `7e8ad62b` falsely triggering `misread-goal`; and generic Vietnamese words (`là gì`, `ai`, `cái nào`, `không phải`) in normal prose/discussion questions (`571c7c75`, `d19b3c1b`). `p-5yh2vvo5r6` should include `<pasted_content>` and `T4` (`misread-goal`) false positives when worked; no duplicate row opened.
- **`reply-too-large` (11 unsettled, `2026-12-23`) and `session-list-reply-too-large` (7 unsettled, `2026-12-22`)** — 17 of 18 records are `fgos supervisor plans` and `fgos session list` over the 60,000-byte socket cap, already filed as `p-ygiuqi3y2e`, `p-3zmm5jihmg`, and `p-vagdbjhtcp`. The remaining 1 record (`2026-12-23T00:11Z`) is `fgos questions list --all --json` exceeding the 262,144-byte relay cap (also hit during this run: 679,257 bytes).
- **`fix-round-brief-without-finding-text` (2), `rework-findings-without-text` (1), `rework-brief-omits-findings` (1), `previous-round-findings-text-not-supplied` (1), `review-findings-not-delivered` (1)** — 6 records (`2026-12-22T17:28Z` → `2026-12-23T02:20Z`) of the same runner rework-brief bug, already filed today as `p-khuepjz5uk` (`proposed`).
- **`provider-quota-no-failover` (4 unsettled, 3 on `2026-12-23`)** — `"Codex error: The usage limit has been reached"` missed by quota matcher, already filed today as `p-imrvkggfje` (`proposed`).
- **`git-wal-unreadable` (4 unsettled, `2026-12-22`)** — NVMe device renumbering on reboot, already filed as `p-nbczrxpzlt` (`proposed`, plan `261223-0017` running).
- **`verify-miss` (25 unsettled, 24 from Aug–Sep + 1 on `2026-12-23T03:11Z`)** — `p-grjglnhv4p` (`proposed`).
- **`land-gate-failed` (31, last `2026-12-16`), `capacity-held` (10), `land-conflict-aborted` (9, last `2026-12-21`)** — deferred (records carry step+code+ms without path/space detail).

## Settled this run (step 7, before → after)

Settled all three signatures from `plans/reports/coach-261221-1835-dirty-overlap-approved-answer-read-gap.md` whose backlog rows exist (`fgos backlog show` confirmed):

| Signature | Row | Unsettled before | After | Records closed |
|---|---|---|---|---|
| `main-checkout-dirty-overlap` | `p-gfclyktgb4` | 26 | 0 | 26 |
| `question-origin-cannot-receive-writeback` | `p-v3hn7ffvxg` | 4 | 0 | 4 |
| `read-verb-filed-as-owner-question` | `p-aofy7g2yyx` | 4 | 0 | 4 |

Each ran `fgos friction resolve --class <signature> --reason filed:<row> --by coach`.

## Proposals, in one list

1. **Opened row `p-cyozl74xji`** (linked `--related p-nbgjswut6j`) — Problem 1 (`merge-consent-missing` + `askuserquestion-answer-not-recorded`): `AskUserQuestion` `PostToolUse` hook session matching and silent error drop. `Goal: Ship Faster and Release con người — core/instructions/product-priority-order.md:21-22.`
2. **Opened row `p-p3k655czmx`** (linked `--related p-3p4v2masrz`) — Problem 2 (`read-only-cargo-target` + `cargo-target-read-only` + `integration-test-target-layout`): writable `CARGO_TARGET_DIR` / lock path for confined read-only checker seats. `Goal: Ship Faster and DoD — core/instructions/product-priority-order.md:21,24.`
3. **Opened row `p-rpukmgbse6`** (linked `--related p-oklrfq6t22`) — Problem 3 (`plan-branch-push-resolves-main-checkout` + `plan-branch-push-from-main-checkout`): `fgos plan-branch-push` resolving `FGOS_HEAD_CWD` instead of the lead's plan worktree. `Goal: Ship Faster — core/instructions/product-priority-order.md:21.`

No owner question asked this run (`coach.maxProposals` = 3, all 3 spent on code backlog rows).

## Unresolved questions

- `q-q2u77u7leb` — close 3 workflow cases of plan `261222-1713` and allow supervisor to auto-close done plan cases (`boundary: grant`, not the coach's).
- `q-fehn5s65kr` — 8-turn budget for plan `261222-1720` (not the coach's).

## What the coach itself got wrong

No proposal was rejected (`misread-goal` not recorded). Calling `fgos metrics query --def core/coach/observe/definitions --json` and `friction-hot.v1.query.json` per `SKILL.md` step 2 created two accidental window questions (`q-elegycox75`, `q-ddovlqqy53`) because `p-aofy7g2yyx` is still `proposed`; both were cancelled immediately. No `coach-query-gap` was recorded because the views could not execute (`p-aofy7g2yyx`).
