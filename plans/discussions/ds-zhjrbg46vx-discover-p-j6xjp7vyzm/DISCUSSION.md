---
id: ds-zhjrbg46vx
title: "Discovery: Entry persona: a user who opens a session in an fgOS project always lands on one predefined agent, by default the secretary Miu (core; source: owner via the agent-start-door shaper, 2026-11-22 17:35)"
status: open
source:
  - p-j6xjp7vyzm
created: 2026-12-24
case: wf-run-1798130761511-0c19934c
---

# Discovery: Entry persona: a user who opens a session in an fgOS project always lands on one predefined agent, by default the secretary Miu (core; source: owner via the agent-start-door shaper, 2026-11-22 17:35)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Already in place: `fgos session start <persona> --name <name>` starts a head or focuses the live holder of the role, and `startContext.entryPersona` defaults to `secretary`, which a hand-opened Claude session uses only as context (no seat, no grant). The UX flow on top of this was split out on purpose and has not been shaped.

**Open: the missing point**

> Product choices for shape: (1) the entry command: document `fgos session start secretary --name <fixed name>` as it is, or add a shorter command, and which head name it uses; (2) how a user in an ordinary terminal reaches the pane, since fronting only focuses a herdr tab, and what happens without herdr; (3) what a plain `claude` in the project should do (the owner's wish is that anyone opening a session lands on Miu, while today it stays an unseated, unconfined session): point to the entry command, launch it, or only carry context; (4) what Miu shows in a project with few or no plans, which neither her skill nor the discussion states.

**Evidence**

> plans/backlog/p-j6xjp7vyzm-entry-persona-a-new-session-lands-on-one-predefined-agent.md:18 - Done when asks a shaped discussion to state the entry command, how it fronts or starts the secretary, and what a few-plans project sees.
> plans/discussions/ds-2d55ty37zz-agent-start-door-and-context-seam/DISCUSSION.md:79 - P13: owner idea; the entry is only said to 'point to' an fgOS command; the UX flow is a separate item.
> plans/discussions/ds-2d55ty37zz-agent-start-door-and-context-seam/DISCUSSION.md:308 - that discussion keeps only the seam's entryPersona input.
> plans/261122-1946-agent-start-context/phase-10-hand-opened-hook.md:37 - a hand-opened session composes with the entry persona; no seat or grant is created; the P13 UX flow is out of scope.
> plans/261122-1946-agent-start-context/phase-10-hand-opened-hook.md:67 - until rules carry when: facts the hand-opened hook selects nothing beyond AGENTS.md (state recorded 2026-11-27).
> core/config-standard/startContext.yaml:6 - entryPersona: secretary.
> apps/fgos/src/wiring/head_session/start.rs:670 - a live role is fronted, never started twice; otherwise the head is placed.
> apps/fgos/src/wiring/head_session/start.rs:1056 - a head is always seated with herdr present, in its pane invocation, never headless.
> packages/terminal-control/rust/src/driver/herdr.rs:925 - focus is `herdr tab focus`; it does not attach the caller's terminal.
> docs/platform/session-host/spec.md:102 - the secretary's bypass mode is legal only inside its required sandbox.
> core/skills/fgos-secretary/SKILL.md:34 - the start ritual covers questions, mail and supervisor health; nothing about a greeting or a project with few plans.

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Entry persona: a user who opens a session in an fgOS project always lands on one predefined agent, by default the secretary Miu (core; source: owner via the agent-start-door shaper, 2026-11-22 17:35)
> 
> 
> # Why
> 
> The owner decided at 17:35 in the agent-start-door shaper chat that anyone who opens a session in an fgOS project lands on one predefined agent, by default Miu, who coordinates or starts the other agents herself, even in a project with few plans. Facts the shaper recorded: there is one holder per role (Session Host spec 8.1 fronts the live holder); heads run confined and the secretary's bypass is legal only in the sandbox. So the entry is likely an fgOS command that starts or fronts the real Miu, not a plain `claude`.
> 
> # Done when
> 
> A shaped discussion states the entry command, how it fronts or starts the secretary, and what a project with few plans sees. Seed: `plans/discussions/ds-2d55ty37zz-agent-start-door-and-context-seam/DISCUSSION.md`, row P13 and the Q&A log at 17:45.
> 
> # Notes
> 
> The seam part (the composer takes an `entryPersona`) stays in `ds-2d55ty37zz`. Relayed by that shaper; the secretary has not read the owner's words directly.

**Open point**

> Product choices for shape: (1) the entry command: document `fgos session start secretary --name <fixed name>` as it is, or add a shorter command, and which head name it uses; (2) how a user in an ordinary terminal reaches the pane, since fronting only focuses a herdr tab, and what happens without herdr; (3) what a plain `claude` in the project should do (the owner's wish is that anyone opening a session lands on Miu, while today it stays an unseated, unconfined session): point to the entry command, launch it, or only carry context; (4) what Miu shows in a project with few or no plans, which neither her skill nor the discussion states.

Source: p-j6xjp7vyzm
