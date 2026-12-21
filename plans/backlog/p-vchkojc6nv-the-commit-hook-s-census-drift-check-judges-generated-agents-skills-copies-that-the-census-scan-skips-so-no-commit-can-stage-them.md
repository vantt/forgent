---
id: p-vchkojc6nv
title: The commit hook's census drift check judges generated .agents/skills copies that the census scan skips, so no commit can stage them
status: proposed
area: git
workType: task
created: 2026-12-21
createdBy: agent:claude-zvs2@fg-server
---

# Why

On 2026-12-21, landing a skill text fix (commit cc9dc9ca3e) was refused twice by the pre-commit Git one-door census check: 'census does not match the staged files (.agents/skills/fgos-coding-planning/SKILL.md)'. The scan (scripts/git-one-door-scan.mjs, GENERATED_SKILLS at line 68, listFiles) leaves .agents/skills/ out, so `--write-census` never records a digest for it. The commit-time check censusDrift (same file, ~line 2773) judges every staged path the declared product covers and compares sha256 of its source to doc.files[name], which is undefined for those copies, so it reports drift that no regenerated census can clear. Effect: any change to a generated .agents/skills copy cannot be committed; the file stays modified in the main checkout and agents reading .agents/skills (Codex and others) keep the old text until this is fixed. The land of the real sources worked only after leaving the .agents copy out.

# Done when

censusDrift skips the same generated .agents/skills/ tree the scan skips; one test in test/setup/git-mutation-census.test.mjs (the owning proof) stages a changed .agents/skills/**/SKILL.md and expects no drift; the pending modified .agents/skills/fgos-coding-planning/SKILL.md (planner glob fix, q-k7ooonwdzc) then lands.

# Notes

Evidence: hook output in the 2026-12-21 land attempts (first refusal named both domains/coding/skills/fgos-coding-planning/SKILL.md and the .agents copy; after `node scripts/git-one-door-scan.mjs --write-census` only the .agents copy remained). Do not bypass the hook. Fix is in Node script code, so it needs a plan (fast-lane fits). Related: q-k7ooonwdzc answered A 2026-12-21.
