---
id: ds-43hlqp2ymv
title: "Startup-token metric: where to measure each agent session's first-turn input tokens, per persona, agent CLI and source"
status: settled
source:
  - p-r6jn7tmawe
created: 2026-12-21
---

discussion: settled

## Hand-off

- **Outcome:** a measure of the input tokens every Claude Code session holds when it makes its first model call. It is reported per persona and per agent CLI, with uncached, cache-read and cache-write tokens apart, and readable through `fgos metrics query`. A recorded baseline comes from the transcripts already on disk. This is step 1 of goal `p-y7lompzyli` (Done-when (1)), and later token-cutting steps re-measure against the same baseline.
- **Constraints:**
  - The measure is a query-time projection over transcripts, owned by the `observe` component (`fgos coding authority locate`: `observe`, T3-event). No writer runs at session start, no hook is added, and no hook config changes (ST-D1).
  - The first turn is the session's earliest model call. Total = `input + cache_read + cache_creation`, from the provider's own numbers. The first user message's size is recorded beside it, never guessed away (ST-D2).
  - The split by source is exact only for the total. The fgOS-composed part comes from `fgos.start.context` bytes and is marked estimated. The rest is an unattributed remainder. There is no per-start count-tokens call (ST-D4).
  - Only Claude Code is covered now. Other CLIs have no records and follow in row `p-by7livlrl6` (ST-D3).
  - Reuse what exists: the scan in `packages/observe/rust/src/sources/claude_transcripts.rs`, the `gen_ai.usage.*` measure names of `fgos.session.usage`, and the persona already in the `fgos.start.context` facts attr. One door: extend the transcript source and do not build a second scanner (design principle 1).
  - The baseline is read from history. No live head is staged for it (ST-D5).
- **Non-goals:** readers for Codex, omp, pi and agy (row `p-by7livlrl6`). Any cut to startup tokens (goal Done-when (2) to (4)). An exact split of the CLI's own system prompt, tool or MCP schemas or skill catalog. A per-persona budget, which the owner approves later with the baseline in hand. Advised row `p-32aibvgmma` (unrelated Git provenance).
- **Acceptance criteria:**
  1. [core] A declared Observe kind for the first turn (working name `fgos.session.first_turn`) returns one record per Claude Code session: model, the three token parts, their total and the first user message's bytes. Its owning test reads a fixture transcript.
  2. [core] Each record carries the session's persona (`plain` when it has none) and agent CLI `claude-code`, joined by session id. The planner first verifies that the `fgos.start.context` record's subject is the started session's own id and not the composing process's (`apps/fgos/src/wiring/start_context.rs:436-439`), and fixes the join if it is not.
  3. [core] A named query definition (`*.query.json`, versioned) reports per persona: first-turn total (cached and uncached apart), the fgOS-composed estimate and the unattributed remainder.
  4. [core] A baseline report under the plan directory, produced by that definition over the existing transcripts, lists every persona seen with its sample size.
  5. [core] The goal row's note or the Observe spec names the kind and the definition, so step 2 of the goal re-measures with the same query.
- **Open points that block only part:** none. The check on the start record's session id is the planner's first step, in criterion 2.
- **Source ids:** `p-r6jn7tmawe` (this work), `p-y7lompzyli` (goal), `p-by7livlrl6` (follow-up for the other CLIs).

discussion: settled

## 1. Trạng thái hiện tại

**Settled 2026-12-21.** The owner agreed to the shape. Ready for a planner; see the hand-off at the top.

- Round 1 (shaper `head:shaper-startup-tokens`): scouted the source and turned "a writer at session start" into a transcript projection. Asked CLI coverage as `q-avogfllamt`.
- Round 2: the owner answered in chat with Claude only for now (`q-avogfllamt` cancelled with that answer as its reason). Follow-up row `p-by7livlrl6` opened for the other CLIs. The shaper restated the proposals and asked whether an exact total with an estimated split is enough.
- Round 3: the owner said "đồng ý". ST-D1 to ST-D5 minted. Settled.

## 2. Mục tiêu & đề bài

Goal `p-y7lompzyli` asks that every agent start with as few tokens as possible. Its first Done-when step is a measure: the tokens a session holds after startup and before its first task turn (the provider's first-turn input tokens, cached and uncached shown apart), per persona and per agent CLI, through fgos metrics, with a baseline recorded first. Row `p-r6jn7tmawe` is that first step, and it adds a split by source (instructions, skill catalog, tool schemas, hook output). No startup-token number is on file today. The only earlier figure is `plans/261122-1946-agent-start-context/reports/start-token-table.md` (2026-11-27), which counted composed bytes divided by 4, not provider tokens, and did not start live sessions. This discussion settled where the number comes from, how persona and CLI attach to it, how far the source split honestly goes, and which CLIs the first baseline covers.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence / note |
|---|---|---|---|
| S1 | Where the number comes from | **Settled ST-D1** | The provider's first-turn usage exists only after the first model response, so a writer at session start cannot know it. Every Claude transcript message carries `input_tokens`, `cache_read` and `cache_creation` (`packages/observe/rust/src/sources/claude_transcripts.rs:165`). Observe already serves query-time projections from transcripts (`transcript_records.rs`, kind `fgos.session.usage`; `docs/platform/observe/spec.md` § Record contract v2, "Nguồn của truy vấn"). The first turn uses the same scan, needs no hook, and gives cached and uncached apart. |
| S2 | What counts as "first turn" | **Settled ST-D2** | Total of the first model call. For a head it includes the opening (persona brief, about 14 KB per the 11-27 table), which is real startup cost. For a plain session it includes the user's task text, so that message's size is recorded beside the total. |
| S3 | How persona and agent CLI attach | **Settled in shape; one fact for the planner (criterion 2)** | Identity record: `ids.cliSession {source, id}` and `ids.head {persona, ...}` (`docs/platform/identity/spec.md:118`). The start record carries persona in its `facts` attr (`apps/fgos/src/wiring/start_context.rs:349-356`), which survives after the session ends. Its subject is `resolve_current()` at compose time (`:436-439`), which for a head composed by the supervisor may not be the head's own id. |
| S4 | Split by source | **Settled ST-D4 (owner agreed round 3)** | The provider returns one input number per call. fgOS already measures what it composes, in bytes (`packages/agent-start-context/rust/observe-kinds.json`). The CLI's system prompt, tool and MCP schemas and the skill catalog are not composed by fgOS, so they form the unattributed remainder. A per-start count-tokens call was rejected: it needs the network, is provider-specific and costs money on every start. |
| S5 | Which agent CLIs the baseline covers | **Settled ST-D3 (owner, round 2)** | Claude Code only now. Codex (`~/.codex/sessions`, newest folder `2026/11`), omp (October sessions), pi (none) and agy (not found) follow in `p-by7livlrl6`. |
| S6 | Baseline without staged live starts | **Settled ST-D5** | The projection reads history: every start since the transcripts began is on disk. The 11-27 report could not start live heads safely, and this avoids that. |
| S7 | Fast-lane claim refused `deviation-why-required` (advised row `p-32aibvgmma`) | **Not this discussion** | That row is about Git fetch-mapping provenance and is unrelated. The planner should not inherit it. |
| S8 | Shaper cannot run `fgos metrics query` | **Friction, recorded** | No head-permission row for that read under persona shaper. The window opened owner question `q-i6nllnq736`, which was cancelled. Friction `rnd:1c18b7daf3f8823889ed6e5599b9963f`. Real records were not sampled, and the evidence above comes from source. |

## 4. Quyết định đã chốt

| D-ID | Decision | Date | Source |
|---|---|---|---|
| ST-D1 | **The startup-token measure is a query-time Observe projection over transcripts, not a writer.** The row's "writer on session start" is replaced: provider first-turn tokens exist only after the first reply. No hook is added and hook config does not change. Owner: the `observe` component. | 2026-12-21 | Proposed round 1, held round 2, owner "đồng ý" round 3; §3 S1 |
| ST-D2 | **First turn = the session's earliest model call.** Total = uncached + cache-read + cache-write, from the provider. The first user message's bytes are recorded beside it so task text can be subtracted for plain sessions. | 2026-12-21 | Proposed round 1, held round 2, owner "đồng ý" round 3; §3 S2 |
| ST-D3 | **Claude Code only for now.** The other CLIs follow on the same shape in row `p-by7livlrl6`. | 2026-12-21 | Owner in chat, round 2 ("trước mắt với Claude là đủ, làm ổn trên đó trước thì những thứ khác dựa vào đó mà làm theo"), Q1 `q-avogfllamt` option C; §3 S5 |
| ST-D4 | **Split by source: exact total, estimated fgOS-composed part, unattributed remainder.** No per-start count-tokens call. A finer split of the remainder is a later, separate choice. | 2026-12-21 | Proposed round 1, owner "đồng ý" round 3; §3 S4 |
| ST-D5 | **The baseline is read from existing transcripts** through a named query definition. No staged live starts. | 2026-12-21 | Proposed round 1, held round 2, owner "đồng ý" round 3; §3 S6 |

## 5. Q&A log

- 2026-12-21 round 1 (shaper): scouted Observe transcript sources, the `fgos.start.context` record, the Identity record and the CLI session folders on this machine. Proposed a transcript projection in place of a session-start writer (S1), an exact-total / estimated-parts split (S4) and a baseline read from history (S6). Asked S5 (CLI coverage) as `q-avogfllamt`. Note: the question door refused a `deadline` on a discussion-stage question (`question-unclear`), so the default was stated as "at settle".
- 2026-12-21 owner: "mục tiêu thảo luận này nhằm đạt được việc gì". Shaper explained: settle how to measure each session's startup tokens per persona and CLI, as step 1 of goal `p-y7lompzyli`, so later cuts are measured against a real baseline.
- 2026-12-21 owner (live chat, on Q1 `q-avogfllamt`): "anh nghĩ trước mắt với Claude là đủ, làm ổn trên đó trước thì những thứ khác dựa vào đó mà làm theo." Recorded as option C. The shaper cancelled the question with the answer as its reason (`answer-not-owner` refuses an agent recording it), and opened follow-up row `p-by7livlrl6` for Codex, omp, pi and agy.
- 2026-12-21 shaper: restated S1, S2 and S6 as decisions it would take, and asked whether an exact total with an estimated fgOS-composed part and an unattributed remainder is enough to know where to cut. Owner: "đồng ý".

## 6. Thiết kế đã chốt {#design}

Every Claude Code session writes a transcript. Each model call in it carries the provider's usage: uncached input, cache-read and cache-write tokens. The startup cost of a session is the input of its first model call, because that call holds everything the CLI and fgOS loaded before any work happened: the CLI's own system prompt, tool and MCP schemas, the skill catalog, AGENTS.md and the effective instructions, hook output, and the first message (a head's opening, or a plain user's task).

Observe already turns these transcripts into records at query time (`fgos.session.usage`). The new kind is computed by the same scan: for each session, its earliest usage message becomes one first-turn record. The record carries the model, the three token parts and their total, and the size of the first user message. Nothing is written when a session starts, and nothing waits for one. Asking the question is what produces the number.

Persona and agent CLI attach through the session id. The `fgos.start.context` record fgOS writes when it composes a start already holds the persona in its facts and the bytes fgOS composed. The Identity record holds the CLI session and the head's persona for a live session. A session with no persona is `plain`. The planner first confirms that the start record names the started session's own id.

The split by source is honest about its limits. The total is exact. The fgOS-composed part is the start record's bytes ÷ 4, marked estimated. The remainder (what the CLI loads on its own) stays unattributed. A named, versioned query definition groups all of this per persona. Run once over the transcripts already on disk, it gives the baseline, and the goal's later steps re-run the same definition to show progress.

Only Claude Code is read now. The other agent CLIs get their own transcript reader on the same kind in row `p-by7livlrl6`.

```mermaid
flowchart LR
  T1[Claude Code transcript] --> P[first-turn projection<br/>earliest usage per session]
  T2[Codex, omp, pi, agy<br/>row p-by7livlrl6] -.-> P
  S[fgos.start.context<br/>persona fact + composed bytes] --> J[join by session id]
  I[Identity record<br/>cliSession + head persona] --> J
  P --> J --> Q[named query definition<br/>per persona: total, cached/uncached,<br/>composed estimate, remainder]
  Q --> B[baseline report]
```

## 7. Danh mục hạng mục / task {#tasks}

### First-turn startup-token measure for Claude Code {#task-first-turn-measure}

- **Goal:** acceptance criteria 1 to 5 of the hand-off.
- **§6 excerpt:** the earliest usage message per session from the Claude transcript scan becomes one first-turn record. It is joined to persona and CLI by session id and grouped per persona by a named query definition that gives the baseline.
- **D-IDs:** ST-D1, ST-D2, ST-D3, ST-D4, ST-D5.
- **Siblings:** `p-by7livlrl6` (other CLIs) depends on this one. Goal `p-y7lompzyli` steps 2 to 4 use its definition.
- **Draft verify:** `cargo test -p fgos-observe first_turn`, then `fgos coding test run --base <branch point>`. The baseline is produced with `npm run fgos:dev -- metrics query --def <definition file>`.
