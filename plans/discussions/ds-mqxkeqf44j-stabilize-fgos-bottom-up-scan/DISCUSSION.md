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

Round 1 (2026-11-30). Scouted the component-authority model and the portfolio. The bottom-up order already exists as data: `tier` 0-9 in `packages/component-authority/model/components.yaml`, named in `layers.yaml` `tierNames` (§3 row R1). A first proposal for the scans, the per-tier "stable" bar and the stop rule is in §6, all provisional.

Two findings change the shape: (a) backlog `area` is free text, not a component id (136 rows say `general`), so a scanner must map each row to a component through the paths it cites (§3 R3); (b) 264 of the 409 proposed rows were migrated on 2026-11-21 and carry that date as `created`, so `created` does not tell the origin month the 10:05 order relies on (§3 R5).

Open owner question: **q-z5ma4qyytm (§3 R6)** — does the bottom-up order replace the owner's 11:20 order of the five named plans, or run beside it as read-only scans whose list takes over only after those five? Everything else in §6 goes on while it waits.

## 2. Mục tiêu & đề bài

fgOS has 12 plans marked `running`, 30 `draft`, 3 `ready`, 409 proposed backlog rows and 48 open discussions (counts from `plans/` on 2026-11-30). Work stalls because higher components are built while the components under them (lock, git, write doors, event store, run supervisor) still break, so every lane waits on the same infrastructure. The owner wants a bottom-up pass: a series of small read-only agents, one per tier of the component-authority model from tier 0 up, each listing everything still open or half-done on its tier with evidence and a proposed disposition (close as already done, drop, merge into another item, or real work). The supervisor then works the list tier by tier: a tier is closed, by checkable criteria, before work on the tier above it starts, November items first within a tier. This discussion produces the method and the hand-off list; it opens no plan and changes no code.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence / note |
|---|---|---|---|
| R1 | Order of components | Clear (proposal) | `components.yaml` gives every one of the 77 components a `tier` 0-9; `layers.yaml` `tierNames`: 0 process facts/native door/shared leaves, 1 holder-lock/identity/convention/config, 2 git/terminal/worktree paths, 3 agent protocol/observe/event store, 4 run supervisor, 5 execution, 6 workflow, 7 work lifecycle, 8 skill/domain, 9 host and surface. Tier, not `layer` (entry/use-case/infra/domain/kernel), is the stack order: `layer` is a role, several tiers share one. |
| R2 | Scan granularity | Proposal | One read-only scan per tier (10 scans; tier 7 has 14 components and tier 9 has 13, so those two may split in two). Per-component would be 77 agents, mostly empty. |
| R3 | Mapping an item to a tier | Proposal | Backlog `area` is free text (`general` 136, `platform-foundations` 55, `supervisor` vs `supervision`, `tests`/`testing`/`test`). The scanner maps by the source paths an item cites, through `components.yaml` `paths`, and `fgos authority locate "<title>"` when no path is cited. An item touching several tiers belongs to the lowest. Items it cannot map go to an "unmapped" list, never guessed. |
| R4 | What a scan reports | Proposal | See §6 report shape. |
| R5 | "November first" when `created` is the migration day | Proposal, provisional | 264 proposed rows say "Migrated from the legacy backlog"; 129 proposed rows carry `created: 2026-11-21`, the day of commit "move backlog and discussions under plans/". The scanner takes the origin month from the first appearance of the row's title in the legacy `plans/backlog.md` / `backlog.md` history (`git log -S`), and reports `origin: unknown` when it cannot. Reversal trigger: if the scans show the legacy history is unreadable for most rows, treat migrated rows as pre-November. |
| R6 | Relation to the 11:20 order of five plans | **Open — owner question (q-z5ma4qyytm)** | 11:20 order: 0840 first with 1003 beside it, then 0833, 0719, 0940. They do not follow tier order: `write-door` is tier 9 in `components.yaml`, yet 0840 is first because every head waits on it (8 of 12 supervisor asks on 2026-11-30). A strict tier order would put it last. The question is whether bottom-up may reorder them. |
| R7 | Who runs the scans | Proposal | The supervisor, as read-only `fgos run` units (no `--writes`), one per tier, sequential from tier 0 so the tier-0 result can correct the method before the rest run. The shaper does not run them. |
| R8 | Six `running` plans with no live lead | Known, not this discussion's | 11:20 order item 4 sets them to `draft`; the scans list them under their tier like any other draft plan. |

## 4. Quyết định đã chốt

| D-ID | Decision | Date | Basis |
|---|---|---|---|

(None yet. Every point is one round old.)

## 5. Q&A log

- 2026-11-30 round 1 — Scouted `packages/component-authority/model/{layers,components}.yaml`, `plans/standing-orders.md`, `plans/backlog/` (660 rows: 409 proposed, 244 done, 7 dropped), plan statuses (12 running, 30 draft, 3 ready, 156 done, 10 withdrawn), discussions (48 open, 1 paused, 60 settled). Proposed §6. Parked R6 for the owner.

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
