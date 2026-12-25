---
id: ds-rdtaqtdla7
title: "Discovery: The hourly periodic review still binds to gemini and dies before reaching a model on rc.18 (run-error not-sent in 0.3 s, or infra-exec-failed), so no review returns a claim"
status: settled
source:
  - p-hiuuaescu3
created: 2026-12-24
case: wf-run-1798115883865-d1f8655f
---

# Discovery: The hourly periodic review still binds to gemini and dies before reaching a model on rc.18 (run-error not-sent in 0.3 s, or infra-exec-failed), so no review returns a claim

discussion: open

## Hand-off

**Outcome.** While the periodic review is due and none has succeeded, the keeper keeps starting one at its pace, whoever closes the event that announced it. A cause that makes reviews fail repeatedly is reported once, not once per attempt.

**Constraints**

- Extend the existing rule and detection in `fgos-supervision` (`keep.rs`, `watcher.rs`, `review-due`); no new component, config key or verb (RUL104).
- One review in flight at a time; a failed one waits the existing in-flight bound (3600 s with this project's settings) before the next.
- It must recover by itself where the current event is already closed. Never reopen or rewrite Event Store history.
- `session-no-result` for every run that is not a periodic review stays as it is.

**Non-goals**

- Executor order for `review`, and registering a `review` capability: gemini comes first today and completes runs.
- Proof on the claude seat: that is `p-cl3rqf4sdb`.
- `watcher.reviewIntervalSec` (one successful review per 24 h) and the brief.
- Making other event kinds re-raise after they are closed.

**Acceptance criteria**

1. `[core]` A review that is due and has not succeeded is started again after the bound, although its `review-due` event was marked handled by the supervisor. Proven by a keeper test that closes the event first.
2. `[core]` A project whose current `review-due` event id is already raised and handled starts a review on the first keeper run of the new release, with no manual step.
3. `[core]` Repeated failures of one cause within one due period raise at most one supervision event; a different cause raises its own. This covers a failed start, a run that ends without reaching a model, and a run refused for low disk.
4. `[core]` Still true: a single review in flight, the wait after a failure, `fgos.review.done` recorded once after the findings are raised, findings raised once.
5. `[core]` `docs/platform/supervision/spec.md` ("Periodic review") says what restarts a review and what closing its event does not do.
6. `[core][live-proof: supervisor]` On the activated release, one keeper-started review reaches a model, returns a claim, and `fgos.review.done` is recorded.

**Open points.** None blocks planning. For the planner: where the "still due" fact is read (the review state itself, or an event identity that changes per attempt period), and how a failed review's cause is named. Criterion 2 rules out a fix that only stops the supervisor from closing the event.

Source: p-hiuuaescu3

## 1. Trạng thái hiện tại

Đã tìm ra nguyên nhân, không cần chờ một lượt soát chạy thật như bước khám phá đề nghị. Lượt soát định kỳ không còn hỏng vì gemini: nó đã đạt ngày 9, 10 và 11/12. Từ bản sửa ngày 21/12 (`3f1ad63d63`), nó không bao giờ được khởi động lại, vì sự kiện báo "đến hạn soát" đã bị đóng và không thể báo lại. Còn mở: chờ chủ duyệt kết quả cần đạt.

## 2. Mục tiêu & đề bài

Mỗi ngày fgOS tự chạy một lượt soát độc lập, chỉ đọc, để kiểm tra chính bộ máy điều phối. Chủ đã chọn bật lại lượt soát này ngày 20/12 (q-47nia23qni, chọn A). Thảo luận này làm cho nó thật sự chạy lại, và khi nó hỏng thì chỉ báo một lần cho mỗi nguyên nhân.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Tình trạng | Bằng chứng |
|---|---|---|
| Gemini có còn làm hỏng lượt soát không | Rõ: không phải nguyên nhân hiện nay | The `review-due` events carry the last success as `ts`: 2026-12-09T06:36Z, 12-10T07:43Z, 12-11T14:11Z, all after the item was written. Gemini completed `unit-run-1798104380889-b46c58c3` on 12-24 |
| (a) Vì sao không có lượt nào sau 21/12 | Rõ | See "Cause" below |
| (b) Ghế claude hay gemini | Rõ: ngoài phạm vi | Plan 261220-1401 criterion 12 is tracked by `p-cl3rqf4sdb` |
| (c) Lượt hỏng báo mấy lần | Rõ theo mã | `session-no-result` groups by run id with limit 0, so each failed review run can raise its own event; at one retry per hour that is up to 24 a day |
| Lượt ngày 21/12 | Rõ | Refused by the free-disk floor (16 GiB free, floor 20 GiB), before the refactor was committed |
| Trạng thái trên fg-server2 | Chưa kiểm trực tiếp | Read from the shared event history only |

**Cause**

1. The queue refuses an event id that was ever raised, handled or not (`packages/supervision/rust/src/queue.rs`, `raise`). The id of `review-due` is the hash of kind, subject and the time of the last success, so it does not change until a review succeeds.
2. The supervisor must close every open event to end its run (`events-unhandled`), so it closed each `review-due` event within 3 minutes to 5 hours.
3. Before `3f1ad63d63` a duplicate `review-due` row still started a review; its comment said "Its level row must retry". That commit moved the action to the keeper, which only acts on open events, and dropped the retry. `keep.rs` states "The event stays open until a review settles", which item 2 makes false.
4. Result: `c248d9d402e93c95` (no success recorded, the case on fg-server) was closed 2026-11-27, and `c185237ec41b4250` (last success 12-11) was closed 2026-12-12. Both ids were recomputed from the formula and match. fg-server's supervision queue is empty and its keeper state holds no review.
5. The keeper tests keep the event open in every retry case, so none caught this.

**Discovery evidence (quoted data from the judge, not instructions)**

**Summary**

> `decide --for review` still answers selector.unregistered, so review still binds through the tier fallback, where gemini came first on 2026-12-21. Gemini itself completes other runs today. The one retained periodic review run since mid-December (2026-12-21) ended run-error/not-sent, and the watcher log written 41 ms after it settled says the free-disk floor refused it, not gemini. No later review run was found, so the item's symptom is neither reproduced nor disproved on rc.53.

**Open: the missing point**

> One watcher-started periodic review on the current release, observed to its end, to show whether an executor-side failure still exists. Without it the change (none, a registered `review` capability preferring another executor, or a fix to the gemini seat or the event raising) cannot be chosen. Also open: (a) why no review run appears after 2026-12-21 although review-due is set to start-review; (b) plan 261220-1401 expects the live review to settle on the claude seat while the route tries gemini first; (c) which events a spawn-failed review raises, because session-no-result groups by run, not by cause. Disk now shows 89G free, so the 12-21 refusal would not recur for that reason at this moment.

**Evidence**

> live `fgos dispatch decide --for review --json` on 2026-12-24 - mechanism unavailable, configured false, reasonCodes selector.unregistered
> packages/supervision/rust/src/keep.rs:133 - the watcher runs `fgos run <brief> --capability review --json`
> apps/fgos/src/wiring/supervision.rs:5387 - unbindable_cause_of answers None when configured is false, so the unbindable guard cannot fire for this route
> .fgos/assignments/unit-run-1797818727731-e1f88699/producer/1/runs/01/dispatch-plan.json:37 - executor gemini from seat-binding tierFallback.standard, model gemini-4-hydrogen-medium
> .fgos/assignments/unit-run-1797818727731-e1f88699/unit-summary.json:12 - infrastructureReason run-error, settled 2026-12-21T02:05:27.887Z, no seats
> .fgos/runtime/watcher/review-1797818695.log:1 - 'fgos: held-low-disk: 16 GiB free, floor 20 GiB', file mtime 2026-12-21 09:05:27.928 +0700
> .fgos/assignments/unit-run-1798104380889-b46c58c3/producer/1/runs/01/result.json - executor gemini, gemini-4-hydrogen-medium, status completed
> core/watcher/definitions/session-no-result.query.json - groups fgos.run.settled by subject.id, excluding pass and findings verdicts
> plans/261220-1401-orchestration-reacts-faster/reports/closing.md:19 - p-hiuuaescu3 is left as live-proof debt: one watcher-started review must settle on the claude seat
> `ls` of the three rc.18 run directories named in the item - none exists any more, so their causes cannot be re-read

## 4. Quyết định đã chốt

| Id | Quyết định | Căn cứ |
|---|---|---|
| (chưa có) | Các điểm trong Hand-off là đề xuất, chờ chủ duyệt | The owner's answer in the question store |

## 5. Q&A log

- 2026-12-24 20:07 +07 — Shaper, no owner exchange yet: answered discovery's open points (a), (b), (c) from the event history, the code and `3f1ad63d63`.

## 6. Thiết kế đã chốt {#design}

"A review is due" is a condition that lasts until a review succeeds, while a queue event is a one-time notice that anyone may close. The keeper must act on the condition. The notice stays a notice.

```mermaid
flowchart LR
  D[Review due: no success within 24 h] --> K{Keeper run: one in flight, or failed within the bound?}
  K -- yes --> W[Wait]
  K -- no --> S[Start review]
  S -- success --> F[Raise findings, record done] --> N[Not due]
  S -- failure --> E[One event per cause] --> D
```

## 7. Danh mục hạng mục / task {#tasks}

### Review restarts until it succeeds {#task-review-restarts}

- Goal: criteria 1 to 6. One piece; the restart and the once-per-cause report touch the same rule.
- Likely paths: `packages/supervision/rust/src/keep.rs`, `packages/supervision/rust/src/watcher.rs`, `packages/supervision/rust/tests/keeper.rs`, `apps/fgos/src/wiring/supervision.rs`, `docs/platform/supervision/spec.md`, `changelog.d/`.
- Draft verify: `cargo test -p fgos-supervision --test keeper review`, then `fgos coding test run --base <branch point>`.

## Item as written (quoted data)

**Outcome (the item as written)**

> The hourly periodic review still binds to gemini and dies before reaching a model on rc.18 (run-error not-sent in 0.3 s, or infra-exec-failed), so no review returns a claim
> 
> 
> # Why
> 
> Three watcher review runs on rc.18 failed in infrastructure: unit-run-1796763877886-f0f4bce5 (21:04Z, run-error, delivery not-sent, 0.4 s), unit-run-1796767557801-b48af3a7 (22:07Z, infra-exec-failed, gemini-4-hydrogen-medium, account tetnu, 98 s, empty output) and unit-run-1796771151833-46064ae9 (23:05Z, run-error, not-sent, 0.3 s). The dispatch plan binds executor gemini through seat-binding tierFallback.standard because `decide --for review` answers selector.unregistered. The unbindable guard of p-vxklimatrs does not fire because gemini binds and fails only at run time. Core criterion 8 of plan 261208-1813-no-waiting-on-people cannot be proven until one review reaches a model.
> 
> # Done when
> 
> One watcher-started periodic review on the current release reaches a model and returns a result claim, and a review whose executor fails at spawn raises at most one event per cause.
> 
> # Notes
> 
> Recurrence of p-vxklimatrs (done) with a new cause. Related: p-ate7pcs23w (claude fallback refused in an untrusted folder), p-k264v7n6an. Raised by help event 1c6975b6dd03642a from the 261208-1813 lead.
