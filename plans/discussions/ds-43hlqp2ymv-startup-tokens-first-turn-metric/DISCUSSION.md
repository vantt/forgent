---
id: ds-43hlqp2ymv
title: "Startup-token metric: where to measure each agent session's first-turn input tokens, per persona, agent CLI and source"
status: open
source:
  - p-r6jn7tmawe
created: 2026-12-21
---

discussion: open

## 1. Trạng thái hiện tại

Opened 2026-12-21 for backlog row `p-r6jn7tmawe` (goal `p-y7lompzyli`, Done-when (1)), which the fast-lane lead withdrew as not small (plan `261221-1636-fast-p-r6jn7tmawe`). The owner chose to send it to a shaper.

Round 1 (2026-12-21, shaper `head:shaper-startup-tokens`) scouted the source and changed the shape of the question:

- **Proposed, not yet a D-ID:** the measure is a read-side Observe projection over each agent CLI's own transcript (the first model call's usage), served by `fgos metrics query`. It needs no writer, no session-start hook and no hook-config change. This is the same kind of source as `fgos.session.usage`. See §3 rows S1 to S3.
- **Proposed, not yet a D-ID:** the split by source is exact only for the total. The parts fgOS composes itself (instruction blocks, outside-tool text) are already measured in bytes by `fgos.start.context`. Everything else (the CLI's own system prompt, tool and MCP schemas, the skill catalog) is reported as an estimated or unattributed remainder, never as an exact number. See §3 row S4.
- **Answered by the owner (Q1, 2026-12-21, option C):** Claude Code only for now. Make it work well on Claude first; the other CLIs follow later on the same shape, through follow-up row `p-by7livlrl6` (depends on `p-r6jn7tmawe`). `q-avogfllamt` is cancelled with that answer as its reason, because the store takes an answer only from the owner's own process.
- **Open, for the planner to verify:** whether the start record's session id is the same id as the transcript's session (§3 row S3).

## 2. Mục tiêu & đề bài

Goal `p-y7lompzyli` asks that every agent start with as few tokens as possible, and its first Done-when step is a measure: the tokens a session holds after startup and before its first task turn (the provider's first-turn input tokens, cached and uncached shown apart), per persona and per agent CLI, through fgos metrics, with a baseline recorded first. Row `p-r6jn7tmawe` is that first step, and it adds a split by source (instructions, skill catalog, tool schemas, hook output). Today no startup-token number exists on file. The only earlier figure is `plans/261122-1946-agent-start-context/reports/start-token-table.md` (2026-11-27), which counted composed bytes divided by 4, not provider tokens, and did not start live sessions. This discussion settles where the number comes from, how persona and CLI attach to it, how far the source split can honestly go, and which CLIs the baseline covers. The measure must be cheap enough that every later token-cutting step (goal Done-when (2) to (4)) can be re-measured against the same baseline.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence / note |
|---|---|---|---|
| S1 | Where the number comes from | **Proposed: transcript projection, no writer** | The provider's first-turn usage exists only after the first model response, so a "writer at session start" cannot know it. Every Claude transcript message already carries `input_tokens`, `cache_read`, `cache_creation` (`packages/observe/rust/src/sources/claude_transcripts.rs:165`). Observe already serves query-time projections from transcripts (`transcript_records.rs`, kind `fgos.session.usage`) and the spec lists transcripts as a query source (`docs/platform/observe/spec.md` § Record contract v2, "Nguồn của truy vấn"). A first-turn kind is the earliest usage message per session, which is the same scan. It needs no hook, so the hook-config change the lead feared goes away. Cached and uncached come apart for free. |
| S2 | What counts as "first turn" | **Proposed** | The first model call's full input = `input + cache_read + cache_creation`. For a head that call includes the opening (persona brief, about 14 KB per the 11-27 table), which is real startup cost. For a plain session it includes the user's first message, which is task text, not startup. Proposal: record the first user message's size beside the total so a reader can subtract it; do not guess it away. |
| S3 | How persona and agent CLI attach | **Proposed; one fact to verify** | The Identity record holds `ids.cliSession {source, id}` and `ids.head {persona, name, gen}` per session (`docs/platform/identity/spec.md:118`). The start record `fgos.start.context` carries the persona in its `facts` attr (`apps/fgos/src/wiring/start_context.rs:349-356`). **To verify (planner):** the start record's subject is `resolve_current()` at compose time (`start_context.rs:436-439`). For a head composed by the supervisor, that may be the supervisor's id and not the new head's id, which would break the join. Workers take persona from their run assignment. A plain session has no persona and is reported as `plain`. |
| S4 | Split by source | **Proposed: exact total, estimated parts** | The provider returns one input number per call, so no transcript can split it. fgOS already measures what it composes, in bytes (`fgos.start.context.bytes`, `block_count`, `outside_*_bytes`, `packages/agent-start-context/rust/observe-kinds.json`). The skill catalog, tool and MCP schemas and the CLI's own system prompt are not composed by fgOS. Proposal: report `exact total` = provider number; `fgOS-composed` = start-record bytes ÷ 4, marked estimated; `remainder` = total − composed, unattributed. Rejected for now: a per-start count-tokens call to the provider, because it is a network call, provider-specific and costs money on every start. |
| S5 | Which agent CLIs the baseline covers | **Owner answered (Q1, option C): Claude Code only now; the other CLIs answer `unmeasured: no-source` and follow in row `p-by7livlrl6`** | Each CLI needs its own transcript reader. Present on this machine: Claude (all current heads), Codex (`~/.codex/sessions`, newest folder `2026/11`), omp (`~/.omp/profiles/*/agent/sessions/*.jsonl`, October). pi has no sessions; agy was not found. The goal's Done-when (1) says "per agent CLI" and is core, so covering fewer CLIs now narrows an owner criterion and is the owner's call. |
| S6 | Baseline without "real starts per persona" | **Proposed** | A projection reads history: every head start since the transcripts began is already on disk, so the baseline needs no staged live starts (the 11-27 report could not start live heads safely). The baseline is a named query definition run once on the activated release and saved as a report. |
| S7 | Fast-lane claim refused `deviation-why-required` (advised row `p-32aibvgmma`) | **Not this discussion** | That row is about Git fetch-mapping provenance; it looks unrelated to this metric. The planner should not inherit it. |
| S8 | Shaper cannot run `fgos metrics query` | **Friction, recorded** | The head window has no permission row for that read under persona shaper and opened owner question q-i6nllnq736, which was cancelled. Friction `rnd:1c18b7daf3f8823889ed6e5599b9963f`. Real start records were not sampled; the evidence above comes from source. |

## 4. Quyết định đã chốt

None yet. S1, S2, S4 and S6 are proposed in round 1 and become D-IDs only if they hold through the next round.

## 5. Q&A log

- 2026-12-21 round 1 (shaper): scouted Observe transcript sources, the `fgos.start.context` record, the Identity record and the CLI session folders on this machine. Proposed a transcript projection in place of a session-start writer (S1), an exact-total / estimated-parts split (S4) and a baseline read from history (S6). Asked S5 (CLI coverage) as `q-avogfllamt`. Note: the question door refused a `deadline` on a discussion-stage question (`question-unclear`), so the default is stated as "at settle".

- 2026-12-21 owner (live chat, on Q1 `q-avogfllamt`): "anh nghĩ trước mắt với Claude là đủ, làm ổn trên đó trước thì những thứ khác dựa vào đó mà làm theo." Recorded as option C. The shaper cancelled the question with the answer as its reason (`answer-not-owner` refuses an agent recording it), and opened follow-up row `p-by7livlrl6` for Codex, omp, pi and agy.

## 6. Thiết kế đã chốt {#design}

Not settled yet. Working shape after round 1:

```mermaid
flowchart LR
  T1[Claude transcript] --> P[first-turn projection<br/>earliest usage per session]
  T2[other CLIs: unmeasured now<br/>row p-by7livlrl6] -.-> P
  I[Identity record<br/>cliSession + head persona] --> J[join by session id]
  S[fgos.start.context<br/>composed bytes + persona fact] --> J
  P --> J --> Q[fgos metrics query<br/>named baseline definition]
```

## 7. Danh mục hạng mục / task {#tasks}

None yet.
