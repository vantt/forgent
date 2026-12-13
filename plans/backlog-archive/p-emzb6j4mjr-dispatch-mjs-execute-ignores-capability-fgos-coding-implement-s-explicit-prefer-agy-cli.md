---
id: p-emzb6j4mjr
title: "dispatch.mjs execute ignores capability fgos-coding-implement's explicit 'prefer': 'agy-cli'…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

dispatch.mjs execute ignores capability fgos-coding-implement's explicit 'prefer': 'agy-cli' setting in .fgos/config.json and resolves to agy-herdr instead, reproducing agy-herdr's own already-documented broken failure mode. Live-reproduced this session dispatching tsk-68j (a trivial two-line skill-prose change): dispatch decide correctly returned mechanism=out-of-process, executorId=fgos-coding-implement; the execute call's own log line reported via=herdr-spawn provider=agy model=gemini-3.6-flash-medium tier=standard -- not agy-cli. The call then hung for the full 2100000ms (35min) timeout and errored with errorClass worker-timeout, with zero commits and zero diff produced (confirmed via git log/git diff in the item's worktree after the timeout) -- exactly the failure mode .fgos/config.json's own fgos-coding-implement capability description already documents for agy-herdr's interactiveMode path (agy just opens its idle interactive REPL banner and sits there, headBefore==headAfter, no real work done -- do not flip prefer back to agy-herdr until this is fixed and re-verified live). Confirmed executors.agy-cli still exists in .fgos/config.json (kind: agent, adapter: cli-spawn, command agy -p {prompt} --mode accept-edits ...) so this is not a case of the preferred executor having been removed. This may be a regression from tsk-by0 (Remove herdr-spawn's non-interactive dispatch paths), recently merged right at this branch's base (commit d5b503cd) -- possibly the capability-resolution code no longer honors a capability's own prefer override, or a coexistence/fallback path now routes provider agy through herdr-spawn transport unconditionally regardless of prefer. Not the same bug as tsk-it0 (agy ignoring its spawn cwd, already in cleanup), tsk-9tu (policy-cost debate about always dispatching out-of-process for narrow follow-ups), or tsk-2vn (agy-cli's own internal timeout shorter than npm test, wontfix) -- this is specifically about executor SELECTION ignoring an explicit prefer override. Impact: any capability configured with prefer:agy-cli to avoid agy-herdr's known-broken interactive mode is not actually protected -- dispatch can still silently route through the broken path and burn a full timeout window with zero progress on ordinary, trivial work.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-del
old status: todo
kind: bug
deps: none
refs: none
