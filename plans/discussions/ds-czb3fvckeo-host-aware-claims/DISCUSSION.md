---
id: ds-czb3fvckeo
title: "Host-aware claims"
status: open
source: []
created: 2026-12-21
---

discussion: open

## 1. Trạng thái hiện tại

Vòng 2 (2026-12-21). Owner chọn phạm vi A (V13): một cơ chế sở hữu biết máy cho cả item lẫn sự kiện điều phối,
có đường phục hồi khi máy giữ chết, kèm dọn lệch spec/code. Chưa mint D-ID (mới một vòng). Owner (vòng 3): đi cả hai
cách đồng thời, mỗi máy phát tín hiệu còn sống, hỏi có phải cơ chế của fgosd. Đã kiểm: fgosd là thiết kế của
ds-64l3h22msc (đang mở/tạm dừng, chưa có code, spike bus/connector chưa chạy). Câu đang mở: V15 — khi tín hiệu im,
giành lại tự động hay chỉ báo động cho supervisor giành.

## 2. Mục tiêu & đề bài

Nháp (chưa duyệt): fgOS chạy trên nhiều máy chung một origin. Hiện chỉ claim của plan/discussion biết máy, và
nó không có cách phục hồi khi máy giữ chết. Hàng đợi sự kiện điều phối thì hoàn toàn không biết máy: hai supervisor
có thể cùng xử lý một việc, và việc chỉ máy A xử lý được có thể kẹt ở máy B. Đề bài: làm cho quyền sở hữu (của item
và của sự kiện điều phối) biết máy, có chủ rõ, và có đường phục hồi — phạm vi chính xác chờ owner (V13).

## 3. Vấn đề rõ / chưa rõ

| # | Vấn đề | Trạng thái | Ghi chú |
|---|--------|------------|---------|
| V1 | Claim thật duy nhất xuyên máy: ref `refs/fgos/claims/{plan,discussion}/<id>` trên origin; commit JSON `{holder, host, base, at, nonce}`, push create-only (`apps/fgos/src/wiring/backlog_door.rs:1403-1767`, `:1646`). Thua race → `held-other-machine:<host>` / `held-claimed:<role>` | rõ (đã kiểm) | Kèm event `work-item.artifact-claim-set/-released` (`packages/work-item/rust/src/model/event.rs:396-422`) |
| V2 | Claim ref không có liveness/TTL/takeover; máy giữ chết thì ref treo mãi, chỉ sửa tay | rõ | `docs/platform/work-state/spec.md:60` nói thẳng "No takeover" |
| V3 | Claim chỉ ghi role (free text, không kiểm với role của caller) + machine id; không session, không handle, commit không ký → mọi tiến trình trên cùng máy advance/release được dưới role bất kỳ | rõ | `packages/work-item/rust/src/model/artifact.rs:116`; Identity event thì có ký |
| V4 | Hai nguồn sự thật: lead-start `origin_hold` đọc frontmatter `plan.md` (host/lead) ở tip origin, không đọc ref (`apps/fgos/src/wiring/head_session/start.rs:392-428`) → claim chưa checkpoint thì máy khác có thể không thấy | rõ (đã kiểm) | |
| V5 | Ba khoá máy khác nhau: claim dùng Identity machine id; lead-start nhận cả handle; process liveness dùng OS hostname (`packages/process/rust/src/facts.rs:225-228`, remote → `Unknown`) | rõ | Không có ánh xạ giữa ba khoá trong claim |
| V6 | Spec lệch code: spec nói ref tự release khi `done`/`withdrawn` — door không làm (chỉ release khi handed-to-ready, `backlog_door.rs:708`); `supervision/spec.md:85,89` + `plan-contract.md:43` còn tả cơ chế frontmatter `land --paths` cũ; "parentless" sai với advance; chuỗi `held-other-machine` dựng ở 4 nơi; `planner_claim` (`portfolio.rs:691-716`) là code chết | rõ | Ứng viên dọn RUL11 |
| V7 | Hàng đợi sự kiện điều phối: một stream chung (`packages/supervision/rust/src/queue.rs`), open = raised − handled gộp từ mirror mọi máy; payload `{id, kind, ref, ts, reason, nextCommand}` — **không có trường máy/chủ**, không claim/lease | rõ (đã kiểm `queue.rs:160-165`) | Máy chỉ suy ra được từ ref `refs/fgos/events/<machine-id>` |
| V8 | Mỗi máy có thể có supervisor riêng: wake đọc Identity cục bộ, "live local holder beats remote" (`docs/platform/identity/spec.md:133`), trái `supervision/spec.md:261` ("role unique per project") → sau sync, hai supervisor có thể cùng xử lý một event | suy luận từ code, chưa thử trên 2 máy | |
| V9 | Event mắc kẹt: supervisor máy B không `session type`/đọc pane phiên ở máy A (resolve qua Identity cục bộ), nhưng `supervisor done` từ chối khi còn event mở → đóng mù hoặc kẹt `supervisor-stuck` | suy luận | `apps/fgos/src/wiring/supervision.rs:5995-6013, 6114-6125` |
| V10 | Trễ xuyên máy: supervision event `sealOnWrite:false` → chờ seal 300s + sync 300s (~10 phút); questions thì seal ngay. Ngưỡng help-overdue 30 phút của secretary chỉ có trong config/skill, không code nào đọc | rõ | `core/config-standard/eventStore.yaml`, `secretary.yaml:12` |
| V11 | Dedup ba kiểu: id ổn định sha256(kind|subject|ts) cho watcher; raise của caller luôn id mới (ts ms); "một lần mỗi refusal" của shaper là BTreeSet trong bộ nhớ một request server | rõ | `watcher.rs:495-499`, `head_request.rs:1663-1670` |
| V12 | Questions: asker có `machine`, nhưng chỉ bước default lọc theo máy; `question-answered` và `successor()` bỏ qua máy (spec questions:94,255 nói phải lọc) | rõ | `supervisor.rs:235-252` |
| V13 | Phạm vi chủ đề | owner chọn A (2026-12-21), chờ giữ ổn định qua vòng sau để mint D-ID | Một cơ chế sở hữu biết máy cho item + sự kiện điều phối, có phục hồi, dọn V6 |
| V14 | (owner chọn hướng 2026-12-21: hai cách đồng thời — tín hiệu còn sống mỗi máy + giành lại qua ref; chờ vòng sau để mint) Phục hồi khi máy giữ chết: không thể chứng minh máy kia còn sống nếu không có tín hiệu định kỳ; nền hiện tại cố ý không heartbeat ("no daemon", publish "never on a timer", `docs/platform/identity/spec.md` §5; git spec bỏ TTL/heartbeat lock). Ứng viên: (a) takeover tường minh có lý do + fencing bằng tip ref; (b) lease gia hạn định kỳ trên ref; (c) beacon máy định kỳ qua event store | đã có hướng | Remote liveness hiện là `remote` (chưa chứng minh) |
| V15 | Tín hiệu còn sống thuộc fgosd? ds-64l3h22msc D5: liveness là tín hiệu trên bus, "safe to lose", cái phải sống sót thì ghi Event Store trước; D10: connector nối fgosd các máy (Tailscale/LAN, tin bằng Identity pins); D13/D20/D21: việc một-lần-mỗi-project quyết bằng create-only ref trên origin, "no leader and no lease". Vậy tín hiệu = connector của fgosd (nhanh, có thể mất); quyết định giành lại = CAS trên ref origin (bền). fgosd chưa có code → cần sàn tạm (timer OS qua managed-unit door, D8) hoặc chờ | rõ phần đối chiếu; câu hỏi mở: im lặng thì tự giành hay báo supervisor | Ràng buộc với ds-64l3h22msc: không nhân đôi bus/connector |

## 4. Quyết định đã chốt

| D-ID | Quyết định | Vòng | Nguồn |
|------|-----------|------|-------|

## 5. Q&A log

- 2026-12-21 — Owner: "trước mắt cần quét code để đánh giá cơ chế claim hiện tại đang có những gì"; "cũng đồng thời
  tương tự cho các sự kiện điều phối". Shaper mở hai lượt quét song song (claim; sự kiện điều phối).
- 2026-12-21 — Kết quả quét ghi vào §3 V1-V12; shaper đối chiếu lại source cho V1, V4, V6 (release), V7, V8 (identity
  spec:133). Hỏi owner phạm vi (V13).
- 2026-12-21 — Owner trả lời V13: "A" (gom một cơ chế sở hữu biết máy cho item + sự kiện điều phối, có phục hồi,
  dọn lệch spec). Shaper quét tiếp identity spec §5 về liveness xuyên máy; hỏi V14.
- 2026-12-21 — Owner: "cần approach sự việc theo 2 cách đồng thời, mỗi máy cần phát tín hiệu còn sống, việc này là
  cơ chế của fgosd đúng không?" Shaper đối chiếu ds-64l3h22msc (D5, D7, D10, D13, D17, D20, D21): đúng hướng, nhưng
  fgosd chưa xây. Hỏi V15.

## 6. Thiết kế đã chốt {#design}

(Chưa có.)

## 7. Danh mục hạng mục / task {#tasks}

(Chưa có.)
