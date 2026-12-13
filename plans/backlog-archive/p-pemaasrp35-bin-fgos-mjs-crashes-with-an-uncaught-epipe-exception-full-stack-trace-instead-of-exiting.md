---
id: p-pemaasrp35
title: bin/fgos.mjs crashes with an uncaught EPIPE exception (full stack trace) instead of exiting…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

bin/fgos.mjs crashes with an uncaught EPIPE exception (full stack trace) instead of exiting cleanly when its JSON output is piped to a downstream consumer that closes the pipe early (e.g. a Node one-liner that throws before finishing reading stdin). Reproduced live: node bin/fgos.mjs list --id <id> --json | node -e "..." where the -e script had a syntax error and crashed immediately -- fgos.mjs then threw Error: write EPIPE from main (file:///.../bin/fgos.mjs:4199:22), an unhandled 'error' event on the stdout socket, with a full Node stack trace to stderr instead of a clean SIGPIPE-style exit. Low-severity (only triggered when a downstream pipe consumer dies before reading fgos's full output), but a real, reproducible robustness gap in the CLI's JSON-print path. Suggested fix: wrap the stdout write (or add a top-level 'error' listener on process.stdout) so an EPIPE there exits cleanly (matching standard Unix CLI behavior for a broken pipe) instead of an unhandled-exception crash.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-28z
old status: todo
kind: bug
deps: none
refs: none
