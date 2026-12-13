---
id: p-gresttdplh
title: "write-verify-for-a-skill-prose-change.md is missing a sixth real trap: a pinned phrase broken"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

[MUST khi bắt đầu] Task này được tạo trước một khoảng thời gian; codebase đã có nhiều thay đổi kể từ đó. Bắt buộc scan lại codebase liên quan trước khi làm: xác nhận mô tả/verify còn khớp thực tế, cập nhật lại description nếu lệch, và phán còn relevant để làm tiếp hay nên đóng (wontfix/superseded).

---

write-verify-for-a-skill-prose-change.md is missing a sixth real trap: a pinned phrase broken across a line wrap

The how-to lists five real verify traps for skill-prose items. A sixth, hit live on 2026-08-11 while working tsk-2sr, is absent: a pinned phrase that markdown line-wraps mid-phrase can never be matched by grep, which is line-based. The verify pinned `awaiting-approval is the DEFAULT ceiling, overridable`; the phrase was written into SKILL.md and wrapped after "ceiling,", so `grep -q` returned no match even though the sentence was verbatim present. Cost one full verify cycle to diagnose.

This repo already knows the trap in two other places, which is what makes the doc gap worth closing rather than the trap worth discovering again: .claude/skills/fgos-clarifying/SKILL.md pins its own phrase with the explicit note "kept on one line, unwrapped, so a line-based search matches it", and the now-retired launcher-vocabulary guard carried a WRAP_GAP pattern specifically to tolerate hyphenated filenames broken across lines. Only the how-to -- the document a person actually reads when writing one of these verifies -- says nothing.

Wanted: a sixth trap entry, in the same shape as the existing five, covering both halves -- when authoring the prose, keep the pinned phrase on one unwrapped line; when authoring the verify, prefer a phrase short enough that no reasonable wrap can split it, or anchor on a heading line instead. Confirmed absent: grep for wrap/unwrapped/line-based/mot dong/ngat dong over the how-to returns nothing.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3uo
old status: todo
kind: bug
deps: none
refs: none
