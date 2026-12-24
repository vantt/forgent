---
id: ds-fsdghsuupt
title: "Discovery: Render the fixed part of each agent start context to a digest-named file and inject it at start; long situational rules load by path (context engine, priority P1; source: owner via Miu, 2026-11-27 23:2x)"
status: open
source:
  - p-yrhsr6wf7v
created: 2026-12-24
case: wf-run-1798132112212-cd27d698
---

# Discovery: Render the fixed part of each agent start context to a digest-named file and inject it at start; long situational rules load by path (context engine, priority P1; source: owner via Miu, 2026-11-27 23:2x)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The composer, delivery path and rule set are located, but the repository does not decide between injecting a digest-named file, loading long rules by path, both, or keeping the current opening. The item reserves that choice for a discussion that first takes measurements, and none of them was found.

**Open: the missing point**

> Which option to take, and which fgOS rules must stay inline. The item requires these measurements before the choice: compose time, real tokens and cache-hit rate of a live head start before and after, and how often each persona needs each situational rule. None was found, and the start record carries no compose duration. Shaping must also settle how a rule is marked inline, and whether injection means changing delivery, since today the opening is typed into the pane.

**Evidence**

> plans/backlog/p-yrhsr6wf7v-render-the-fixed-part-of-each-agent-start-context-to-a-file-and-inject-it.md:24 - Done-when requires the discussion to measure first, before an option is chosen; line 30 says the item needs a shaper
> apps/fgos/src/wiring/head_session/start.rs:1092 - a head opening is composed at start and joined into one string
> apps/fgos/src/wiring/unit_run_host/session_attempt.rs:5 - a terminal pane is typed the opening verbatim
> packages/agent-start-context/rust/src/head.rs:43 - the session name line is the second block, after the persona, so the fixed text is not one contiguous prefix
> packages/agent-context-engine/contracts/effective-rules.v1.json:112 - load inline|skill|off is defined for held outside units only; fgOS rules carry no inline or by-path mark
> packages/agent-start-context/rust/src/compose.rs:124 - only rules of kind law are marked required; dispatch, run door, driver discipline, gateway and capability routing are kind procedure
> AGENTS.md:551 - outside text is already loaded by path through a one-line pointer, which is prior art for the load-by-path option
> apps/fgos/src/wiring/start_context.rs:383 - the fgos.start.context record measures bytes, not compose duration; records in .fgos/observe/records show head openings of about 14 to 22 KB
> packages/observe/rust/src/sources/claude_transcripts.rs:41 - transcript collection reads cache_read_input_tokens, so a cache-hit rate can be obtained
> plans/261122-1946-agent-start-context/reports/start-token-table.md:12 - the existing token table started no live head; it estimates tokens as bytes / 4

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Render the fixed part of each agent start context to a digest-named file and inject it at start; long situational rules load by path (context engine, priority P1; source: owner via Miu, 2026-11-27 23:2x)
> 
> 
> # Why
> 
> Each head start composes its opening again with `fgos internal start-context compose` and prints it into the session (about 14 to 15 KB). Rules used rarely (dispatch, capability routing, run door, driver discipline, gateway, domain doctrine) ride in every opening. The owner asked whether to render per-context text to files first and either inject it or only point to it by path. Miu's view, on reasoning only and not measured: render the fixed part once per (persona, context, digest of `.fgos/instructions/effective/rules.json`), inject it, and load long situational rules by path.
> 
> # Options to decide in the discussion
> 
> - **Inject a rendered file:** the fixed opening is read from a file named by its digest; the per-session part (handoff, name, question) is appended at start. Gain: a stable prompt prefix (provider prompt cache), a snapshot that can be checked before a session runs, and the `fgos.start.context` record pointing at the exact file.
> - **Load by path:** long rules used only for one kind of work stay out of the opening, which carries one line with the path and when to read it. Risk: the agent may not read it, and each read costs a tool call, so authority, safety and role-boundary rules must stay inline.
> - **Keep as is.**
> 
> # Done when
> 
> - The discussion measured first: start time of a compose, token and cache-hit rate of a start before and after on a live head, and per rule how often agents of that persona needed it (see `p-oisgk74z6a`).
> - The chosen option: rendered files are generated from `core/instructions/` and the other sources, never edited by hand, named by digest, and checked against the sources by `fgos internal context-engine check`; one source of truth (L10).
> - Rules that must always be present stay inline; a test shows a rule marked inline is never moved behind a path.
> 
> # Notes
> 
> Related: `p-oisgk74z6a` (measures the effect after release), plan `261122-1946-agent-start-context` (the composer and its token table). Needs a shaper before a planner because it changes how context is composed.

**Open point**

> Which option to take, and which fgOS rules must stay inline. The item requires these measurements before the choice: compose time, real tokens and cache-hit rate of a live head start before and after, and how often each persona needs each situational rule. None was found, and the start record carries no compose duration. Shaping must also settle how a rule is marked inline, and whether injection means changing delivery, since today the opening is typed into the pane.

Source: p-yrhsr6wf7v
