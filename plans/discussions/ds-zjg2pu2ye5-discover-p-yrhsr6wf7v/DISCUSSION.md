---
id: ds-zjg2pu2ye5
title: "Discovery: Render the fixed part of each agent start context to a digest-named file and inject it at start; long situational rules load by path (context engine, priority P1; source: owner via Miu, 2026-11-27 23:2x)"
status: open
source:
  - p-yrhsr6wf7v
created: 2026-12-24
case: wf-run-1798132172114-77a607e1
---

# Discovery: Render the fixed part of each agent start context to a digest-named file and inject it at start; long situational rules load by path (context engine, priority P1; source: owner via Miu, 2026-11-27 23:2x)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A token baseline now exists and the composer's current shape is known, but the item leaves the choice (inject a digest-named file, load long rules by path, or keep as is) to a discussion, and no code or contract today marks an fgOS rule as inline-only or by-path.

**Open: the missing point**

> (1) Which option, or combination, and which rules may leave the opening; authority, safety and role-boundary rules must stay inline. (2) The measurements the item requires: compose time, cache-hit rate of a start before and after on a live head (the after value needs a trial), and how often each persona needs each rule; no record of compose time or per-rule need was found. (3) Whether this row stays separate from p-klgucqjubr, which also covers progressive disclosure of always-loaded instructions.

**Evidence**

> plans/backlog/p-yrhsr6wf7v-render-the-fixed-part-of-each-agent-start-context-to-a-file-and-inject-it.md:18 - the item heads its three choices 'Options to decide in the discussion' and requires the discussion to measure first
> plans/261221-1732-startup-tokens-first-turn-metric/reports/baseline-startup-tokens.md:38 - first turn is about 61k to 72k tokens per persona, of which the composed fgOS part is an estimated 3k to 4.4k
> packages/agent-start-context/rust/src/compose.rs:94 - selects() places an fgOS rule inline or skips it; only a held outside unit can be placed as a skill line
> docs/platform/agent-start-context/spec.md:106 - a skill line (one line naming the job and the held path) is placed only by a setup start into AGENTS.md
> packages/agent-start-context/rust/src/head.rs:36 - the per-session name line is placed before the rule blocks, so the opening has no stable prefix past the persona
> plans/261122-1946-agent-start-context/reports/start-token-table.md:51 - the six orchestration rules add about 12 KB to each head opening
> apps/fgos/src/wiring/session_rotation_hook.rs:373 - hand-opened sessions get the composed text as SessionStart hook output; in this run the CLI saved that 11.8 KB to a file and showed only a 2 KB preview (observed once)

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

> (1) Which option, or combination, and which rules may leave the opening; authority, safety and role-boundary rules must stay inline. (2) The measurements the item requires: compose time, cache-hit rate of a start before and after on a live head (the after value needs a trial), and how often each persona needs each rule; no record of compose time or per-rule need was found. (3) Whether this row stays separate from p-klgucqjubr, which also covers progressive disclosure of always-loaded instructions.

Source: p-yrhsr6wf7v
