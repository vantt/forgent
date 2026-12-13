---
id: p-mlkqnqg3pf
title: "Native-First Dispatch Doctrine Pha 5 (deferred, low priority, YAGNI -- no concrete consumer yet):"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

[MUST khi bắt đầu] Task này được tạo trước một khoảng thời gian; codebase đã có nhiều thay đổi kể từ đó. Bắt buộc scan lại codebase liên quan trước khi làm: xác nhận mô tả/verify còn khớp thực tế, cập nhật lại description nếu lệch, và phán còn relevant để làm tiếp hay nên đóng (wontfix/superseded).

---

Native-First Dispatch Doctrine Pha 5 (deferred, low priority, YAGNI -- no concrete consumer yet): extend the shared native-vs-cli/spawn detection helper (tsk-53h) to recognize agy's own native subagent mechanism, not just Claude's. Live-verified this session: agy has a real, independent native in-process subagent delegation mechanism of its own (changelog: 'subagent_info payload for delegated subagents (including conversation_id and log_uri)... nested subagents (grandchild and deeper)') -- structurally analogous to Claude's Task tool, not just the --agent CLI-launch flag (which is cli/spawn-shaped, already usable per tsk-3sw's Claude-only precedent pattern generalized). Per docs/decisions/0026-vision-orchestrator-roottask-capacity-native-vs-cli-spawn.md (Native-First Dispatch Doctrine) rule 2: when the current orchestrating rootTask is ALREADY a live agy session (same-provider) and a target capacity/subTask needs soul, agy's own native subagent mechanism should be preferred over spawning a fresh agy CLI process via --agent -- mirrors the Claude case exactly, just for a different provider.

Explicitly deferred: no real skill or workflow in this repo today needs cross-provider native dispatch specifically for agy (submit-assist-classify, the one real agy consumer, is a short classify-only call with no sub-delegation need) -- same YAGNI stance tsk-3sw already locked (D1: scope Claude-only now, file multi-provider as follow-on, only implement once a concrete consumer exists). This item exists so the doctrine's own cross-provider ambition isn't lost/forgotten, not as a near-term implementation target.

Depends on tsk-53h (Pha 3, the shared native-vs-cli/spawn detection helper) only -- needs that helper's own Claude-only shape to exist first, so this item extends an established pattern rather than inventing a parallel one. Does NOT depend on tsk-27y or tsk-3ik (Pha 2/Pha 4) -- orthogonal concern (which provider has a native mechanism, not which of fgOS's two dispatch paths get unified) -- could in principle run in parallel with either, once tsk-53h lands, though its own deferred/no-consumer status means it is unlikely to be picked up soon regardless.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-6db
old status: todo
kind: feature
deps: tsk-3ik-1
refs: none
