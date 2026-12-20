---
discussion: open
id: ds-hdz2aqwonh
source: [p-ufct7fpugf, ds-2d55ty37zz#P12]
domain: coding (row field); topic area core/platform
---

# One decision component for fixed-option judgments

## 1. Trạng thái hiện tại

Round 7 (2026-12-20). Owner set the hexagonal shape (R14). Round 6: owner agreed the second kind (R12); asked to re-explain R13 and to clarify `fgos-clarifying`'s goal before acceptance criteria. Round 5: owner: reuse multica's Cloudflare token (R10). Round 4: studied multica's own component (R11): it confirms two layers, a generic Clef client and a per-kind option builder, which answers the option-source question (R8). Round 3: owner chose in chat: first version carries a model judge, **Cloudflare Clef** (R4, option B
with Clef), and kinds are declared in each domain's `registry.yaml` (R8). Both wait one more round before a D-ID.
The store refuses an agent recording the owner's answer (`answer-not-owner`), so q-3dnydxhnaf still needs the
owner's own `fgos questions answer`. Open now: Cloudflare credentials (R10). Round 2: owner asked for the signature, the breadth and whether kinds are declared; answered in §3
R3, R5, R8 (proposed). Round 1: the seed (P12 of `ds-2d55ty37zz`, 2026-11-22) is a month old, and the tree changed under it:
two of its four "ways" no longer exist (§3 R1). Today's live fixed-option judgments from unstructured text are
three, plus one that has no home (§3 R2). Proposed framing: keep the seed's contract, ship it small, with the
decision log first and a model adapter only once the log can measure it (§3 R4). Nothing settled yet; no D-ID.

No owner question open. q-3dnydxhnaf (Q1) answered B by the owner and acknowledged.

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
| R3 | Contract shape | proposed, one round | Seed contract kept: `decide(kind, options, state) -> {choice, confidence, source}`. Additions carried from the owner's multica patch 0007 (seed P12, 18:35): options are read fresh from live data per call (each with its meaning), never hard-coded; below the kind's threshold the answer is `unsure` and the caller uses its existing question path; fail open (no adapter, timeout, invalid answer = no decision, never a guess); every answer validated (choice is one offered); one log line per call (kind, adapter, choice, confidence, latency, state hash; never the text); several questions in one call allowed. Typed draft shown to the owner 2026-12-20: `choose(ChooseRequest{kind, state, options: [{id, meaning, examples}]}) -> Chose{choice, confidence, source} \| Unsure{best?, confidence, source} \| NoDecision{reason}`; `Unsure` (tried, below threshold: caller asks a person) and `NoDecision` (could not run) are separate. Open: several questions per call (lean: not yet); the live-session adapter gives a stepped confidence, not a calibrated one. **Round 5 revision, proposed (from multica's `Choose`, R11):** `choose(job, state: JSON, questions: {id: {kind, instructions, options: {key: meaning-text}}}) -> {id: Chose{choice, p_top, margin, probabilities, source} \| Unsure{best, p_top, margin, probabilities, source} \| NoDecision{reason}}`. Taken: several questions over one shared state in one call (the first two kinds, domain and ambiguity, judge the same request text); `instructions` per question; `margin` and the full `probabilities` (runner-up feeds the fallback human question); structured `state` whose fields the instructions name; `job` names the caller for the log and its switch; one meaning text per option (examples folded in). Not taken: `model` chosen by the caller (here config through `bind()`, never pinned); threshold applied by the caller (here in the kind declaration); fail-open as a bare nil (here `NoDecision{reason}` keeps the cause). |
| R4 | First increment scope | owner answered q-3dnydxhnaf: B (store, 2026-12-20), Clef named in chat | **B with Clef:** contract + decision log + rules and live-session adapters + a Clef adapter (Cloudflare Workers AI, `clef-flash` fast / `clef` careful) for the first kinds `domain` and `ambiguity`. Lifts, for Clef only, the earlier "external systems out" stance (seed §5 17:55). Carried from multica 0007: off when unconfigured, fail open to the next adapter (no key, ~1.5 s timeout, HTTP error, invalid answer), threshold on `pTop` (multica 0.6), log never holds the text or the key. The live session stays the fallback and the comparison baseline in the log. |
| R5 | Name of the verb | proposed, round 2 | `choose`. `decide` collides with `fgos dispatch decide` (`packages/execution/rust/src/bind.rs`); `judge` collides with the runner role `judge` (`core/config-standard/runner.yaml:512`) and the executor `judge-discovery`. `choose` also matches multica's `Choose`. |
| R6 | Owning component | proposed | `fgos coding authority locate` finds no owner (best matches `agent-context-engine`, `execution-core`, score ≤ 3, meaning-only). A new component needs `fgos coding authority declare` and an owner answer (beyond-the-rule, `ready-plan-runs-unattended`); Q1 option A/B carries that answer. |
| R8 | Breadth: domains and extensibility | proposed round 2; placement owner-chosen round 3 | Domain-free, core-level component serving every registered domain (`coding`, `council`, `marketing`). **Declared, not hard-coded:** a kind is data (name, option source, threshold): shared kinds in core, domain kinds under `domains/<domain>/`; a new kind or option needs no code; options are read fresh per call (kind `domain` reads `domains/`). Which adapter serves a kind is config, resolved through the existing `bind()` / `fgos dispatch decide` door, not a second binder (L10). **Code once per type:** a new option-source type (start: static list, directory, item field) and a new model adapter (Haiku, Clef, Jev). Hard-coded: only the contract, the answer validation and the log. Placement: owner chose each domain's `registry.yaml` (chat, round 3); shared kinds stay in core. **Round 4 revision, proposed (follows R11):** drop the option-source types; the caller passes options, built by one shared builder function per kind that lives beside the kind (one source of truth without a source mechanism). The kind declaration keeps name, instructions, threshold, enabled. |
| R9 | Haiku 5.5 vs System One models | clear (checked 2026-12-20) | Haiku 5.5 gives a schema-valid choice (structured outputs) at $0.10 / $0.50 per million tokens, but the Messages API has no `logprobs` (request parameters checked on platform.claude.com), so its confidence is self-reported, not calibrated, and it generates rather than scores. Clef returns `{choice, pTop, margin, probabilities}` in ~200 ms (multica eval). This is why the owner chose Clef. |
| R10 | Clef credentials and where they live | owner chose in chat, round 5 | **Reuse multica's Cloudflare account and token** (owner, 2026-12-20). Carried through fgOS's existing secrets component, not raw env (one door): `packages/secrets` (declaration `packages/secrets/contracts/declaration.v1.schema.json`: `name`, `source`, `consumers`, `redact: true`; a resolve for an undeclared consumer is refused; first source `file`, `core/config-standard/secrets.yaml` `projectFile: .fgos/secrets.local.env`). Two declarations, account id and token, consumer only the Clef adapter. The owner copies the values from multica's deployment into the source himself; no agent reads or moves them (multica's repo holds only `.env.example`, no value on this machine). Open for the planner: the secrets source is project-level today, while fgOS runs on many projects; whether one machine-level value serves all projects is a question for the planner to scout (install-level rule: never assume global vs project). Shared token means a revoke or rotate in multica also stops fgOS's Clef, which then fails open to the live session; accepted by the owner. |
| R12 | Second kind | owner agreed in chat, round 6 | Second kind is **intent clear/unclear inside `fgos-clarifying`**, not `judge-ambiguity`: the latter also writes a verify command (clear) or an evidence-backed question (unclear), which a choice model cannot (`domains/coding/task-specs/judge-ambiguity.md`); it comes later, as a pre-screen at most. `fgos-clarifying` (`core/skills/fgos-clarifying/SKILL.md`) answers intent and domain from the submitted text alone (closed world), both pure labels over the same state: one Clef call. Its rewrite of title/description and its question text stay with the session. |
| R13 | Is the live session an adapter behind `choose`? | proposed; owner did not follow the first wording, re-explained round 6 | Proposal: no. `choose` asks Clef (and rules); on `Unsure`/`NoDecision` the caller does what it does today (the session judges in prose or asks the person). The session's final pick is logged next to Clef's for comparison. |
| R14 | Hexagonal shape, swappable model judges | owner constraint, chat round 7 | Owner: hexagonal (ports and adapters) so Clef and Jev swap easily. Proposed split. **Core (domain side, shared by every judge):** request/answer types, short keys `k1..kn` and mapping back, text clipping, answer validation (choice offered, probabilities over offered keys, sum ~1, choice is top), `p_top`/`margin`, threshold per kind -> `Chose`/`Unsure`, fail-open -> `NoDecision{reason}`, the decision log. **Port `ChoiceModel`:** one method, `(state, questions{id: instructions, options{key: text}}) -> {id: probabilities}` or an error; nothing else. **Adapters (infra side):** Clef (Workers AI wire, auth, timeout, no redirects, unread error bodies), later Jev, optionally Haiku; a fake for tests. Which adapter serves a kind is config resolved through `bind()`. Swapping Clef for Jev = one new adapter, no change to core or callers. Fits R13: the live session does not fit this port (it is not a call that returns probabilities), so it stays on the caller's side. |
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
- 2026-12-20 14:35: Owner asked whether Haiku has Jev/Clef's qualities. Shaper: schema-valid yes, calibrated
  probabilities no (no logprobs), slower; cheap (R9).
- 2026-12-20 14:40: Owner: "vậy dùng clef đi" (then use Clef). Read as q-3dnydxhnaf option B with Clef (R4).
  Recording it in the store was refused (`answer-not-owner`); the owner answers there himself.
- 2026-12-20 14:41: Owner: kind declarations lean to each domain's `registry.yaml` (R8).
- 2026-12-20 14:50: Owner asked what an option source is and why new ones need code. Shaper explained and proposed
  dropping the mechanism: the caller passes options, a per-kind builder makes them (R8 revision).
- 2026-12-20 15:00: Owner asked to study multica's component on this machine and copy as much as fits. Shaper read
  patch 0007 in full (R11); its two-layer split matches the R8 revision.
- 2026-12-20 15:10: Owner: "fgOS dùng lại token Cloudflare của multica" (reuse the token). Shaper recommended a
  separate token; owner chose reuse. Recorded with the secrets-component path (R10).
- 2026-12-20 15:15: Owner answered q-3dnydxhnaf in the store: B (A plus a model judge now); with the chat word,
  the judge is Clef (R4). Acknowledged.
- 2026-12-20 15:20: Owner asked what multica's signature teaches. Shaper: six things taken, three not (R3 round 5
  revision).
- 2026-12-20 15:30: Owner: point 1 agreed (R12); did not understand point 2 (R13); asked what `fgos-clarifying` is
  for before marking acceptance criteria.
- 2026-12-20 15:40: Owner: "dùng mô hình hexagon để dễ chuyển đổi clef/jev" (hexagonal, so Clef/Jev swap).
  Shaper proposed the core/port/adapter split (R14).

## 6. Thiết kế đã chốt {#design}

Not yet settled. Working shape (proposed, R3-R4):

```mermaid
flowchart LR
  caller["caller: head start, fgos-clarifying, discover/deliver step"] -->|"kind, options, state"| port["choose port"]
  port --> rules["rules adapter"]
  port --> live["live-session adapter"]
  port --> core["core: keys, clip, validate, threshold, log"]
  core -->|"ChoiceModel port"| clef["Clef adapter: Cloudflare Workers AI"]
  core -.later.-> jev["Jev adapter"]
  core -.tests.-> fake["fake adapter"]
  port -->|"one line per call"| log[("decision log, JSONL")]
  port -->|"choice + confidence, or unsure"| caller
```

## 7. Danh mục hạng mục / task {#tasks}

Filled once Q1 is answered.
