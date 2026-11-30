---
id: ds-mqxkeqf44j
title: "Stabilize fgOS step by step, from the lowest layer up"
status: open
source:
  - p-srf5nqbodo
created: 2026-11-30
domain: coding
---

discussion: open

## Request from the owner (2026-11-30, in the secretary's chat)

Too many plans run in parallel and none finishes, because the infrastructure and the working mechanisms under them keep blocking; more lanes make it slower. The owner wants fgOS to be stabilized in steps: finish what is under, make it stable, then go up, so that no work is "all started and none done". Running plans are the supervisor's job (see plans/standing-orders.md). This discussion decides how to proceed in steps.

The owner asks for someone to run a series of small agents that scan the systems (component, layering) from the lowest layer up, identify the backlog that has piled up, and settle each item fully.

## What to settle

1. The order of the layers and components, lowest first, taken from the component-authority model (layerings, stack), not from age.
2. For each layer: the small read-only scans (one agent per layer or component), what each must report (open backlog rows, discussions, plans, defects, half-done work, with evidence), and the stop rule.
3. For each layer: what "stable and done" means in checkable terms, and what must close before the next layer starts.
4. How November work is treated first (standing order of 2026-11-30 10:05).
5. Hand-off: an ordered list for the supervisor. This discussion opens no plan.

## Constraints

- Read-only scans only; no code, plan or backlog edits by the scanners.
- No new plan is opened while this runs (standing order 11:20).
- One owner question at a time in the five-part form, batched; the owner has asked to discuss this step by step with the secretary.

## 1. Trạng thái hiện tại

Round 2 (2026-11-30). The owner widened the scope: this discussion decides the **method** too, not only the order, because a bottom-up program of this size already ran once (HARDEN, `261021-1118`, done 2026-11-18) and fgOS is still not stable. Open question from the owner: should component-authority be finished first, as the gatekeeper that decides architecture quality for everything else (§3 R10)?

Round 1 findings still stand: backlog `area` is free text (R3); `created` hides the origin month of 264 migrated rows (R5). Formal owner question **q-z5ma4qyytm (R6)** is still open. Out of scope by owner clarification relayed 2026-11-30: component-authority for other projects (p-2lb5zjj7wq, p-glsrogszi7).

Round 3: tier-0 pilot scan done (`scan-tier-0.md`): 40 items (26 backlog rows, 4 plans, 2 discussions, 5 branches, 3 defects); 12 already done or stale (close with evidence), 23 real work, mostly size S. It also showed the method must change before tiers 1-9 (R11): fix the model's path coverage first, map by the paths a row's Done-when changes, take origin month from `docs/backlog.md`, use `git cherry` for branches. `fgos run` is not in the shaper's grant (R7), so tiers 1-9 run through the supervisor or as shaper scouting one tier at a time.

Being discussed now with the owner: R9 (why HARDEN did not stabilize), R10 (how much component-authority gates), R11 (method fixes), R12 (scan along all four layerings), R13 (who controls scan correctness; council or not). Round 6: owner agreed → D1-D3. Batch 1 done (R14). Batch 2: tier 4 (`scan-tier-4.md`, 41 items, 12 done) and tier 6 (`scan-tier-6.md`, 27 items, 6 done) done; tier 5 done on retry (`scan-tier-5.md`, 76 items, 7 done; domain leak `packages/execution/engine/src/assignment/builder.rs:204` defaults domain to "coding"). Batch 3 (tiers 7-9) running, reading from main. **This worktree is 62 commits behind main**: on main 0840 and 0833 are `done`; 1003, 0719, 0940 running; 261127-1247 draft. Tiers 0-4 and 6 were read partly from the worktree, so their statuses may lag main by a few hours; scanners now forbidden to call fgos verbs (one stray owner question q-7hsujoydpn was filed and cancelled).

## 2. Mục tiêu & đề bài

fgOS has 12 plans marked `running`, 30 `draft`, 3 `ready`, 409 proposed backlog rows and 48 open discussions (counts from `plans/` on 2026-11-30). Work stalls because higher components are built while the components under them (lock, git, write doors, event store, run supervisor) still break, so every lane waits on the same infrastructure. The owner wants a bottom-up pass: a series of small read-only agents, one per tier of the component-authority model from tier 0 up, each listing everything still open or half-done on its tier with evidence and a proposed disposition (close as already done, drop, merge into another item, or real work). The supervisor then works the list tier by tier: a tier is closed, by checkable criteria, before work on the tier above it starts, November items first within a tier. This discussion produces the method and the hand-off list; it opens no plan and changes no code.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence / note |
|---|---|---|---|
| R1 | Order of components | Clear (proposal) | `components.yaml` gives every one of the 77 components a `tier` 0-9; `layers.yaml` `tierNames`: 0 process facts/native door/shared leaves, 1 holder-lock/identity/convention/config, 2 git/terminal/worktree paths, 3 agent protocol/observe/event store, 4 run supervisor, 5 execution, 6 workflow, 7 work lifecycle, 8 skill/domain, 9 host and surface. Tier, not `layer` (entry/use-case/infra/domain/kernel), is the stack order: `layer` is a role, several tiers share one. |
| R2 | Scan granularity | Proposal | One read-only scan per tier (10 scans; tier 7 has 14 components and tier 9 has 13, so those two may split in two). Per-component would be 77 agents, mostly empty. |
| R3 | Mapping an item to a tier | Proposal | Backlog `area` is free text (`general` 136, `platform-foundations` 55, `supervisor` vs `supervision`, `tests`/`testing`/`test`). The scanner maps by the source paths an item cites, through `components.yaml` `paths`, and `fgos authority locate "<title>"` when no path is cited. An item touching several tiers belongs to the lowest. Items it cannot map go to an "unmapped" list, never guessed. |
| R4 | What a scan reports | Proposal | See §6 report shape. |
| R5 | "November first" when `created` is the migration day | Proposal, corrected by pilot | 264 proposed rows say "Migrated from the legacy backlog"; 129 proposed rows carry `created: 2026-11-21`, the day of commit "move backlog and discussions under plans/". The scanner takes the origin month from the first appearance of the row's title in the legacy `plans/backlog.md` / `backlog.md` history (`git log -S`), and reports `origin: unknown` when it cannot. Reversal trigger: if the scans show the legacy history is unreadable for most rows, treat migrated rows as pre-November. **Pilot correction:** the legacy file is `docs/backlog.md` (created 2026-07-14); `plans/backlog.md` only exists from 2026-11-21. With `docs/backlog.md` the lookup gave a real date for 22 of 22 tier-0 rows; prefer a date written in the row text when `-S` can match two rows. |
| R6 | Relation to the 11:20 order of five plans | **Open — owner question (q-z5ma4qyytm)** | 11:20 order: 0840 first with 1003 beside it, then 0833, 0719, 0940. They do not follow tier order: `write-door` is tier 9 in `components.yaml`, yet 0840 is first because every head waits on it (8 of 12 supervisor asks on 2026-11-30). A strict tier order would put it last. The question is whether bottom-up may reorder them. |
| R7 | Who runs the scans | Proposal | The supervisor, as read-only `fgos run` units, after the tier-0 pilot corrected the method. Confirmed 2026-11-30: `fgos run` from the shaper is refused `verb-not-granted`; the tier-0 pilot ran as an in-session read-only Explore subagent (shaper scouting). |
| R8 | Six `running` plans with no live lead | Known, not this discussion's | 11:20 order item 4 sets them to `draft`; the scans list them under their tier like any other draft plan. |
| R9 | Why HARDEN did not make fgOS stable | Open — hypotheses, being discussed | HARDEN ran T0→T9 one tier at a time (2026-10-21 → 11-18), all layers but T7 Work closed (`plans/261021-1118-harden-low-layers-bottom-up/plan.md` closedNote). Evidence of gaps: (h1) the one-door search was per layer, so duplicate doors across layers slipped through (`plans/discussions/ds-wqsrwmiier-harden-next-round/DISCUSSION.md` N9/D15, owner 19:4x); (h2) size budgets missed at T2, T6, T9 (`plans/reports/closing-261118-1344-harden-root-closing.md` §1); (h3) T7 Work never hardened; (h4, hypothesis, not yet checked) HARDEN judged each component alone, while what blocks today is cross-component flows under concurrency (land, widen, merge-slot, write doors: 8 of 12 supervisor asks on 2026-11-30 were a missing write door, `plans/standing-orders.md` 11:01); (h5) nothing stops new work from re-growing what was hardened — the gate came after. |
| R10 | Finish component-authority first, as gatekeeper | Open — owner question in chat | Prior art: HARDEN-next-round already put component-authority first (D6, D9, D15 of ds-wqsrwmiier): the system-wide job→door map is built on the model. Done: `261121-2109-component-authority`, `261121-2110-component-authority-doors` (locate, declare, primitive/alias land checks), `261124-1433-authority-declare-update`. Not done: `261127-1247-component-authority-layerings` (draft: four layerings as data, rule kinds in code, every file under `coverage.roots` owned by exactly one component, no `h-*` rows), 15 proposed rows (3 P1). What gates today: `test/architecture.test.mjs` (layering imports, in `npm test`) and the land checks from `261121-2110`. Limits: the model judges structure (ownership, layering, one door), not runtime correctness under concurrency (h4). Admitting `261127-1247` is admitting a draft plan, which the 11:20 order forbids until the five plans are done. |
| R11 | Method fixes from the tier-0 pilot | Proposal | `scan-tier-0.md` Method notes: (a) `packages/process/rust/` is in no component's `paths` (spot-checked) and component `status`/spec "Implementation" lag the code, so path mapping is unreliable until the model's coverage is fixed — this is exactly the "every file has one owner" slice of R10; (b) 185 of 409 proposed rows cite no path; map by paths and symbols the Done-when changes, not every cited path (the "lowest cited tier" rule pulled 5 consumer rows into tier 0); (c) 34 of 45 draft/ready/running plans have no `footprint`, and 3 tier-0 plans are draft/running with their work already on main; (d) unmerged branches need `git cherry` + subject search (all 5 were landed under other hashes); (e) `area: platform-foundations` is mostly misfiled (~14 of 49 rows are tier 0). |
| R12 | Scan along every layering of component-authority, not only `stack` | Proposal, asked in chat | Four layerings settled in `plans/discussions/ds-zfqskcns7j-component-authority-scope-and-levels/DISCUSSION.md` (CAS-D5..D16): `stack` (depth T0-T9), `hexagon` (port/adapter role inside a component), `orchestration-ring` (surface, orchestrator, launcher, router, driver, dispatcher, none), `domain-scope` (core vs coding/council/marketing). In the model today only two carry data: `tier` (= stack) and `layer` (≈ hexagon: 37 infra, 15 domain, 10 kernel, 6 entry, 5 use-case, with a known ordering flaw, ds-zfqskcns7j §3 row 11); `orchestration-ring` and `domain-scope` have no field yet (0 matches in the model; plan 261127-1247 adds them, draft). CAS-D13 also swaps T7/T8 (Work above Domain), not yet in the data. Proposal: `stack` alone sets the order (one scan per tier); each scan tags every item with its hexagon, ring and domain-scope value (marked "inferred" where the model has none) and flags a violation per lens; plus one system-wide ring scan of the blocking flows (land, widen, merge-slot, write doors, supervisor), since a ring crosses tiers (R9 h4). Not four separate scan series: the same items would be found four times. |
| R13 | Which component controls the scan's correctness; convene a council? | Proposal, asked in chat | The scan makes three kinds of claim, and the model already names an owner for each: (1) item → component/layering: `component-authority` (`owns`: "file-to-component mappings", `components.yaml:15-18`); (2) state of rows/plans/discussions: `supervision` (`owns`: "portfolio status and plan lane pool") with contract `portfolio/backlog-item.schema.v1`; (3) "already done on main": git history plus the owning test (L5), no component. `fgos authority locate` ranked these by word overlap only and missed the checker job entirely (that weakness is backlog P1 "locate through pkm"). No tie between components, so a council would only re-derive the model's `owns`. A council is worth it only if the owner wants component-authority to take a new job (judge scan output, e.g. `fgos authority check` = step B, CAS-D24), which is a new decision kind needing `fgos authority declare` and an owner answer. Proposed control instead: mechanical cross-checks on every report — component tag must equal the model's path mapping; every "already done" carries a commit and a test; the shaper spot-checks a sample. |
| R14 | Batch 1 findings (tiers 0-3 + ring) | Evidence, being synthesised | Reports: `scan-tier-0.md` 40 items / 12 done; `scan-tier-1.md` 57 / 16 done; `scan-tier-2.md` 56 / 1 done; `scan-tier-3.md` 61 / 8 done; `scan-ring.md` 16 blocking causes, 12 uncovered. About 30 unmerged branches across tiers 0-3 already landed under other hashes (drop). Recurring model defects in every tier: crates and `contracts/` only in `source:` or in no component (`packages/process/rust`, `packages/session-host/`, `packages/host-runtime/`, git/terminal-control crates, `core/config-*`), `status`/spec "Implementation" lines behind the code. Upward dependencies nothing catches: identity and config (tier 1) depend on `fgos-git` (tier 2) (spot-checked `packages/identity/rust/Cargo.toml:16,26`); the git node addon (tier 2) links event-store, session-host, run-supervisor, execution, run-result (spot-checked); `test/architecture.test.mjs` reads only `.mjs`. Ring: lowest blocking tier is git (dead-writer recovery privileged, 20 events), then old releases kept by live heads, capacity under parallel full gates (q-tsonah3u7m), keeper failures (0719 queued behind 0833). `q-o2r2zblera` (layerings plan) is answered; that plan is held only by the 11:20 order. |
| R15 | Does GitNexus help the scans or the gate? | Proposal, owner asked in chat | Not usable on this machine today: `fgos dispatch decide --for impact-analysis` answers `mechanism: unavailable`, `reasonCodes: [tool.missing]`; `gitnexus` is not on PATH; no `.gitnexus/` index in the main checkout; `~/.gitnexus/registry.json` holds only a 14-node test repo from a scratchpad (2026-11-09). The AGENTS.md block ("58821 symbols") is stale text from 2026-07-14 (`d152c24ac7`); the last report naming it is from 2026-10. So every agent has run in the gate's degraded mode for weeks. For the scans it would help symbol → file placement and caller lists (the slow manual part), but the batch-1 scans placed rows with `rg` at acceptable cost. For the gate it is the wrong tool: a gate must run in `npm test`/land from repo data, so the upward-dependency check belongs in component-authority step A (Rust/Cargo edge reader, plan 261127-1247) on the tier-0 `graph` component. Proposal: do not make the scans wait for it; either reinstall and index it as a scouting aid, or remove the stale block from AGENTS.md (overlaps p-pwk2jfpvqv, outside-tool blocks). |
| R16 | What to upgrade in component-authority so it can check this program | Proposal, asked in chat | **Already decided and planned** (ds-zfqskcns7j settled; plan `261127-1247`, draft, `q-o2r2zblera` answered) and each one met in the scans: (a) every file under `coverage.roots` has exactly one owner (CAS-D17) — uncovered code in every tier (`packages/process/rust`, `packages/session-host/`, `packages/host-runtime/`, git/terminal-control crates, every `contracts/`, `core/config-*`, `apps/fgos/`, `scripts/`, `.githooks`); (b) the `stack` rule reads Rust/Cargo edges (CAS-D17 acc. 11) — identity/config → git, git node addon → tiers 3-5, all uncaught because `test/architecture.test.mjs` reads `.mjs` only; (c) `status` checked against the code (CAS-D19) — wrong in questions, ACE, ASC, session-host, agent-mailbox, graph, resource-referee, secrets; (d) `orchestration-ring` and `domain-scope` as data (CAS-D16, D5) — needed by D1's lenses; (e) T7/T8 swap and `work-driver` folded into `runner` (CAS-D13, D22) — tier-6 D2; (f) `host-runtime` declared (CAS-D21). These are plan phases 1-7. Phases 10 (decision kinds retired) and 8 (rendered prose) do not change what can be checked and can follow. **Missing, a new addition (RUL104: owner picks):** portfolio items name their component — a backlog row's `area` must be a model id or alias (checked by the backlog schema against the model), and a plan's footprint is required, so `locate` places every item on a tier mechanically. Evidence: `area` free text (`general` 136), 185/409 rows cite no path, 34/45 plans without footprint; each scan spent most of its budget on placement. **Not now:** `fgos authority check` at land (step B, CAS-D24; after A is stable); pkm `locate` (p-peokivdmox); other projects (out of scope). **Order:** `261127-1247` is draft and the 11:20 order admits no plan until the five are done; letting phases 1-7 run earlier changes that order, so it is the owner's call. |

## 4. Quyết định đã chốt

| D-ID | Decision | Date | Basis |
|---|---|---|---|
| D1 | Scan along all four layerings: `stack` alone sets the order (one scan per tier); each item is tagged with its `hexagon`, `orchestration-ring` and `domain-scope` value (marked "inferred" where the model has no field) and flagged per lens; plus one system-wide ring scan of the blocking flows. No four separate scan series. | 2026-11-30 | R12 proposed round 4, owner "đồng ý" round 6 |
| D2 | No council now on who controls scan correctness: the model's `owns` already names component-authority (item → component) and supervision (portfolio state); "done on main" is proved by commit + owning test. Correctness is controlled by mechanical cross-checks plus shaper spot-checks. A council opens only if component-authority is to take the new job of judging scan output (step B, CAS-D24). | 2026-11-30 | R13 proposed round 5, owner "đồng ý" round 6 |
| D3 | Tiers 1-9 are scanned now with the R11-corrected method, three tiers in parallel per batch, read-only, as shaper scouting (in-session Explore subagents; `fgos run` is not in the shaper grant). | 2026-11-30 | owner "đồng ý" round 6 |

## 5. Q&A log

- 2026-11-30 round 1 — Scouted `packages/component-authority/model/{layers,components}.yaml`, `plans/standing-orders.md`, `plans/backlog/` (660 rows: 409 proposed, 244 done, 7 dropped), plan statuses (12 running, 30 draft, 3 ready, 156 done, 10 withdrawn), discussions (48 open, 1 paused, 60 settled). Proposed §6. Parked R6 for the owner.
- 2026-11-30 round 2 — Owner (chat): "chúng ta từng có một plan quy mô lớn như vậy là HARDEN, nhưng có vẻ vẫn chưa ổn. nên trong thảo luận này không chỉ quyết định trình tự mà quyết định luôn cách làm. Câu hỏi mở: liệu có nên hoàn thiện component-authority trước để nó là bộ gác cổng và quyết định chất lượng kiến trúc cho mọi thứ". Scouted HARDEN root plan and closing report, ds-wqsrwmiier, component-authority plans and open rows. Added R9, R10. Proposed a narrow gatekeeper slice instead of "finish all of component-authority" (asked in chat).
- 2026-11-30 round 3 — Owner: "vậy đã quét chưa và kế hoạch nên sao". Answer: not yet; proposed a 4-step method in chat (scan incl. system-wide door map and blocking-flow scan; triage close/drop/merge in one owner batch; work tier by tier inside the 11:20 frame; component-authority thin-slice gate). `fgos run` refused (verb-not-granted); ran tier-0 pilot as Explore subagent; result in `scan-tier-0.md`, three claims spot-checked. Added R11, corrected R5, R7.
- 2026-11-30 round 4 — Owner: "có nên quét đa chiều theo các layering của component-authority?". Scouted ds-zfqskcns7j (settled) and the model: two of four layerings carry data. Proposed R12 (stack orders, other three are lenses per item, plus one ring scan for blocking flows).
- 2026-11-30 round 5 — Owner: "có nên bật hội đồng quyết định xem có nên sử dụng component-authority hoặc component khác như là component chủ kiểm soát tính đúng đắn cho tiến trình quét". Ran `fgos authority locate` on four scan jobs; read `owns` of component-authority and supervision. Proposed R13: no council now; ownership is already in the model; correctness by mechanical cross-checks.

## 6. Thiết kế đã chốt {#design}

Provisional — nothing here is settled yet.

**Order.** Tiers 0 → 9 from `components.yaml`. Within a tier: items blocking something in a running plan first, then November-origin items, then older ones (10:05 order, with its exceptions).

**One scan per tier, read-only.** Input: the tier's component ids with their `paths` and `spec`. The scanner reads `plans/backlog/*.md` (proposed), `plans/*/plan.md` (draft, ready, running), `plans/discussions/*/DISCUSSION.md` (open, paused), unmerged branches and linked worktrees with commits on the tier's paths, and the tier's owning tests. It writes one report file only (path from `fgos convention path`), nothing else.

**Report shape (one row per item).** id · kind (row / plan / discussion / branch / defect) · component · origin month (with how it was found) · state (open / half-done / already-done-on-main / duplicate / stale) · evidence (file:line, commit, or test output) · blocks (what above it waits on it) · proposed disposition (close with evidence / drop / merge into X / real work, size S-M-L). Plus two lists: unmapped items, and defects found that no item records.

**Stop rule.** A scan stops when every item mapped to its tier has a row, or when its budget runs out; then it lists what it did not reach. It never edits, never opens items, never guesses a mapping.

**"Stable and done" for a tier (checkable).**
1. Every scanned item of the tier has a disposition the owner or supervisor accepted, and each "close/drop/merge" is applied by the secretary (backlog) or supervisor (plans).
2. No plan of the tier is `running` without a live lead; no unmerged branch or worktree with commits on the tier's paths is left without an owner.
3. The tier's owning tests pass on main (`cargo test -p <crate>` / the matching `npm test` files) and its `fgos doctor` rows are clean.
4. The tier's "real work" items are either done or recorded as named debt the owner accepted.
Work on tier N+1 starts when 1-3 hold for tier N; 4 may run on while N+1 starts only if none of it blocks N+1.

```mermaid
flowchart LR
  T0[tier 0 scan] --> D0{tier 0 stable?}
  D0 -- yes --> T1[tier 1 scan] --> D1{tier 1 stable?}
  D1 -- yes --> Tn[... tier 9]
  D0 -- no --> W0[close / drop / merge / work tier 0] --> D0
  D1 -- no --> W1[work tier 1] --> D1
```

## 7. Danh mục hạng mục / task {#tasks}

### Bottom-up scan series {#task-bottom-up-scan-series}

- Goal: ten read-only scans (tier 0-9), each producing the report of §6, then the ordered hand-off list for the supervisor.
- D-IDs: none yet.
- Draft verify: each report lists every proposed backlog row whose cited paths fall in that tier's `paths` (cross-check: `rg` the tier's path prefixes over `plans/backlog/*.md` with `status: proposed`).
