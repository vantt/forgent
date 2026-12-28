---
id: p-ptymkb4yow
title: agy -p (headless/print mode) ignores the invoking OS process cwd entirely and defaults to a stale…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
goal: p-emxdvcabfq
ceiling: execute
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

UPDATE (P05.2, still real, not closed): the underlying defect is confirmed unchanged -- agy -p genuinely ignores OS-level cwd for RELATIVE path resolution, defaulting to a stale internal scratch workspace regardless of confinement. But a live retest found a real, usable workaround: when given ABSOLUTE paths directly in the prompt (both for reading a file and for writing its own result file), agy correctly follows them -- read a real file's exact content via absolute path, wrote a probe file into a bwrap-writable exception via absolute path, and was correctly blocked (read-only filesystem, reported honestly) from mutating a repo via absolute path. So the defect is specifically agy's own RELATIVE "current directory" resolution, not its file I/O in general.

Practical consequence for any caller: any dispatch prompt built for agy (agy-cli/agy-herdr/agy-bwrap) must use absolute paths throughout -- objective text, context refs, everything -- never assume relative-to-cwd resolution will work, even though the OS-level cwd is set correctly (confirmed via run.json's own cwd field). A prompt written assuming ordinary relative-path CLI conventions (as every other registered executor here correctly supports) will silently operate on the wrong directory for agy specifically.

Original description retained below for the still-unfixed underlying defect (agy-cli/agy-herdr's own args templates still declare no absolute-path convention or --add-dir at all):

agy -p (headless/print mode) ignores the invoking OS process cwd entirely and defaults to a stale internal scratch workspace (observed: ~/.gemini/antigravity-cli/scratch, containing a leftover file from an unrelated prior probe) instead of the directory it was actually spawned in. Confirmed with BOTH an unconfined agy -p call and a bwrap read-only-mounted confined call from the same real git repo directory -- identical wrong behavior in both, so this is not a sandboxing side effect, it is agy's own default workspace resolution. This directly affects the already-registered executors.agy-cli / executors.agy-herdr (.fgos/config.json), which rely on relative-path prompts working via OS cwd -- a real risk for any existing caller that has not already worked around it by using absolute paths.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-31d
old status: todo
kind: bug
deps: none
refs: none
