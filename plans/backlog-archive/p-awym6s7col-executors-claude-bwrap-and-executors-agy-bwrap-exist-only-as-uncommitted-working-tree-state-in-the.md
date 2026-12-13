---
id: p-awym6s7col
title: executors.claude-bwrap and executors.agy-bwrap exist ONLY as uncommitted working-tree state in the…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

executors.claude-bwrap and executors.agy-bwrap exist ONLY as uncommitted working-tree state in the main checkout's .fgos/config.json -- no commit on any branch has ever put them there, so the architecture-advisory-panel track's own read-only-confined dispatch pair is one careless .fgos sweep away from vanishing, and a fresh clone of this repo does not have it at all.

Measured 2026-09-07, three commands, all from a worktree of this repo:
- `git log --all --oneline -S "claude-bwrap" -- .fgos/` returns NOTHING. No commit on any branch has ever added that string under .fgos/.
- `git show main:.fgos/config.json | grep -c claude-bwrap` = 0; same for group-thinking-plan-loop and for dispatch-visibility-v0. The entries are live only in /home/vantt/projects/forgentX/.fgos/config.json on this machine.
- The commits that DO mention claude-bwrap (b5cc763e, 32ef2dd6, a5112f76, 34b8a941, 78000931) are architecture-advisory-panel docs/skills, not the config entry itself.

This matches the known constraint rather than contradicting it: ADR0020 blocks a worker branch from committing under .fgos/, so config changes have to land as a direct main-checkout commit (the tsk-2ii / tsk-4zi pattern already documented in docs/explanation/herdr-spawn-adapter-fresh-pane.md). For this pair that landing step appears never to have happened.

Second defect, same pair, worth fixing in the same change: both entries hardcode an absolute machine-specific path in their bwrap args -- `--bind /home/vantt/projects/forgentX/.fgos/assignments /home/vantt/projects/forgentX/.fgos/assignments`. On any other machine, any other checkout, or a renamed directory, that bind names a path that does not exist while `--ro-bind / /` still makes everything else read-only, so the writable exception the pair depends on silently is not there. The executors would appear configured and fail to produce agent-result.json.

Third, a stale record rather than a defect: tsk-1o4 says dispatch.mjs decide/execute treats claude-bwrap, agy-bwrap and codex-readonly as unregistered. That is no longer true -- `node src/runner/dispatch.mjs decide claude-bwrap` now answers {"mechanism":"out-of-process","configured":true}. tsk-1o4 is still at status todo and should be re-checked or closed.

Not touched by the reporter: this item was written from the dispatch-visibility-v0 track, which owns none of these executors and made zero commits under .fgos/ (verified: `git log --oneline main..HEAD --name-only | grep -c "^\.fgos/"` = 0). The fix belongs to whoever owns the advisory-panel dispatch pair. Reported rather than fixed because .fgos/config.json is shared state and this pair is another track's asset.

Suggested verify: after the fix, `git show main:.fgos/config.json | grep -c claude-bwrap` is non-zero, and the bwrap --bind path is derived at dispatch time from the resolved repo root rather than written literally.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-40v
old status: todo
kind: bug
deps: none
refs: none
