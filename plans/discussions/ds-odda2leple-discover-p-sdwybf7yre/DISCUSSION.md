---
id: ds-odda2leple
title: "Discovery: Failure ladder and caps (supervisor, priority medium; source: supervisor-review §7 T4)"
status: settled
source:
  - p-sdwybf7yre
created: 2026-12-24
case: wf-run-1798128768990-a15195fa
---

# Discovery: Failure ladder and caps (supervisor, priority medium; source: supervisor-review §7 T4)

discussion: open

## Hand-off

**Kết quả cần có.** Hệ thống không tự mở lại mãi agent dẫn một kế hoạch (lead). Sau 3 lần tự mở trong 60 phút cho cùng một kế hoạch, nó ngừng mở và báo cho agent giám sát (supervisor), để supervisor tạm dừng kế hoạch, sửa nguyên nhân hoặc hỏi owner. Các phần còn lại của thang xử lý lỗi dùng cơ chế đang có; đặc tả ghi rõ con số và ai làm ở từng mức.

**Ràng buộc.** Chủ sở hữu: component `supervision`. Dùng lại cách đếm lượt mở và cảnh báo `round-cap` đang có, không thêm cơ chế thứ hai. Không thêm khoá cấu hình, loại sự kiện, vai agent hay quyền mới.

**Không làm.** Phát hiện nhánh chính (main) bị đỏ và tìm người chịu trách nhiệm (việc p-ch3ylgdvwj). Hàng chờ merge (p-r3qqgwtcai, đã bỏ). Tự chạy `fgos git recover`. Đếm lượt supervisor tự tay mở lead.

**Tiêu chí nghiệm thu.**

1. [core] Đã có 3 lượt tự mở lead của một kế hoạch trong 60 phút gần nhất thì lần xét kế tiếp không mở nữa mà gửi supervisor một cảnh báo `round-cap`. Lượt bị từ chối vì hết chỗ chạy không tính, như hiện nay.
2. [core] Khi lượt cũ nhất đã quá 60 phút, hệ thống được mở lại mà không cần ai gỡ.
3. [core] Mỗi đợt chạm trần mới gửi một cảnh báo mới; trong cùng một đợt chỉ gửi một lần.
4. [core] Trần một lượt của planner và các trần khác giữ nguyên hành vi.
5. [core] Đặc tả supervision và hướng dẫn của supervisor ghi: thang bốn mức với con số ở §6, và việc phải làm khi nhận `round-cap` của một lead (tạm dừng kế hoạch, sửa nguyên nhân, hoặc hỏi owner; không chỉ đóng cảnh báo).
6. [debt-ok][live-proof: head:supervisor] Bảy ngày sau khi bản mới được kích hoạt, đếm lại sự kiện: không kế hoạch nào có quá 3 lượt tự mở lead trong 60 phút.

**Điểm còn mở, không chặn.** Cách đưa thời điểm của lượt mở vào hàm quyết định do planner chọn.

**Nguồn.** p-sdwybf7yre, ds-odda2leple.

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-25, shaper): đã trả lời năm điểm discovery để ngỏ bằng số đo từ kho sự kiện của hai máy. Bốn điểm đã có cơ chế hoặc đã bị quyết định sau thay thế. Còn đúng một lỗ hổng: số lần tự mở lại lead không có trần. Các quyết định ở §4 có hiệu lực khi owner duyệt.

## 2. Mục tiêu & đề bài

Khi một việc tự động thất bại, hệ thống phải tự chữa trong giới hạn, rồi chuyển lên đúng người, không lặp mãi và không im lặng. Bốn mức đã chốt trong đợt rà soát supervisor (SR-D4, thang L0 tự chữa, L1 người nộp tự sửa, L2 supervisor, L3 owner; `plans/discussions/ds-4pnwlztwq7-supervisor-review/DISCUSSION.md`), nhưng các con số và người sửa ở L2 thì chưa. Discussion này chốt phần đó và tách ra phần thật sự phải viết mã.

## 3. Vấn đề rõ / chưa rõ

Số đo: sự kiện supervision từ 2026-12-04 đến 2026-12-25 (khoảng 21 ngày) trên fg-server và fg-server2, đã bỏ bản trùng.

| # | Điểm | Trạng thái | Căn cứ |
|---|---|---|---|
| 1 | L1: hai lần bị từ chối cùng một mã trên một nhánh thì lead xin supervisor giúp. Luật này đang dùng. Yêu cầu trợ giúp nêu `land-conflict-aborted`: 11, `land-base-overlap`: 5, mọi lý do. Không thấy yêu cầu nào ghi đúng câu mẫu "hai lần"; chưa đo được lead có đếm đúng hay không. | rõ, giữ số 2 | `docs/platform/supervision/spec.md:301`, `domains/coding/skills/fgos-coding-delivering/references/land-refusals.md` |
| 2 | Lead không có trần mở lại (`max_rounds: None`). Trong 37 kế hoạch được tự mở lead, 32 kế hoạch không bao giờ quá 2 lượt trong một giờ; 5 kế hoạch có từ 4 lượt, cao nhất là 26 lượt trong 64 phút (`261220-1505-fast-p-e3tmgbbeuw`, khoảng 2-3 phút một lượt). Chưa rõ nguyên nhân của ca 26 lượt. | rõ: đặt trần 3 lượt trong 60 phút | `packages/supervision/rust/src/sources.rs:58` |
| 3 | Một nguyên nhân cũ đã sửa: kế hoạch chỉ còn phase tạm dừng vẫn bị mở lead (p-f7i2dktbjg). Ngày 2026-12-22, sau bản sửa đó, vẫn có kế hoạch được mở 3 lượt trong 3 phút (`261222-2218-native-addon-dev-host-small-fixtures`). | rõ | kho sự kiện |
| 4 | Bộ đếm hiện có đếm cả đời kế hoạch, nên chỉ đặt `max_rounds: 3` sẽ khoá nhầm kế hoạch chạy nhiều ngày. Phải đếm trong cửa sổ thời gian. | rõ | `packages/supervision/rust/src/keeper.rs:291` |
| 5 | Mã cảnh báo `round-cap` cố định theo kế hoạch, còn hàng đợi bỏ mọi mã đã từng gửi, kể cả đã xử lý. Không đổi mã theo đợt thì lần chạm trần thứ hai sẽ im lặng. | rõ | `keeper.rs:341`, `packages/supervision/rust/src/queue.rs:310` |
| 6 | "Kẹt X nhịp" nói về mục trong hàng chờ merge, mà hàng chờ đó đã bỏ. Kế hoạch đứng yên đã có cảnh báo sau 60 phút (71 lần trong kỳ đo), lead kết thúc lượt khi còn phase dở có cảnh báo riêng (47 lần). | rõ: không cần X mới | `core/attention/definitions/plan-no-progress.query.json` |
| 7 | Người sửa ở L2: nhánh thì lead mở lại (hoặc phiên kế nhiệm của shaper, planner) sửa qua một lượt chạy; main đỏ thì một việc backlog và một kế hoạch nhỏ có lead riêng. Cách này đã chạy: `261223-0952-fast-p-2gepw5ndww`, `261223-0936-fast-p-k3wbwxevmc`. | rõ: không cần phiên mới | `plans/backlog.md` |
| 8 | Main đỏ không còn dừng việc land: kế hoạch ghi người chịu trách nhiệm rồi đi tiếp (D-ADR0086, xong nghĩa là người khác dựa vào được), quyết định sau SR-D4. Trong kỳ đo có 53 yêu cầu trợ giúp báo main đỏ; dừng hết mỗi lần như vậy sẽ rất đắt. | rõ: bỏ phần đóng băng | `core/instructions/ready-plan-runs-unattended.md` |
| 9 | Tự chạy `fgos git recover` cho `land-recovery-required`: chỉ 3 yêu cầu trợ giúp nêu mã này, lần cuối 2026-12-07. | rõ: không đáng làm | kho sự kiện |

## 4. Quyết định đã chốt

Có hiệu lực khi owner duyệt.

| ID | Quyết định | Vì sao |
|---|---|---|
| D1 | L1: N = 2, đếm theo cùng một mã từ chối trên cùng một nhánh, rồi xin supervisor giúp. Giữ luật đang có. | §3 dòng 1 |
| D2 | Trần tự mở lead: 3 lượt trong 60 phút trượt cho mỗi kế hoạch. Chạm trần thì ngừng mở và cảnh báo supervisor; qua cửa sổ thì được mở lại. Là hằng số, không phải khoá cấu hình. | §3 dòng 2-5: chỉ chạm 5 trong 37 kế hoạch, và chặn nhầm thì chờ tối đa 60 phút |
| D3 | Không có số X mới; dùng các cảnh báo đứng yên đang có. | §3 dòng 6 |
| D4 | Không có phiên sửa lỗi riêng ở L2; supervisor điều phối, không sửa mã. | §3 dòng 7 |
| D5 | Main đỏ không đóng băng việc land; phần này của SR-D4 (thang bốn mức) được thay thế. L0 không tự chạy `fgos git recover`. | §3 dòng 8, 9 |

## 5. Q&A log

- 2026-12-25, vòng 1: shaper đo và đề xuất D1-D5, rồi xin owner duyệt trong một câu hỏi (kho câu hỏi giữ mã và câu trả lời).

## 6. Thiết kế đã chốt {#design}

| Mức | Ai | Làm gì | Giới hạn, rồi chuyển đi đâu |
|---|---|---|---|
| L0 | máy | tự mở lại lead đã mất | 3 lượt trong 60 phút, rồi L2 |
| L1 | lead hoặc phiên giữ nhánh | cập nhật nhánh, kiểm tra lại, land lại | 2 lần từ chối cùng mã, rồi L2 |
| L2 | supervisor | mở lại, tạm dừng, xếp thứ tự, chạy khôi phục Git, chuyển main đỏ thành việc có chủ | cần đổi mục tiêu hoặc quyền thì L3 |
| L3 | owner | trả lời câu hỏi | - |

Phần mới chỉ nằm ở dòng L0. Bộ phận tự mở phiên (keeper) đã ghi mọi lượt mở vào kho sự kiện; nó đếm số lượt của kế hoạch trong 60 phút gần nhất. Đủ 3 thì gửi `round-cap`, mã cảnh báo gắn với đợt đó. Kế hoạch được tạm dừng thì keeper vốn đã không mở lead.

```mermaid
flowchart LR
  G[Lead mất] --> Q{Đã mở 3 lượt trong 60 phút?}
  Q -->|chưa| S[Keeper mở lead]
  S -->|lại mất| G
  Q -->|rồi| R[Cảnh báo round-cap]
  R --> V[Supervisor: tạm dừng, sửa nguyên nhân hoặc hỏi owner]
  Q -->|cửa sổ trôi qua| S
```

## 7. Danh mục hạng mục / task {#tasks}

### Trần tự mở lại lead {#task-lead-restart-cap}

- Mục tiêu: các tiêu chí ở phần Hand-off. Quyết định: D1-D5. Item: p-sdwybf7yre. Liên quan, độc lập: p-ch3ylgdvwj (phát hiện main đỏ).
- Nơi chạm dự kiến: `packages/supervision/rust/src/keeper.rs`, `packages/supervision/rust/src/sources.rs`, `packages/supervision/rust/tests/keeper.rs`, `apps/fgos/src/wiring/supervision.rs`, `docs/platform/supervision/spec.md`, `core/skills/fgos-supervisor/references/plans-and-releases.md` (và bản sinh ra từ nó), `changelog.d/`.
- Ước tính, chưa kiểm chứng: 60-120 dòng kèm test. Lệnh kiểm tra nháp: `cargo test -p fgos-supervision --test keeper`.

## Kết quả của vòng discovery (trích, là dữ liệu)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The L0-L3 levels are settled (SR-D4) and the loop-cap mechanism exists (needs.maxRounds, raising needs-judgement), but the values and the owner of the L2 fix are not decided, and part of the ladder predates later decisions.

**Open: the missing point**

> (1) N: whether the L1 attempt cap is the existing rule 'two refusals of one code on one branch, then coordination-help' or another number and counting unit. (2) The lead restart cap: the number and the window it is counted over, and what happens at the cap (park or ask); the lead's need carries max_rounds: None today. (3) X: what 'an item stuck X ticks' counts now that the merge queue row p-r3qqgwtcai is wontfix, and its value. (4) The L2 fixer session: who repairs a branch or trunk when the submitter cannot, given that the supervisor never implements or lands code. (5) Whether SR-D4's 'red trunk freezes the queue' still holds, since D-ADR0086 says a plan records trunk red with an owner and goes on.

**Evidence**

> plans/discussions/ds-4pnwlztwq7-supervisor-review/DISCUSSION.md:123 - SR-D4 fixes L0 self-heal (retry, regenerate, git recover), L1 N attempts, L2 supervisor (including red trunk freezes the queue, item stuck X ticks), L3 owner only via a supervisor question; lead restarts capped the same way. No numbers.
> plans/discussions/ds-4pnwlztwq7-supervisor-review/DISCUSSION.md:282 - T4 waits for T7 (orchestration-skeleton) for its events and caps; only the levels are settled.
> plans/discussions/ds-yb4uz2p6hz-orchestration-skeleton/DISCUSSION.md:458 - OS-D13: the loop cap belongs to the domain frame; over the cap raises needs-judgement. It does not set N, X or a lead restart cap.
> packages/supervision/rust/src/keeper.rs:352 - the keeper already raises round-cap when a need's max_rounds is used up.
> packages/supervision/rust/src/sources.rs:58 - the running plan's lead need has max_rounds: None, so lead restarts are uncapped in the keeper.
> core/skills/fgos-supervisor/references/plans-and-releases.md:47 - a live lead with no progress is stopped and restarted; no restart limit is stated.
> docs/platform/supervision/spec.md:301 - after two refusals of one code on one branch the lead raises coordination-help; a killed land is fgos git recover.
> domains/coding/skills/fgos-coding-delivering/references/land-refusals.md:10 - land-recovery-required is raised to the supervisor, which runs git recover by hand; it is not automatic for the lead.
> core/config-standard/watcher.yaml:41 - stuckWakeLimit: 15 exists, but it counts wakes of a stuck supervisor (core/watcher/definitions/supervisor-stuck.query.json), not a stuck item.
> plans/backlog-archive/p-r3qqgwtcai-merge-queue-with-independent-review-supervisor.md:4 - the sibling merge-queue row is status wontfix (dropped).
> core/instructions/ready-plan-runs-unattended.md:24 - D-ADR0086 (2026-12-11): trunk red gets a named owner and the plan goes on, later than SR-D4 (2026-11-19).

### Item gốc (trích)

**Outcome (the item as written)**

> Failure ladder and caps (supervisor, priority medium; source: supervisor-review §7 T4)
> 
> 
> # Why
> 
> L0 self-heal (auto `git recover`), L1 attempt cap N, L2 events (cap, gone, cross-plan, red trunk freezes the queue, stuck X), L3 only through supervisor questions; the same cap for lead restarts. Open: N, X, and the L2 fixer session. Goes with p-r3qqgwtcai.
> 
> # Done when
> 
> One owning test per ladder transition; N, X and the fixer session are decided first.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> (1) N: whether the L1 attempt cap is the existing rule 'two refusals of one code on one branch, then coordination-help' or another number and counting unit. (2) The lead restart cap: the number and the window it is counted over, and what happens at the cap (park or ask); the lead's need carries max_rounds: None today. (3) X: what 'an item stuck X ticks' counts now that the merge queue row p-r3qqgwtcai is wontfix, and its value. (4) The L2 fixer session: who repairs a branch or trunk when the submitter cannot, given that the supervisor never implements or lands code. (5) Whether SR-D4's 'red trunk freezes the queue' still holds, since D-ADR0086 says a plan records trunk red with an owner and goes on.

Source: p-sdwybf7yre
