---
id: ds-hgasg5d34x
title: "Discovery: Retire the v1 `Observation` and `ObservationSource` once `WorkSource` moves (observe, priority low; when the Work layer resumes)"
status: settled
source:
  - p-l5qm6qo5zu
created: 2026-12-25
case: wf-run-1798159832619-6dfbddb7
---

# Discovery: Retire the v1 `Observation` and `ObservationSource` once `WorkSource` moves (observe, priority low; when the Work layer resumes)

discussion: open

## Hand-off

**Kết quả cần có.** Observe chỉ còn một hình dữ liệu đọc: bản ghi v2 (`RecordSource`). Phần đo dựa trên kho công việc cũ (Work) được bỏ, vì kho đó không còn ai ghi. Các số còn sống (token, lỗi gọi lệnh, lượt chạy, case) vẫn đọc được như trước. Ba số đo cuối của kho Work được giữ dưới dạng chữ trong tài liệu, không giữ code để tính lại.

**Ràng buộc.** Không xoá hay sửa sự kiện trong Event Store, cũng không xoá bản ghi snapshot đã có. Giữ khai báo sự kiện `work.*` (`packages/work-state/contracts/event-streams.v1.json`) vì phần tri thức còn đọc `work.add`. Đổi mọi nơi dùng và xoá đường cũ trong cùng một đợt (L10). Không thêm loại bản ghi mới cho Work.

**Không làm.** Số đo mới thay cho mục bị bỏ. Đổi cách ghi lỗi gọi lệnh (thuộc p-3sy6timboa). Xử lý các item Work cũ còn mở (thuộc p-xnycgqbmkn).

**Tiêu chí nghiệm thu.**

1. [core] Không còn `Observation`, `ObservationSource`, `WorkObservationSource`, `WorkSource` và `observe.observation.v1.json` trong code, contract và mô hình thành phần; test chỉ phục vụ chúng cũng được bỏ.
2. [core] `fgos metrics harness` không còn mục `work`. Các mục còn lại, gồm token và lỗi, cho cùng kết quả như trước trên cùng dữ liệu mẫu, và đọc từ bản ghi v2.
3. [core] `fgos metrics outcomes`, `entropy`, `snapshot` không còn trong lệnh, trợ giúp, skill `metrics` và tài liệu đang sống; gọi chúng thì nhận lỗi "unknown metrics subcommand" như mọi tên lạ.
4. [core] `fgos metrics faults` giữ nguyên các cờ và hình kết quả.
5. [core] `docs/platform/observe/spec.md` ghi quyết định bỏ, kèm bảng số đo cuối của kho Work (§6); không có script hay code nào ở lại trong repo để tính các số đó; các chỗ tài liệu sống còn chỉ tới ba lệnh trên được sửa; có một file trong `changelog.d/`.

**Điểm còn mở, không chặn.** (a) Kế hoạch của p-3sy6timboa cũng chuyển nguồn lỗi sang bản ghi v2: planner xếp thứ tự để chỉ một bên làm phần này. (b) Bản ghi snapshot cũ còn được đọc bằng `metrics query` hay chỉ nằm yên trên đĩa: planner chọn. (c) Dòng STR36 (số đo riêng cho từng lần sửa) lấy xu hướng entropy làm điều kiện mở; khi việc này xong, điều kiện đó không còn, dòng cần được xem lại. (d) `metrics case migrate` phải tiếp tục chạy được sau khi bỏ `metrics snapshot` (§3 dòng 11).

**Nguồn.** p-l5qm6qo5zu, ds-hgasg5d34x.

## 1. Trạng thái hiện tại

Vòng 3 (2026-12-27): owner chốt hướng cho số đo cũ: đo một lần rồi bỏ công cụ đo, không để code chết. Lệnh hiện có đã cho đủ số nên không cần viết script; số nằm ở §6. Phương án giữ mục `work` bị loại. Còn chờ owner chọn `Approve` ở câu hỏi duyệt Q2, thay cho Q1.

Vòng 2 (2026-12-25): quét lại code theo yêu cầu của owner, hiện trạng và đề xuất không đổi. Vòng 1 (2026-12-25, shaper): hai điểm discovery để mở đã có căn cứ trả lời. Lớp Work cũ không quay lại, nên không còn gì để chờ. Đề xuất: xoá nguồn Work cùng các lệnh chỉ sống nhờ nó, chuyển hai nguồn còn lại sang v2. Câu hỏi còn mở: Q1 (`q-ur2q5kg3sk`), bước duyệt của owner (đây là việc bỏ tính năng). Q1 đã quá hạn trả lời ngày 2026-12-25 nên mặc định được áp dụng: thảo luận vẫn mở, D1-D3 vẫn chỉ là đề xuất. Owner vẫn trả lời được Q1; khi owner chọn `Approve` thì mới chốt.

## 2. Mục tiêu & đề bài

Observe đang có hai hình dữ liệu đọc. Hình v1 còn ba nguồn: Work, transcript của Claude và lỗi gọi lệnh. Item gốc muốn chuyển cả ba sang v2 rồi xoá v1, nhưng để chờ tới khi "lớp Work hoạt động lại". Cần trả lời: còn phải chờ không, và nguồn Work nên chuyển hay nên xoá.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Căn cứ |
|---|---|---|---|
| 1 | Kho Work cũ đã bị xoá ngày 2026-12-16; việc nay đi qua cửa `fgos backlog` với loại sự kiện riêng. Điều kiện chờ của item không bao giờ tới. | rõ | commit `c59e306753`; `packages/work-item/contracts/work-item-event-streams.v1.json` |
| 2 | Không còn code sản phẩm nào ghi `work.add` hay `work.move`; chỉ còn test, dữ liệu mẫu và nơi đọc. | rõ | tìm chữ trên toàn repo, 2026-12-25 |
| 3 | Mục `work` của `metrics harness` đứng yên: toàn bộ lịch sử 772 item, từ 1/10 có 3, từ 1/11 có 1, từ 1/12 có 0. | đo thật | chạy `fgos metrics harness --since ...` ở repo này, 2026-12-25 |
| 4 | `metrics outcomes` và `metrics entropy` luôn trả rỗng và 0, vì hàm đọc trả giá trị cố định. | rõ | `packages/work-state/rust/src/work_source.rs:154-184` |
| 5 | `metrics snapshot` chỉ lưu điểm entropy, nên từ nay luôn lưu 0. Trên máy này chỉ có 1 snapshot từng được ghi. | đo thật | `packages/observe/rust/src/metrics_cli/snapshot.rs:70`; đếm trong `.fgos/observe` |
| 6 | Dự án khác dùng fgOS trên máy này: `pkm` và `_demo-ps` có 0 item Work; `skillstation` không trả lời lệnh. Máy fg-server2 chưa kiểm. | một phần | chạy cùng lệnh, 2026-12-25 |
| 7 | Transcript đã có đường v2 song song, có test đối chiếu với v1. | rõ | `packages/observe/rust/tests/transcript_records_test.rs:121`, `:186` |
| 8 | Số đo thay thế gần nhất đã có ở v2: đổi trạng thái kế hoạch (`fgos.plan.status`) và câu hỏi đã trả lời (`fgos.question.answered`). Chúng đo kế hoạch và câu hỏi, không đo item Work. | rõ | khai báo trong `packages/observe`, `packages/questions` |
| 9 | Kế hoạch 261216-2346 đã ghi ý "bỏ nguồn Work đóng băng" và nói rõ cần owner chọn vì mất số đo lịch sử. | rõ | `plans/261216-2346-work-item-leftovers-after-harden/plan.md:202` |
| 10 | Quét lại trên `origin/main` 432e69e156: dòng 2, 3, 4, 5 vẫn đúng. Bốn thành phần của điểm entropy đều lấy từ nguồn Work. Trong repo, không script, hook, CI hay gateway nào gọi ba lệnh; chỉ có code của chính chúng, test, danh sách lệnh, skill `metrics` và tài liệu. | rõ | `packages/observe/rust/src/metrics_cli/entropy.rs`; tìm chữ, 2026-12-25 |
| 11 | `metrics case migrate` gọi hàm chép snapshot cũ nằm trong `snapshot.rs`, nên không xoá trọn file đó được nếu chưa xử lý hàm này. | rõ, planner xử lý | `packages/observe/rust/src/metrics_cli/case.rs:124`; `snapshot.rs:220` |
| 12 | Test khoá ghi nhiều tiến trình dùng `metrics snapshot` làm lệnh ghi mẫu. Hành vi khoá còn sống, nên test phải chuyển sang lệnh ghi khác, không xoá. | rõ, planner xử lý | `packages/observe/rust/tests/store_lock_multiprocess.rs:85`, `:209` |

## 4. Quyết định đã chốt

Chưa có. Đề xuất chờ owner duyệt ở Q1; khi được duyệt thì có hiệu lực:

| ID | Đề xuất | Vì sao |
|---|---|---|
| D1 | Không chờ lớp Work nữa. | §3 dòng 1-2 |
| D2 | Xoá nguồn Work, mục `work` của `harness` và ba lệnh `outcomes`, `entropy`, `snapshot`; không chuyển sang v2. | §3 dòng 3-6, 8 |
| D3 | Chuyển nguồn transcript và nguồn lỗi sang v2 rồi xoá hình v1 trong cùng đợt. | §3 dòng 7; L10 |
| D4 | Số đo cũ của Work: đo một lần, ghi số vào tài liệu, bỏ công cụ đo. Không giữ code hay script. | owner, vòng 3 |

## 5. Q&A log

- 2026-12-25, vòng 1: shaper đo lại các lệnh, tra lịch sử, đề xuất D1-D3, hỏi owner duyệt (Q1).
- 2026-12-25 09:18 UTC, Q1 (`q-ur2q5kg3sk`): chưa có câu trả lời của owner, mặc định được áp dụng: "The discussion stays open." Đây không phải là duyệt; không quyết định nào được chốt.
- 2026-12-25, vòng 2: owner hỏi việc này bàn gì, lệnh mới ra sao, rồi yêu cầu quét lại code. Trả lời: không có lệnh mới. Quét lại xác nhận hiện trạng, thêm §3 dòng 10-12; đề xuất không đổi. Q1 vẫn chờ owner.

- 2026-12-27, vòng 3: owner hỏi "giữ số đo gì?"; shaper chạy `fgos metrics harness` và nêu ba số. Owner: "giữ số đo nên là script chạy 1 lần rồi vứt, đừng để code chết sau khi dùng xong". Ghi thành D4 (đề xuất); hỏi duyệt lại ở Q2 vì tiêu chí 5 đổi.

## 6. Thiết kế đã chốt {#design}

Bản đề xuất, chờ duyệt.

| Nguồn v1 | Ai đọc | Xử lý |
|---|---|---|
| Work (`WorkSource`) | mục `work` của `harness`; `outcomes`; `entropy`; `snapshot` | xoá cả nguồn lẫn nơi đọc |
| Transcript Claude | mục token của `harness` | `harness` đọc bản ghi v2 đã có |
| Lỗi gọi lệnh | `metrics faults`; mục lỗi của `harness` | đọc dưới dạng bản ghi v2 |

Sau đó xoá `Observation`, `ObservationSource` và file contract v1. Crate `packages/work-state/rust` chỉ chứa nguồn Work, nên cũng được bỏ; các contract JSON cạnh nó còn nơi dùng thì ở lại.

Số đo cuối của kho Work, để chép vào `docs/platform/observe/spec.md`. Lấy bằng `fgos metrics harness` trên repo này, máy fg-server, 2026-12-27, toàn bộ lịch sử, 772 việc:

| Số đo | p50 | p90 | Trung bình |
|---|---|---|---|
| Từ lúc tạo việc đến lúc giao xong (giờ) | 3,04 | 72,18 | - |
| Từ lúc bắt đầu làm đến lúc chờ duyệt (giờ) | 0,11 | 0,46 | - |
| Số lần người can thiệp mỗi việc | - | 2,0 | 1,01 |

Phương án đã xét và không chọn:

- Chuyển nguồn Work sang v2: thêm loại bản ghi mới để đọc một dòng dữ liệu không còn ai ghi.
- Xoá nguồn Work nhưng giữ ba lệnh trả rỗng: người đọc tưởng "0" là số đo thật.
- Để yên: hai hình dữ liệu cùng sống, chờ một điều kiện không xảy ra.

## 7. Danh mục hạng mục / task {#tasks}

### Bỏ hình v1 và phần đo Work {#task-retire-v1-observation}

- Mục tiêu: năm tiêu chí ở Hand-off. Quyết định: D1-D4. Item: p-l5qm6qo5zu. Liên quan: p-3sy6timboa (nguồn lỗi).
- Nơi chạm: `packages/observe`, `packages/work-state`, `packages/run-result/rust/tests`, `test/observe`, `packages/session-host/rust/tests/permissions.rs`, `apps/fgos` (nối dây, routes), `packages/host-runtime/contracts`, `packages/component-authority/model`, skill `metrics`, tài liệu observe và runner. Ước lượng: bỏ khoảng 1.000-1.500 dòng, thêm dưới 300; chưa lập danh sách file đầy đủ.
- Lệnh kiểm tra nháp: `cargo test -p fgos-observe -p fgos`, `fgos coding test run --base <điểm rẽ nhánh>`, và `rg` không còn thấy các tên ở tiêu chí 1.

## Kết quả của vòng discovery (trích, là dữ liệu)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The v1 surface and its users are located, but the change cannot be planned yet. The title and the tier-3 plan make the item wait on WorkSource moving when the Work layer (T7) resumes.

**Open: the missing point**

> (1) Has the Work layer (T7) resumed, or should this item go ahead without it? The tier-3 plan of 2026-12-03 leaves it out as waiting on that move. (2) Should WorkSource be ported to a RecordSource with new v2 Work kinds, or deleted together with the `metrics harness` work section? The search found readers of work.add/work.move and no writer, and the folded Work view behind the outcomes and entropy channels has no writer either. The item's Done-when assumes a port.

**Evidence**

> plans/261203-0930-tier-3-event-store-observe-session-host-protocol/plan.md:160 - p-l5qm6qo5zu 'waits on WorkSource moving (Work, T7)'
> plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/scan-tier-3.md:35 - open, waits on tier 7
> docs/platform/observe/decisions/observe-component-architecture.md:84 - retiring v1 when WorkSource moves was left as a backlog row
> packages/observe/rust/src/contract.rs:56-89 - Observation and ObservationSource are still defined
> packages/work-state/rust/src/work_source.rs:30-152 - WorkSource implements v1 ObservationSource over work.add and work.move events
> packages/work-state/rust/src/work_source.rs:7-9 - the folded Work view has had no writer since the Node Work store was deleted
> packages/observe/rust/src/scorecard.rs:324-380 - compute_work reads v1 work.added/moved/asked/answered observations
> apps/fgos/src/wiring/metrics_sources.rs:13-18 - v1 sources wired are claude-transcripts and work
> packages/observe/rust/src/metrics_cli/harness.rs:62-75 - harness collects v1 observations from those sources and invocation faults
> packages/observe/rust/src/metrics_cli/faults.rs:28-35 - metrics faults reads InvocationFaultsSource through v1
> packages/observe/rust/tests/transcript_records_test.rs:121,186 - the transcript source is already exercised through both records and v1 observations
> plans/261203-0930-tier-3-event-store-observe-session-host-protocol/plan.md:159 - moving fault writes onto the record door (p-3sy6timboa) is an open design decision; a read-side projection for faults would be a separate matter

### Item gốc (trích)

**Outcome (the item as written)**

> Retire the v1 `Observation` and `ObservationSource` once `WorkSource` moves (observe, priority low; when the Work layer resumes)
> 
> 
> # Why
> 
> Observe has two read shapes: the v1 `observe.observation.v1` with `ObservationSource` (`packages/observe/rust/src/contract.rs`), still used by `WorkSource` and the older `metrics` verbs, and the v2 record with `RecordSource`. The run sources already reach queries as v2 records.
> 
> # Done when
> 
> `WorkSource` and every v1 reader project v2 records through `RecordSource`; `Observation`, `ObservationSource` and `observe.observation.v1.json` are deleted in the same change with their tests (L10); `cargo test --workspace` and `npm test` are green.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> (1) Has the Work layer (T7) resumed, or should this item go ahead without it? The tier-3 plan of 2026-12-03 leaves it out as waiting on that move. (2) Should WorkSource be ported to a RecordSource with new v2 Work kinds, or deleted together with the `metrics harness` work section? The search found readers of work.add/work.move and no writer, and the folded Work view behind the outcomes and entropy channels has no writer either. The item's Done-when assumes a port.

Source: p-l5qm6qo5zu
