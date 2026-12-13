---
id: p-2zlv4bmufu
title: "A run's inherited edits marked commit are never committed: result.json evidence lacks preExistingDirt"
status: done
priority: P1
area: execution-core
created: 2026-12-03
createdBy: lead:fgos-tjhr@fg-server2
---

# Why

Settlement writes preExistingDirt (with disposition commit) into the run's evidence.json, but the evidence object inside result.json has no preExistingDirt key; commit_pins in packages/execution/engine/src/unit_run/run.rs reads /evidence/preExistingDirt from the run result, so it is always empty and every inherited file is left out of the commit. Seen 2026-12-03 in plan 261203-1159 tier 4: units unit-run-1796305007680-2053f278 and unit-run-1796305388118-70fdeb68 passed, their evidence.json marks trust_store.rs and five mailbox files kind=commit, and the commits hold only the round's new files. A unit that finishes a cut-off attempt's edits therefore loses them silently.

# Done when

A passing unit whose settlement marks an inherited in-scope file commit commits that file (pinned to its afterHash); a test in the engine's settlement or unit_run tests proves it; the run result and evidence.json carry the same preExistingDirt.

# Notes

Workaround used: save the diff as a patch, re-apply it in a fresh worktree from the branch tip. Fix site is execution-core (T5): either project preExistingDirt into result.json evidence or have commit_pins read evidence.json.

Full release gate green at f0681ab4c9 (release check c-89924-1796334194429), plan 261204-0028 tier 5. Landed in 51da293ce3: the settled result.json evidence carries preExistingDirt, so commit_pins commits inherited in-scope `commit` edits; proof tests/unit_run.rs (no hand-injected key) and tests/settlement.rs.
