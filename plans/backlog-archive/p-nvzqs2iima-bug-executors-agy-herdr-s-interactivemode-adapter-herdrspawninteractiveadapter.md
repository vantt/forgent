---
id: p-nvzqs2iima
title: "Bug: executors.agy-herdr's interactiveMode adapter (herdrSpawnInteractiveAdapter,…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Bug: executors.agy-herdr's interactiveMode adapter (herdrSpawnInteractiveAdapter, src/runner/dispatch/transport.mjs:538+) never actually delivers the prompt to agy -- confirmed real dispatch does no work at all, every time.

Root cause: the adapter types ONE command line into the pane -- 'agy -i <prompt> --mode accept-edits --new-project --model <model>' (the full invocation, prompt included as a positional CLI arg, same shape as the -p headless invocation it replaced). Under -p, agy auto-submits that positional prompt as chat input and starts working headlessly. Under -i, it does NOT -- agy just opens its real interactive REPL, shows its idle 'Accept-edits mode' banner, and sits there waiting for a human to type something. Nothing in the adapter ever types the prompt into the pane as a SEPARATE follow-up input (the same way it already does for exitCommand: 'herdr pane run <paneId> /exit'). The adapter's own agent_status polling (checkIdle) then correctly and honestly reports 'idle' -- because agy genuinely is idle, having never received the prompt -- so runExitSequence fires, types /exit, extracts a real exit code (0), and returns 'success' with headBefore==headAfter and stdout containing only the startup banner. This is a SILENT FALSE-SUCCESS on every single interactiveMode dispatch, not a rare flake -- confirmed reproducible on 3 separate real dispatches across 2 sessions (this session's own live-proof test during tsk-3vz/tsk-4zi, a fresh disposable-repo repro just now, and another concurrent session's real work-item dispatch which hit it twice in a row and fell back to claude cli-spawn on its own initiative).

Impact: capabilities.fgos-coding-implement.prefer was flipped to agy-herdr (tsk-3vz/tsk-4zi) then reverted back to agy-cli within the same session once this was found (commit 21966be3) -- so production dispatch is safe again, but any real work items that WERE dispatched through agy-herdr during the brief window it was active (tsk-4kn and possibly others) may have received a false 'success' with zero actual work done and should be re-checked.

Why the earlier tsk-10j/iron-law-evidence.md live tests didn't catch this: those tests used trivial single-line print prompts ('Print Hello from agy-herdr interactive live proof') and asserted only res.status === 0, explicitly deferring stdout-content verification as an accepted best-effort limitation (screen-clear-on-exit) -- so a dispatch that did zero real work but still exited 0 looked identical to a real success under that test's own assertions. The gap was never 'stdout retention is lossy', it was 'the prompt is never delivered at all' -- a much more fundamental defect the existing tests structurally could not distinguish from the accepted limitation.

Suggested direction (not prescriptive): after the pane boots and agy's own agent_status first transitions to a state indicating it's ready for input (or after a fixed settle delay), the adapter should type the prompt itself as a separate 'herdr pane run <paneId> <prompt text>' call -- mirroring how exitCommand is already delivered -- rather than relying on -i to auto-submit a positional CLI argument the way -p does. Needs a real live test asserting actual file/commit output, not just exit code 0, before this is trusted again.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2rr
old status: blocked
kind: bug
deps: none
refs: none
