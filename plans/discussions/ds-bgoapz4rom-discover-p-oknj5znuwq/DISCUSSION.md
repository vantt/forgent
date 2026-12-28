---
id: ds-bgoapz4rom
title: "Discovery: Four draft plans do not name their own Deliver row under source, so the row stays open after the plan is done"
status: paused
source:
  - p-oknj5znuwq
created: 2026-12-24
case: wf-run-1798135108453-daf1f77c
---

# Discovery: Four draft plans do not name their own Deliver row under source, so the row stays open after the plan is done

## 1. Trạng thái hiện tại

**Kết thúc (2026-12-27): tạm dừng, không còn gì mở.** Owner chọn phương án A của Q1 (`q-mexffwqmkj`): rút hai kế hoạch nháp thư và multica, giữ kế hoạch doctor kèm một hàng backlog mới, đóng việc p-oknj5znuwq (D1, mục 4). Không có mã và không có kế hoạch mới. Việc còn lại nằm ngoài thảo luận này: kế hoạch doctor phải ghi hàng p-bxrrowpwra vào `source`; đã nhờ supervisor vì shaper không được sửa file kế hoạch.

## 2. Mục tiêu & đề bài

Đợt chuyển đổi ngày 16/12 tạo cho mỗi kế hoạch đang mở một hàng backlog "Deliver plan ..." nhưng không ghi hàng đó vào `source` của kế hoạch, nên kế hoạch xong mà hàng vẫn mở. Việc p-oknj5znuwq đòi bốn kế hoạch còn lại hoặc nêu hàng của mình, hoặc được rút và hàng được bỏ. Các hàng nay đã đóng, nên chỉ còn phải quyết số phận của ba bản nháp để hồ sơ kế hoạch và hồ sơ hàng nói cùng một điều.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Tình trạng | Căn cứ |
|---|---|---|
| Bốn hàng Deliver | Rõ: p-52qutnzrkv, p-i7e43pixcs, p-s6sggnota4 `wontfix`; p-zigtvnhwgb `dropped` | `fgos backlog show`, `plans/backlog-archive/` |
| Kế hoạch coach 261122-2110 | Rõ: `done`, không còn gì phải làm | `plan.md:4` |
| Lý do đóng ba hàng | Sai thực tế: ghi "done or withdrawn ... Owner approved closing on 2026-12-21", nhưng cả ba kế hoạch là `draft` | `fgos backlog show <hàng>` và `fgos backlog show plan:<dir>` |
| Owner có duyệt rút ba kế hoạch không | Không tìm thấy bản ghi; bản rà soát 20/12 có đề xuất rút | `backlog-review-261220-1727.md:318,540,541`; đã tìm trong plans, docs và git log |
| Thư 261117-0831 | Đã lỗi thời một phần: bộ đo và khoản nợ cửa tiến trình đã bị xoá (657a0d8d2a), bài test chập chờn p-wwegrs5c6e đã xong. Việc viết lại câu xin xác nhận **chưa** làm: câu hiện tại có từ 09/11 (4afb59cef7); muốn đo lại phải dựng lại bộ đo | git log, `packages/mailbox/contracts/frame.v1.txt:46` |
| Multica 261118-1117 | Chỉ là ý tưởng, chưa có phase; 18/11 owner chọn giữ thành kế hoạch riêng. Không đạt kiểm tra kế hoạch; báo cáo 261209-0854 khuyến nghị rút trừ khi còn muốn | `plan.md`, `plans/261209-0854-heads-records-and-doctor/reports/closing.md:35` |
| Doctor 261106-1216 | Còn việc thật: đo 25/12 được 31,6 giây (một lần, máy đang tải 17), mục tiêu của kế hoạch là 20 giây trở xuống. Bản nháp sửa ngày 12/12, nên căn cứ "không ai đụng từ 06/11" của bản rà soát là sai | `fgos doctor --json`; `git log` 638e4ba17d |
| Doctor, phần đã cũ | `workflow-case-bindings` đã là pointer; năm hàng Work không còn trong registry; phase 12 trùng một phần với p-uykdzhkrp5 | `packages/distribution/contracts/doctor-registry.v1.json` |
| Xử lý ba bản nháp | Rõ: rút thư và multica, giữ doctor (D1) | Q1 (q-mexffwqmkj), owner trả lời 2026-12-27 |

## 4. Quyết định đã chốt

| ID | Quyết định | Nguồn |
|---|---|---|
| D1 | Rút kế hoạch 261117-0831 (thư) và 261118-1117 (multica); giữ bản nháp 261106-1216 (doctor), theo dõi bằng hàng mới p-bxrrowpwra; đóng p-oknj5znuwq. Quyết định này không cho chạy kế hoạch doctor và không xoá thư mục kế hoạch nào | Owner, q-mexffwqmkj, 2026-12-27 |

## 5. Q&A log

- 2026-12-25, Q1 (q-mexffwqmkj): rút hai bản nháp thư và multica, giữ bản doctor kèm một hàng mới? Chưa trả lời.
- 2026-12-27, owner trả lời Q1: "Rút thư và multica, giữ doctor".

## 6. Thiết kế đã chốt {#design}

Không có: D1 chỉ đổi hồ sơ, không xây gì.

## 7. Danh mục hạng mục / task {#tasks}

Không có.

## Hand-off

**Tạm dừng, không giao cho planner.** D1 đóng việc p-oknj5znuwq. Phần dưới là nguyên văn việc và điểm mở ban đầu, giữ làm hồ sơ.

**Outcome (the item as written)**

> Four draft plans do not name their own Deliver row under source, so the row stays open after the plan is done
> 
> 
> # Why
> 
> The work-pull cutover of 2026-12-16 minted a "Deliver plan <dir>" row for each active plan that answered no item, but did not write that row into the plan's source list. A row is closed only by a done plan that names it under source. On 2026-12-17 plans 261030-1029 and 261021-1656 were set done; their rows p-vwx3tyruhf and p-juhjtvai27 stayed open, each raised a needs-judgement event (needs-missing), and backlog set --status done was refused with transition-not-allowed, condition plan-closed. A supervisor had to edit both plans by hand.
> 
> # Done when
> 
> Each of these plans names its row under source, or the plan is withdrawn and its row is dropped: 261118-1117-external-ui-integration-multica (p-52qutnzrkv), 261117-0831-mail-frame-reword-remeasure (p-i7e43pixcs), 261106-1216-doctor-readiness-only (p-s6sggnota4), 261122-2110-coach-agent-and-observe-views (p-zigtvnhwgb).
> 
> # Notes
> 
> Cheapest moment: when a planner next revises each draft. The two done plans were fixed in a5b80c1038. No code change is needed.

**Open point**

> Decide what remains of this item: (A) close it as overtaken, leaving the three draft plans as they are, where any of them revived later needs a new open row named under its source; or (B) withdraw some or all of plans 261118-1117, 261117-0831 and 261106-1216. The doctor plan 261106-1216 is P1, records about 2d of open work and was revised on 2026-12-12, which contradicts the review's 'untouched since 2026-11-06' basis for withdrawing it. No record read says whether keeping the three drafts after their rows were closed was intended.

Source: p-oknj5znuwq

## Phụ lục: kết quả discovery (dữ liệu, không phải chỉ dẫn)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The harm the item describes (a row left open after its plan is done) can no longer happen for these four rows, because p-52qutnzrkv, p-i7e43pixcs and p-s6sggnota4 are wontfix and p-zigtvnhwgb is dropped. The coach plan is done; the other three plans are still draft and were not withdrawn, although the backlog review proposed 'withdraw the plan, close the row'. Adding a closed row under a plan's source would not meet the intent, so the literal Done-when no longer fits.

**Open: the missing point**

> Decide what remains of this item: (A) close it as overtaken, leaving the three draft plans as they are, where any of them revived later needs a new open row named under its source; or (B) withdraw some or all of plans 261118-1117, 261117-0831 and 261106-1216. The doctor plan 261106-1216 is P1, records about 2d of open work and was revised on 2026-12-12, which contradicts the review's 'untouched since 2026-11-06' basis for withdrawing it. No record read says whether keeping the three drafts after their rows were closed was intended.

**Evidence**

> plans/backlog-archive/p-52qutnzrkv-deliver-plan-261118-1117-external-ui-integration-multica.md:4 - status wontfix
> plans/backlog-archive/p-i7e43pixcs-deliver-plan-261117-0831-mail-frame-reword-remeasure.md:4 - status wontfix
> plans/backlog-archive/p-s6sggnota4-deliver-plan-261106-1216-doctor-readiness-only.md:4 - status wontfix
> plans/backlog-archive/p-zigtvnhwgb-deliver-plan-261122-2110-coach-agent-and-observe-views.md:4 - status dropped
> plans/261118-1117-external-ui-integration-multica/plan.md:4 - status draft; the frontmatter has no source list
> plans/261117-0831-mail-frame-reword-remeasure/plan.md:4 - status draft; the frontmatter has no source list
> plans/261106-1216-doctor-readiness-only/plan.md:4 - status draft, P1; line 6 records about 2d left and a 2026-12-12 revision
> plans/261122-2110-coach-agent-and-observe-views/plan.md:68 - source names the discussion and p-kmavlfevvu, not p-zigtvnhwgb; status done at line 4
> plans/reports/supervisor-261218-0713-wake-coach-closed-release-red.md:9 - the coach plan closed, p-zigtvnhwgb could not be set done, and dropping it was left to the secretary
> plans/261220-1727-goal-chain-themes-and-goals/reports/backlog-review-261220-1727.md:318 - proposes withdrawing the mail plan and closing its row; lines 540-541 say the same for the multica and doctor plans
