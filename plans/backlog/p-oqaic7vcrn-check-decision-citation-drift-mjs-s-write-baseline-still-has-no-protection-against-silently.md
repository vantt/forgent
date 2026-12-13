---
id: p-oqaic7vcrn
title: check-decision-citation-drift.mjs's --write-baseline still has no protection against silently…
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

check-decision-citation-drift.mjs's --write-baseline still has no protection against silently shrinking the baseline to near-nothing on a narrow-scope invocation, despite tsk-3x8's own stated goal explicitly naming this fix (make --write-baseline refuse/warn on real new violations instead of silently absorbing them, its F2). Confirmed live 2026-08-20: tsk-3x8's own merged fix (commit e4d71a09) addressed F1 (re-key baseline by content not line number) but grep for refuse/warn/shrink-detection logic in the current scripts/check-decision-citation-drift.mjs on main finds nothing -- runCli's writeBaseline branch (:466-478) unconditionally overwrites the baseline file with whatever findings.length the CURRENT invocation computed, no comparison against the existing baseline's own size or contents. Live reproduction: running node scripts/check-decision-citation-drift.mjs --write-baseline bare (no --skills-dir flags, the naive/obvious way to regenerate) silently rewrote a 351-line baseline down to a 2-line stub (0 known findings across 0 files) -- because parseArgs defaults skillsDirs to an empty array when no --skill-dir flags are passed (:411-431), so the bare invocation only ever scans docs/backlog.md + docs/specs/**, never any skill directory at all. The real, safe invocation (--skills-dir .agents/skills --skills-dir plugins/fgOS/skills, confirmed via test/scripts/check-decision-citation-drift.test.mjs:767-768's own real assertion) is not documented anywhere a person or agent regenerating the baseline would naturally find it -- citation-format.md itself just says --write-baseline regenerates the snapshot, run it after a cleanup batch to shrink the baseline, never by hand-editing the JSON with no mention of the required flags. Caught before commit only because I happened to diff --stat after running it and noticed 351 deletions; had I trusted it, hundreds of real pre-existing grandfathered findings across .agents/skills and plugins/fgOS/skills would have silently dropped out of tracking, defeating D8's whole blocks new violations guarantee for every file in those two trees going forward. Fix direction (not locked): --write-baseline should refuse (or at minimum print a loud warning and require --force) when the newly-computed baseline covers meaningfully fewer files or findings than the existing baseline.json already on disk, and/or the script should require at least one --skills-dir (or a documented default matching the real full-repo scan) rather than silently defaulting to an empty, much-narrower scope. Related: tsk-3x8 (F2, this fix's own origin, apparently not actually shipped as part of that item's landed diff), tsk-6at (a review-round follow-up on the same file that also didn't add this guard).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5hs
old status: todo
kind: bug
deps: none
refs: none
