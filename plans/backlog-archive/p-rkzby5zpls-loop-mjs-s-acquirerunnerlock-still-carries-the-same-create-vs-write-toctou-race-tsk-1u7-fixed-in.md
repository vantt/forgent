---
id: p-rkzby5zpls
title: loop.mjs's acquireRunnerLock still carries the same create-vs-write TOCTOU race tsk-1u7 fixed in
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

src/runner/loop.mjs:211-213 (acquireRunnerLock/tryAcquireOnce) still uses fs.openSync(lockPath,'wx') + a separate fs.writeSync -- the exact pre-fix pattern events.mjs had (fixed at tsk-3ld, commit 962eb6b) and session.mjs had (fixed at tsk-1u7): a window where the lock file exists but is empty, so a competing process reading it mid-write sees unparseable content, misreads it as a dead/garbage holder, and unlinks a lock a live process still holds. events.mjs:29-33's own comment names loop.mjs's acquireRunnerLock as one of the two other siblings sharing this pattern -- confirmed still true by direct read (2026-08-06), unfixed. Explicitly out of scope for tsk-1u7 (session.mjs only) per its own CONTEXT.md. Fix: port the same fs.linkSync-based atomic-create technique (write pid to a per-attempt temp file, then fs.linkSync onto lockPath) already proven twice (events.mjs, session.mjs). Note: acquireRunnerLock's own retry policy is non-blocking backoff (tries twice then backs off), unlike the other two's blocking retry-with-timeout -- the port needs to preserve that difference, not copy the other two's policy wholesale.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-76l
old status: todo
kind: task
deps: none
refs: tsk-1u7
