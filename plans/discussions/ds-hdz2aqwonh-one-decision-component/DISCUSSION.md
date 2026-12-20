---
id: ds-hdz2aqwonh
title: "Một thành phần quyết định cho các phán đoán System One có lựa chọn cố định: choose với cổng ChoiceModel và adapter Clef"
status: settled
source:
  - p-ufct7fpugf
created: 2026-12-20
---

# One decision component for fixed-option judgments

> **Hand-off to the planner (discussion: settled, 2026-12-20).**
> **Outcome:** one `choose` verb for fixed-option judgments, a hexagonal core with a `ChoiceModel` port and a
> Clef adapter, first used by `fgos-clarifying` (`domain` + `intent` in one call) and by head start for an item
> with no domain; every call logged so a model can earn trust by measurement (§6, ODC-D1..D7).
> **Constraints:** Rust; one new component (declared at plan time, allowed by q-3dnydxhnaf's scope); credentials
> only through `packages/secrets`, multica's token reused (ODC-D7); adapter choice by config through `bind()`,
> never pinned; fail open to today's behaviour; the log never holds text, options or key.
> **Non-goals (later, not this plan):** `judge-ambiguity` pre-screen; a workflow-choice kind; the Jev adapter;
> deterministic choices already in code; judgments needing investigation or design (R7).
> **Acceptance criteria:** §7, marks approved by the owner 2026-12-20 (criteria 1-5 `[core]`, 6 `[debt-ok]`,
> 7 `[core][live-proof: owner]`).
> **Open, for the planner only:** log stream, secret install level, shared-kind location, config keys, doctor row
> (§7). **Sources:** p-ufct7fpugf, ds-2d55ty37zz#P12, q-3dnydxhnaf, multica patch 0007.

## 1. Trạng thái hiện tại

Round 8 (2026-12-20). The shape is settled in seven decisions (§4, ODC-D1..D7): one `choose` contract, a hexagonal
core with a `ChoiceModel` port and a Clef adapter, first kinds `domain` and `intent` asked in one call from
`fgos-clarifying`, kinds declared in each domain's `registry.yaml`, options passed by the caller, the live session
outside the port, Clef credentials reused from multica through the secrets component. §6 and §7 are written.

Owner approved the acceptance marks; nothing else open for the owner. Settled and handed to a planner (hand-off
block above). Later topics, outside this plan: `judge-ambiguity` pre-screen, a workflow-choice kind, a Jev adapter.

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
| R3 | Contract shape | settled ODC-D1 | Seed contract kept: `decide(kind, options, state) -> {choice, confidence, source}`. Additions carried from the owner's multica patch 0007 (seed P12, 18:35): options are read fresh from live data per call (each with its meaning), never hard-coded; below the kind's threshold the answer is `unsure` and the caller uses its existing question path; fail open (no adapter, timeout, invalid answer = no decision, never a guess); every answer validated (choice is one offered); one log line per call (kind, adapter, choice, confidence, latency, state hash; never the text); several questions in one call allowed. Typed draft shown to the owner 2026-12-20: `choose(ChooseRequest{kind, state, options: [{id, meaning, examples}]}) -> Chose{choice, confidence, source} \| Unsure{best?, confidence, source} \| NoDecision{reason}`; `Unsure` (tried, below threshold: caller asks a person) and `NoDecision` (could not run) are separate. Open: several questions per call (lean: not yet); the live-session adapter gives a stepped confidence, not a calibrated one. **Round 5 revision, proposed (from multica's `Choose`, R11):** `choose(job, state: JSON, questions: {id: {kind, instructions, options: {key: meaning-text}}}) -> {id: Chose{choice, p_top, margin, probabilities, source} \| Unsure{best, p_top, margin, probabilities, source} \| NoDecision{reason}}`. Taken: several questions over one shared state in one call (the first two kinds, domain and ambiguity, judge the same request text); `instructions` per question; `margin` and the full `probabilities` (runner-up feeds the fallback human question); structured `state` whose fields the instructions name; `job` names the caller for the log and its switch; one meaning text per option (examples folded in). Not taken: `model` chosen by the caller (here config through `bind()`, never pinned); threshold applied by the caller (here in the kind declaration); fail-open as a bare nil (here `NoDecision{reason}` keeps the cause). |
| R4 | First increment scope | settled ODC-D4 | **B with Clef:** contract + decision log + rules and live-session adapters + a Clef adapter (Cloudflare Workers AI, `clef-flash` fast / `clef` careful) for the first kinds `domain` and `ambiguity`. Lifts, for Clef only, the earlier "external systems out" stance (seed §5 17:55). Carried from multica 0007: off when unconfigured, fail open to the next adapter (no key, ~1.5 s timeout, HTTP error, invalid answer), threshold on `pTop` (multica 0.6), log never holds the text or the key. The live session stays the fallback and the comparison baseline in the log. |
| R5 | Name of the verb | settled ODC-D1 | `choose`. `decide` collides with `fgos dispatch decide` (`packages/execution/rust/src/bind.rs`); `judge` collides with the runner role `judge` (`core/config-standard/runner.yaml:512`) and the executor `judge-discovery`. `choose` also matches multica's `Choose`. |
| R6 | Owning component | settled: one new component, declared at plan time (q-3dnydxhnaf scope allows it) | `fgos coding authority locate` finds no owner (best matches `agent-context-engine`, `execution-core`, score ≤ 3, meaning-only). A new component needs `fgos coding authority declare` and an owner answer (beyond-the-rule, `ready-plan-runs-unattended`); Q1 option A/B carries that answer. |
| R8 | Breadth: domains and extensibility | settled ODC-D6 | Domain-free, core-level component serving every registered domain (`coding`, `council`, `marketing`). **Declared, not hard-coded:** a kind is data (name, option source, threshold): shared kinds in core, domain kinds under `domains/<domain>/`; a new kind or option needs no code; options are read fresh per call (kind `domain` reads `domains/`). Which adapter serves a kind is config, resolved through the existing `bind()` / `fgos dispatch decide` door, not a second binder (L10). **Code once per type:** a new option-source type (start: static list, directory, item field) and a new model adapter (Haiku, Clef, Jev). Hard-coded: only the contract, the answer validation and the log. Placement: owner chose each domain's `registry.yaml` (chat, round 3); shared kinds stay in core. **Round 4 revision, proposed (follows R11):** drop the option-source types; the caller passes options, built by one shared builder function per kind that lives beside the kind (one source of truth without a source mechanism). The kind declaration keeps name, instructions, threshold, enabled. |
| R9 | Haiku 5.5 vs System One models | clear (checked 2026-12-20) | Haiku 5.5 gives a schema-valid choice (structured outputs) at $0.10 / $0.50 per million tokens, but the Messages API has no `logprobs` (request parameters checked on platform.claude.com), so its confidence is self-reported, not calibrated, and it generates rather than scores. Clef returns `{choice, pTop, margin, probabilities}` in ~200 ms (multica eval). This is why the owner chose Clef. |
| R10 | Clef credentials and where they live | settled ODC-D7; machine vs project level left to the planner | **Reuse multica's Cloudflare account and token** (owner, 2026-12-20). Carried through fgOS's existing secrets component, not raw env (one door): `packages/secrets` (declaration `packages/secrets/contracts/declaration.v1.schema.json`: `name`, `source`, `consumers`, `redact: true`; a resolve for an undeclared consumer is refused; first source `file`, `core/config-standard/secrets.yaml` `projectFile: .fgos/secrets.local.env`). Two declarations, account id and token, consumer only the Clef adapter. The owner copies the values from multica's deployment into the source himself; no agent reads or moves them (multica's repo holds only `.env.example`, no value on this machine). Open for the planner: the secrets source is project-level today, while fgOS runs on many projects; whether one machine-level value serves all projects is a question for the planner to scout (install-level rule: never assume global vs project). Shared token means a revoke or rotate in multica also stops fgOS's Clef, which then fails open to the live session; accepted by the owner. |
| R12 | Second kind | settled ODC-D5 | Second kind is **intent clear/unclear inside `fgos-clarifying`**, not `judge-ambiguity`: the latter also writes a verify command (clear) or an evidence-backed question (unclear), which a choice model cannot (`domains/coding/task-specs/judge-ambiguity.md`); it comes later, as a pre-screen at most. `fgos-clarifying` (`core/skills/fgos-clarifying/SKILL.md`) answers intent and domain from the submitted text alone (closed world), both pure labels over the same state: one Clef call. Its rewrite of title/description and its question text stay with the session. |
| R13 | Is the live session an adapter behind `choose`? | settled ODC-D3 | Proposal: no. `choose` asks Clef (and rules); on `Unsure`/`NoDecision` the caller does what it does today (the session judges in prose or asks the person). The session's final pick is logged next to Clef's for comparison. |
| R14 | Hexagonal shape, swappable model judges | settled ODC-D2 (port name `ChoiceModel`, owner round 8) | Owner: hexagonal (ports and adapters) so Clef and Jev swap easily. Proposed split. **Core (domain side, shared by every judge):** request/answer types, short keys `k1..kn` and mapping back, text clipping, answer validation (choice offered, probabilities over offered keys, sum ~1, choice is top), `p_top`/`margin`, threshold per kind -> `Chose`/`Unsure`, fail-open -> `NoDecision{reason}`, the decision log. **Port `ChoiceModel`:** one method, `(state, questions{id: instructions, options{key: text}}) -> {id: probabilities}` or an error; nothing else. **Adapters (infra side):** Clef (Workers AI wire, auth, timeout, no redirects, unread error bodies), later Jev, optionally Haiku; a fake for tests. Which adapter serves a kind is config resolved through `bind()`. Swapping Clef for Jev = one new adapter, no change to core or callers. Fits R13: the live session does not fit this port (it is not a call that returns probabilities), so it stays on the caller's side. |
| R7 | Out of scope | settled (§4 note) | Deterministic choices in code (`bind`, rotation thresholds, risk and slice-kind path rules); judgments that need investigation or design (reviewers, council, panel stances; the panel's `stance {choice, confidence}` in `packages/execution` is a deliberation, not a System One call). |

## 4. Quyết định đã chốt

| D-ID | Decision | Date | Source |
|---|---|---|---|
| ODC-D1 | One verb `choose` (not `decide`: taken by `fgos dispatch decide`; not `judge`: a runner role and executor). Signature: `choose(job, state: JSON, questions: {id: {kind, instructions, options: {key: meaning-text}}}) -> {id: Chose{choice, p_top, margin, probabilities, source} \| Unsure{best, p_top, margin, probabilities, source} \| NoDecision{reason}}`. Several questions over one shared state per call. | 2026-12-20 | R3, R5; owner rounds 2, 5-7 ("ok tốt") |
| ODC-D2 | Hexagonal. Core: types, short keys and mapping back, clipping, validation, `p_top`/`margin`, per-kind threshold, fail-open to `NoDecision`, decision log. Port `ChoiceModel`: `(state, questions) -> {id: probabilities} \| error`, described as the port for System One-style models. Adapters: Clef first, Jev later, a fake for tests; which adapter serves a kind is config through `bind()`. | 2026-12-20 | R14; owner rounds 7-8 |
| ODC-D3 | The live session is not an adapter. On `Unsure`/`NoDecision` the caller does what it does today (judges in prose or asks); its final pick is logged next to the model's. | 2026-12-20 | R13; proposed round 6, owner agreed round 8 |
| ODC-D4 | First increment = option B with Clef (`clef-flash`; `clef` for careful). Rules from multica 0007 kept: off when unconfigured, 1.5 s timeout, no redirects, error bodies unread, threshold on `p_top` (start 0.6), log never holds text, options or key. | 2026-12-20 | R4, R11; q-3dnydxhnaf answered B; owner chat round 3 |
| ODC-D5 | First kinds: `domain` and `intent` (clear/unclear), asked together in one call from `fgos-clarifying` (secretary intake), plus the same `domain` question for a head whose bound item has none. `judge-ambiguity` later, at most a pre-screen (it also writes a verify command or a question). | 2026-12-20 | R2, R12; owner rounds 6-8 |
| ODC-D6 | A kind is data in its domain's `registry.yaml` (shared kinds in core): name, instructions, threshold, enabled. No option-source mechanism: the caller passes options, built by one shared builder function per kind, read fresh per call. | 2026-12-20 | R8, R11; owner rounds 3-7 |
| ODC-D7 | Clef reuses multica's Cloudflare account and token, carried by `packages/secrets` (two declarations, consumer only the Clef adapter); the owner copies the values; a multica revoke stops fgOS's Clef, which fails open. | 2026-12-20 | R10; owner round 5 |

Out of scope (R7, held since round 1): deterministic choices in code (`bind`, risk and slice-kind path rules,
`stepForPhase`); judgments needing investigation or design (reviewers, council, panel stances).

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
- 2026-12-20 15:45: Owner asked ChoiceModel or SystemOneModel. Shaper recommended `ChoiceModel` (names what the
  port does; rules, Haiku and fakes are not System One models). Owner: "ok ChoiceModel; đồng ý cho câu 2 và câu 3"
  (live session outside the port; draft the acceptance list). Shaper minted ODC-D1..D7 and wrote §6, §7.
- 2026-12-20 15:55: Owner approved the acceptance marks as proposed and asked whether anything else needs
  discussing. Shaper: nothing blocks; later topics listed as non-goals. Settled.

## 6. Thiết kế đã chốt {#design}

fgOS makes some judgments of one shape: from unstructured text, pick one of a small closed set. They now go through
one verb, `choose` (ODC-D1). A caller names itself (`job`), passes a JSON `state` and one or more questions; each
question names its `kind`, says what is asked (`instructions`) and lists its options as short keys with one
meaning text each. The caller builds those options fresh, through the one builder function its kind provides
(ODC-D6); the kind itself (name, instructions, threshold, enabled) is declared in its domain's `registry.yaml`.

Inside, a hexagonal core (ODC-D2) replaces option ids by keys `k1..kn`, clips the text, and asks the `ChoiceModel`
port for probabilities. The adapter is chosen by config through `bind()`: Clef on Cloudflare Workers AI first
(ODC-D4), Jev later, a fake in tests. The core validates every answer (choice offered, probabilities over offered
keys, sum near 1, choice on top), computes `p_top` and `margin`, and compares to the kind's threshold: `Chose`
above it, `Unsure` below it (with the runner-up), `NoDecision{reason}` when the model is off, slow, unreachable or
invalid. Every call writes one append-only log record (job, kind, adapter, choice, p, margin, latency, state hash;
never text, options or key). The caller handles `Unsure` and `NoDecision` the way it does today: the live
session judges or asks the person, and its final pick is logged beside the model's (ODC-D3), which is what later
measures whether a model can be trusted further.

The first callers (ODC-D5): `fgos-clarifying` at secretary intake asks `domain` and `intent` in one call and keeps
its own rewrite and question writing; a head started for an item with no domain asks `domain` before it starts.
Clef's credentials are multica's, carried by the secrets component (ODC-D7).

```mermaid
flowchart LR
  clar["fgos-clarifying (secretary intake)"] -->|"job, state, questions"| choose["choose: core"]
  head["head start without a domain"] --> choose
  reg[("domains/*/registry.yaml: kinds")] -.-> choose
  choose -->|"keys, clipped state"| port{{"ChoiceModel port"}}
  port --> clef["Clef adapter: Workers AI"]
  port -.later.-> jev["Jev adapter"]
  port -.tests.-> fake["fake adapter"]
  sec[("packages/secrets")] -.token.-> clef
  choose -->|"one record per call"| log[("decision log, append-only")]
  choose -->|"Chose / Unsure / NoDecision"| clar
  clar -->|"Unsure: session judges or asks; final pick logged"| log
```

## 7. Danh mục hạng mục / task {#tasks}

### Task: choice component {#task-choice-component}

One plan, one new component (declare with `fgos coding authority declare` at plan time; authorized by the scope of
q-3dnydxhnaf). Goal and shape: §6; decisions ODC-D1..D7. Port source: multica `server/internal/triage/clef.go`,
`clef_test.go`, `eval_test.go`, and the `suggest.go` option builder pattern, in
`/home/vantt/project/multica/vantt/patches/0007-triage-suggest.patch` (owner's own code), ported to Rust.

Left to the planner: which Event Store stream holds the decision log (L1/L3); whether the secret is machine-level
or per project (the secrets source is per project today; never assume an install level); where shared kinds live
in core; the exact config key for the per-kind adapter and switch (`core/config-standard` + `core/config-schema`);
a doctor row for the Clef dependency (warn when unconfigured, never fail).

Acceptance criteria (marks approved by the owner, 2026-12-20):

1. `[core]` `choose` and the `ChoiceModel` port exist as specified in ODC-D1/D2, with unit tests over a fake
   adapter: validation rejects each malformed answer class, threshold gives `Chose`/`Unsure`, every failure gives
   `NoDecision{reason}`.
2. `[core]` The Clef adapter calls Workers AI with multica's wire shape, keeps its safety rules (ODC-D4) and reads
   its two values only through `packages/secrets` with itself as the only consumer; a fake-server test covers
   success, timeout, HTTP error and malformed answer.
3. `[core]` Every call writes one append-only decision record without text, options or key; the caller's final
   pick can be appended against it.
4. `[core]` `fgos-clarifying` asks `domain` and `intent` in one `choose` call and uses a sure answer; `Unsure` or
   `NoDecision` keeps today's behaviour.
5. `[core]` A head started for an item with no domain gets a domain fact from a sure `domain` answer, and none
   otherwise (`apps/fgos/src/wiring/head_session/start.rs:126`).
6. `[debt-ok]` Kinds `domain` and `intent` are declared in the registries (ODC-D6) and a new kind needs no code
   change; proven by a test fixture kind.
7. `[core][live-proof: owner]` An opt-in live eval over backlog rows whose domain is known reports right / wrong /
   silent for `domain` at the 0.6 threshold; it runs only with the owner's credentials in place.

Draft verify: `cargo test -p <choice crate>`; `fgos coding test run --base <branch point>`; the live eval by hand
with its opt-in variable set.
