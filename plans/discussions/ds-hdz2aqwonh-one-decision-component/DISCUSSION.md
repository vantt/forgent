---
discussion: open
id: ds-hdz2aqwonh
source: [p-ufct7fpugf, ds-2d55ty37zz#P12]
domain: coding (row field); topic area core/platform
---

# One decision component for fixed-option judgments

## 1. Trạng thái hiện tại

Round 2 (2026-12-20). Owner asked for the signature, the breadth and whether kinds are declared; answered in §3
R3, R5, R8 (proposed). Round 1: the seed (P12 of `ds-2d55ty37zz`, 2026-11-22) is a month old, and the tree changed under it:
two of its four "ways" no longer exist (§3 R1). Today's live fixed-option judgments from unstructured text are
three, plus one that has no home (§3 R2). Proposed framing: keep the seed's contract, ship it small, with the
decision log first and a model adapter only once the log can measure it (§3 R4). Nothing settled yet; no D-ID.

Open, waiting on the owner: **q-3dnydxhnaf** (Q1, scope of the first increment; §3 R4). Everything else in §3 is
proposed and moves without it.

## 2. Mục tiêu & đề bài

fgOS makes several judgments of one shape: given unstructured state (a request text, an item's title and
description), pick one choice from a small, closed, known set (a domain, clear or unclear, a workflow). Today each
is made its own way, mostly by a full live session reasoning in prose, so none is logged in one form, none can be
measured, and none can move to a cheaper or faster judge. The owner (2026-11-22 17:30, relayed) wants one component
with one contract, `decide(kind, options, state) -> {choice, confidence, source}`, with adapters plugged in behind
it (rules, the live session, a small LLM, later a dedicated System One model such as Jev or Cloudflare's Clef).
This discussion fixes the contract, the current inventory with files, which kinds move first, and the first
increment. It serves mission #1/#2: domain and workflow selection happen for every project fgOS runs, not only for
this repo.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Content |
|---|---|---|---|
| R1 | Inventory of the seed's four ways, re-checked | clear (scouted 2026-12-20) | **Keyword tables: gone.** `src/intake/classify.mjs` and `risk-keywords.mjs` were deleted with the Node intake (`471aa547aa`, 2026-12-16, "delete add, submit, discover and plan"). **Risk: now deterministic.** `29b49ae11f` (2026-12-15) decides risk from facts and `riskPaths`, and the Iron Law reads the same classes (`packages/human-gate/rust`); slice kind and rigor come from path rules in `domains/coding/slice-kinds.yaml`. Both are code-decided choices and fall outside the component by the seed's own rule. **Live-session judgment: alive.** `core/skills/fgos-clarifying/SKILL.md:75-84`: intent clear/unclear and `domain` (`null` + `domainUnsure` + one-line question when unsure). **Full agent run for a yes/no: alive.** `judge-ambiguity` in `domains/coding/workflows/discover.yaml:21,38` and `deliver.yaml:22,74`, spec `domains/coding/task-specs/judge-ambiguity.md` (verdict `clear`/`unclear`, plus a verify command or the blocking question). |
| R2 | Kinds with no home | clear | **A head's domain** when its bound item has none: `apps/fgos/src/wiring/head_session/start.rs:126-128` gives no domain fact, never a default. Live evidence: this very session started with the literal `domains/<domain>/AGENTS.md` in its brief, because the discussion item carries no domain while its source row says `coding`. **Workflow choice for a request:** still nowhere (seed P12). |
| R3 | Contract shape | proposed, one round | Seed contract kept: `decide(kind, options, state) -> {choice, confidence, source}`. Additions carried from the owner's multica patch 0007 (seed P12, 18:35): options are read fresh from live data per call (each with its meaning), never hard-coded; below the kind's threshold the answer is `unsure` and the caller uses its existing question path; fail open (no adapter, timeout, invalid answer = no decision, never a guess); every answer validated (choice is one offered); one log line per call (kind, adapter, choice, confidence, latency, state hash; never the text); several questions in one call allowed. Typed draft shown to the owner 2026-12-20: `choose(ChooseRequest{kind, state, options: [{id, meaning, examples}]}) -> Chose{choice, confidence, source} \| Unsure{best?, confidence, source} \| NoDecision{reason}`; `Unsure` (tried, below threshold: caller asks a person) and `NoDecision` (could not run) are separate. Open: several questions per call (lean: not yet); the live-session adapter gives a stepped confidence, not a calibrated one. |
| R4 | First increment scope | **open: Q1 (q-3dnydxhnaf)** | Proposal: contract + append-only decision log (L1) + two adapters, rules and live session; first two kinds: domain (R2 gap + `fgos-clarifying`) and clear/unclear (`judge-ambiguity`). A model adapter (Haiku 5.5 with a strict enum schema, or Clef/Jev, both external) comes after the log can measure agreement against the live session. |
| R5 | Name of the verb | proposed, round 2 | `choose`. `decide` collides with `fgos dispatch decide` (`packages/execution/rust/src/bind.rs`); `judge` collides with the runner role `judge` (`core/config-standard/runner.yaml:512`) and the executor `judge-discovery`. `choose` also matches multica's `Choose`. |
| R6 | Owning component | proposed | `fgos coding authority locate` finds no owner (best matches `agent-context-engine`, `execution-core`, score ≤ 3, meaning-only). A new component needs `fgos coding authority declare` and an owner answer (beyond-the-rule, `ready-plan-runs-unattended`); Q1 option A/B carries that answer. |
| R8 | Breadth: domains and extensibility | proposed, round 2 | Domain-free, core-level component serving every registered domain (`coding`, `council`, `marketing`). **Declared, not hard-coded:** a kind is data (name, option source, threshold): shared kinds in core, domain kinds under `domains/<domain>/`; a new kind or option needs no code; options are read fresh per call (kind `domain` reads `domains/`). Which adapter serves a kind is config, resolved through the existing `bind()` / `fgos dispatch decide` door, not a second binder (L10). **Code once per type:** a new option-source type (start: static list, directory, item field) and a new model adapter (Haiku, Clef, Jev). Hard-coded: only the contract, the answer validation and the log. Open: kinds in a separate registry vs in each domain's `registry.yaml` (lean: the latter, no new door). |
| R7 | Out of scope | proposed, carried from seed | Deterministic choices in code (`bind`, rotation thresholds, risk and slice-kind path rules); judgments that need investigation or design (reviewers, council, panel stances; the panel's `stance {choice, confidence}` in `packages/execution` is a deliberation, not a System One call). |

## 4. Quyết định đã chốt

| D-ID | Decision | Date | Source |
|---|---|---|---|

(none yet; a D-ID is minted only after a point holds across more than one round)

## 5. Q&A log

- 2026-12-20 13:55: Shaper opened the discussion from row `p-ufct7fpugf` and seed `ds-2d55ty37zz` P12 / §5
  18:05, 18:35. Scouted the tree: two of the four seed ways are gone or now deterministic (R1); the head-domain gap
  reproduced live on this session's own start (R2). Parked Q1 on the first increment (R4).
- 2026-12-20 14:10: Owner asked the signature. Shaper gave the typed draft (R3), renamed `decide` to avoid the
  dispatch collision.
- 2026-12-20 14:20: Owner asked how broad: multi-domain, fixed set or extensible later. Shaper: domain-free, kinds
  extensible (R8); found `judge` also taken, renamed to `choose` (R5).
- 2026-12-20 14:25: Owner checked that new kinds are declared, not hard-coded. Shaper: yes; code only once per new
  option-source type or model adapter (R8).

## 6. Thiết kế đã chốt {#design}

Not yet settled. Working shape (proposed, R3-R4):

```mermaid
flowchart LR
  caller["caller: head start, fgos-clarifying, discover/deliver step"] -->|"kind, options, state"| port["choose port"]
  port --> rules["rules adapter"]
  port --> live["live-session adapter"]
  port -.later.-> model["model adapter: Haiku strict schema / Clef / Jev"]
  port -->|"one line per call"| log[("decision log, JSONL")]
  port -->|"choice + confidence, or unsure"| caller
```

## 7. Danh mục hạng mục / task {#tasks}

Filled once Q1 is answered.
