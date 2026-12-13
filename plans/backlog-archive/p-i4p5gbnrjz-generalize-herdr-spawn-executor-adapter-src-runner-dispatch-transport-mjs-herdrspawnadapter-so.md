---
id: p-i4p5gbnrjz
title: Generalize herdr-spawn executor adapter (src/runner/dispatch/transport.mjs::herdrSpawnAdapter) so…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Generalize herdr-spawn executor adapter (src/runner/dispatch/transport.mjs::herdrSpawnAdapter) so ANY agent CLI (claude, agy, codex, pi) can be launched via a real herdr pane purely by config, achieving two goals simultaneously: (1) live TTY visibility matching each CLI's real streaming behavior, (2) correct synchronous {status,stdout} result returned to the dispatch ladder, with the pane auto-closed once truly done.

Context already researched (see docs/history for this item once created, and the parent conversation):
- herdr-plugin's real launch mechanism (herdr-plugin/src/pick.rs open_pick_pane/run_argv_for_command) types a DIRECT interactive claude --model {model} --dangerously-skip-permissions '<prompt>' command into a pane, fire-and-forget (never waits on stdout/exit code) -- different from herdr-spawn's current synchronous contract (throwaway sh script + sentinel + herdr pane wait-output polling to fabricate an exit code/stdout for executeExecutorCli's synchronous return).
- Claude Code -p text mode BUFFERS (no live output until done, per official headless.md docs); -p DOES exit with a real subprocess exit code; --output-format stream-json --verbose --include-partial-messages streams live but as JSON-lines needing translation to readable text.
- agy's own -p headless mode ALREADY streams live plain text natively (live-verified in this repo's own docs/history/executor-dispatch-fallback-live-monitor/RESEARCH.md and docs/history/dispatch-cli-execute-progress-visibility/RESEARCH.md) -- no translation needed.
- pi --mode json emits a real AgentSessionEvent JSONL stream (docs/history/pi-executor-runtime-capacity/RESEARCH.md, evidence fixtures under docs/history/pi-executor-runtime-capacity/evidence/*.jsonl) -- needs translation like claude's stream-json.
- codex exec's live-streaming default is UNVERIFIED -- treat as unknown, do not guess.
- Consolidates/supersedes tsk-3d5 (empty placeholder, same stated goal).

Required changes:
1. Fix: herdrSpawnAdapter's success path never closes the pane (only timeout does) -- add herdr pane close <paneId> on success too.
2. Add optional liveOutput: { streamFlags: string[], renderer: string } field to an executor invocation (config.mjs validation + transport.mjs consumption). Present: append streamFlags to args, wrapper script shebang sh->bash (need ${PIPESTATUS[0]}), pipe command through tee <raw-jsonl> | node <renderer>, capture real exit code via PIPESTATUS[0]. Absent: byte-identical to today (no regression).
3. Write two renderer scripts under new src/runner/dispatch/live-renderers/: claude-stream-json.mjs and pi-agent-session.mjs (ground truth: real evidence fixtures in docs/history/pi-executor-runtime-capacity/evidence/).
4. Config changes in .fgos/config.json: rename executors.agy -> executors.agy-cli (grep repo for other agy executor-id references); add executors.agy-herdr (adapter herdr-spawn, no liveOutput, ACTIVE -- wire capabilities.fgos-coding-implement.prefer to it, replacing claude-herdr); add liveOutput to existing executors.claude-herdr but leave dormant/unreferenced; add new executors.pi-herdr (with liveOutput/renderer) and executors.codex-herdr (no liveOutput, unverified) both dormant/unreferenced with description explaining how to activate.
5. Test: extend test/runner/herdr-spawn-adapter.test.mjs for pane-close-on-success and liveOutput/PIPESTATUS pipeline (mocked, no regressions). Required real proof: dispatch one real fgOS work item through executors.agy-herdr against the actually-installed herdr and agy binaries (not mocked) -- confirm live pane visibility, auto-close on completion, correct real status/stdout, and the dispatched item's own fgOS state actually advances. Capture as real, reproducible evidence.

Constraints: preserve herdrSpawnAdapter's existing {status, stdout, paneId} return contract exactly for the no-liveOutput default path. Scope is herdr-spawn generalization + config + renderers + tests + one real live proof -- does not touch herdr-plugin/src/*.rs.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5jl
old status: blocked
kind: feature
deps: none
refs: none
