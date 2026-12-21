---
id: p-y7lompzyli
title: An agent starts with the fewest tokens possible, and the instructions it is given are small, complete and exact
status: proposed
area: instructions
workType: goal
goalRank: 4
strategicTheme: GA
reviewed: 2026-12-21
active: true
created: 2026-12-21
createdBy: agent:claude-zvs2@fg-server
---

# Why

Every head, worker and plain session pays its startup tokens before it does any work: the always-loaded instruction block, the skill catalog, tool schemas and hook output. That cost is paid on every start and every rotation, it slows the first useful turn, and it crowds the context the real task needs. The owner set this as a high-priority goal on 2026-12-21. Industry practice is progressive disclosure: always-loaded text holds only what every task needs, skill and tool bodies load when triggered, and the first-turn token count is measured, not guessed.

# Done when

(1) A measure records the tokens a session holds after startup and before its first task turn (the provider's first-turn input tokens, cached and uncached shown apart), per persona and per agent CLI, through fgos metrics; the baseline is recorded first. (2) On the activated release the post-startup tokens of every persona are at most half of that baseline, and under an absolute per-persona budget the owner approves with the baseline. (3) Always-loaded instructions follow progressive disclosure: only rules every task needs stay always-loaded, the rest is a one-line pointer to a document read when it applies; no rule appears twice across AGENTS.md, effective instructions, hooks and skills. (4) Completeness and exactness are proved, not assumed: a check that each rule dropped from always-loaded text is still reachable by its pointer, and a sample task per persona behaves the same before and after. Each criterion is core.

# Notes

Scope: AGENTS.md and the generated effective instructions, the skill catalog descriptions, session-start hook output, per-persona instruction sets, tool and MCP schema loading. Start with the measure (step 1), because no startup token number exists on file today. Related existing rows: search `fgos backlog query suggest` after recording. Owner's rank request: between goal ranks 3 and 5.
