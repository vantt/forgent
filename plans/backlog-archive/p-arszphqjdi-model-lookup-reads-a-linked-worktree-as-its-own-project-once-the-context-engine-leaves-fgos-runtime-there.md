---
id: p-arszphqjdi
title: Model lookup reads a linked worktree as its own project once the context engine leaves .fgos/runtime there
status: done
statusC: done
priority: P1
area: agent-context-engine
created: 2026-12-10
createdBy: supervisor:fgos-652y@fg-server2
---

# Why

authority_model_dir::model_dir treats any .fgos directory in a linked worktree as that worktree own config. The context-engine check itself creates <worktree>/.fgos/runtime/context-engine on its first run, so every later check in that worktree reads no authority model and refuses every components/ and domains/ rule root with rule-owner-unknown (rules:0). Seen 2026-12-10 in plan 261125-2137 phase 12: commit e7df13134e passed at 11:29Z, and the next unit commit in the same worktree was refused at 11:38Z.

# Done when

model_dir picks the worktree config only when the worktree carries a project config file, not merely a .fgos directory, and a context-engine check run twice in a stripped linked worktree reads the same rule count as main both times.

# Notes

Code at apps/fgos/src/wiring/authority_model_dir.rs (root.join(.fgos).exists()). Supervisor help event e4f8312077765fc1.
