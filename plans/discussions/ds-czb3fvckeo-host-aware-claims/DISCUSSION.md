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
ds-64l3h22msc (đang mở/tạm dừng, chưa có code, spike bus/connector chưa chạy). Vòng 4: owner yêu cầu liệt
kê rõ các tình huống sự cố trước khi chọn giải pháp (nêu ví dụ: máy mất mạng nhưng việc trên máy vẫn chạy). Danh mục ở
§3 "Tình huống sự cố" (S1-S11). V15 hoãn tới khi owner duyệt danh mục.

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
| V15 | Tín hiệu còn sống thuộc fgosd? ds-64l3h22msc D5: liveness là tín hiệu trên bus, "safe to lose", cái phải sống sót thì ghi Event Store trước; D10: connector nối fgosd các máy (Tailscale/LAN, tin bằng Identity pins); D13/D20/D21: việc một-lần-mỗi-project quyết bằng create-only ref trên origin, "no leader and no lease". Vậy tín hiệu = connector của fgosd (nhanh, có thể mất); quyết định giành lại = CAS trên ref origin (bền). fgosd chưa có code → cần sàn tạm (timer OS qua managed-unit door, D8) hoặc chờ | rõ phần đối chiếu; câu hỏi "im lặng thì tự giành hay báo supervisor" hoãn, chờ danh mục S1-S11 | Ràng buộc với ds-64l3h22msc: không nhân đôi bus/connector |

### Tình huống sự cố {#failure-scenarios}

Nháp vòng 4, chờ owner duyệt/bổ sung. "A" là máy đang giữ claim (hoặc là máy của sự kiện), "B" là máy khác.
Sự thật nền đã kiểm: land chỉ đọc `claim.base` của plan đang chạy để lấy footprint, **không kiểm máy giữ claim**
(`apps/fgos/src/wiring/land.rs:487-509`); `--advance`/`--release` chỉ chạy trên đúng máy giữ
(`apps/fgos/src/wiring/backlog_door.rs:1719-1761`); pid của máy khác luôn là `Unknown` (`packages/process/rust/src/facts.rs:225-228`).

| # | Tình huống | Trên máy A | B thấy gì | Hôm nay ra sao | Rủi ro chính |
|---|-----------|-----------|-----------|----------------|--------------|
| S1 | A chết hẳn (mất điện, hỏng phần cứng) | mọi tiến trình dừng | tín hiệu im; ref/event của A ngừng đổi | claim kẹt mãi; sự kiện của A mở mãi, supervisor B kẹt `done` | việc đứng vô thời hạn |
| S2 | A khởi động lại | tiến trình chết, máy về sau vài phút | im ngắn | claim vẫn của A, A tự tiếp được; head có tự dậy không: cần kiểm | giành nhầm nếu ngưỡng ngắn hơn thời gian reboot |
| S3 | A mất mạng hoàn toàn | tiến trình còn, nhưng agent gọi API mô hình thất bại → thực tế đứng; không push/land | im; ref không đổi | claim giữ nguyên; mạng về thì chạy tiếp | giành nhầm → hai máy làm khi A trở lại |
| S4 | A mất kết nối tới origin, còn API mô hình (ví dụ owner nêu) | agent làm tiếp, commit cục bộ; không land/claim/sync event được | im (nếu cũng mất peer); ref/event không đổi | khi mạng về, A vẫn land được dù claim đã bị giành, vì land không kiểm máy | hai máy cùng đổ code cho một plan; công việc trùng lặp |
| S5 | A mất liên lạc với máy khác (Tailscale/LAN), còn origin + API | làm việc bình thường, land bình thường | tín hiệu im, nhưng ref/event của A vẫn đổi trên origin | không ảnh hưởng | giành theo tín hiệu = giành nhầm chắc chắn |
| S6 | fgosd/connector của A chết, máy khoẻ | như S5 | như S5 | như S5 | như S5 |
| S7 | Phiên head trên A chết, máy khoẻ | supervisor A thấy qua pid (`head-gone`), khởi lại tại chỗ | không cần biết | đã có cơ chế cục bộ | không cần B can thiệp |
| S8 | A cài lại / mất state root → machine id mới | máy "mới" | máy cũ im mãi | claim của id cũ mồ côi; chính A cũng refuse `claim-machine-mismatch` | kẹt vĩnh viễn, phải sửa tay |
| S9 | Lệch đồng hồ giữa các máy | — | — | ngưỡng thời gian tính sai | giành sớm/muộn |
| S10 | Chủ động chuyển việc sang máy khác (không phải sự cố) | còn sống | — | không có cửa | phải sửa tay ref |
| S11 | Tách đôi: A và B mỗi bên nghĩ bên kia chết | cả hai còn chạy | — | origin là trọng tài duy nhất: bên không tới origin không ghi được claim | split brain nếu land không bị chặn (S4) |

Nhận xét của shaper (chưa duyệt): điều quyết định "việc của A có thể ảnh hưởng chung hay không" là A có tới được origin
không, chứ không phải tín hiệu peer; tín hiệu peer im (S5, S6) không chứng minh A chết. Lỗ hổng nặng nhất hiện có là
S4/S11: land không được chặn bởi quyền sở hữu, nên mọi giải pháp giành lại cần thêm chặn ở land (fencing).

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
- 2026-12-21 — Owner: "cần liệt kê rõ hơn các tình huống sự cố, khi đó mới quyết giải pháp được. nếu một máy bị mất
  mạng, nhưng những gì nó đang xử lý thì vẫn tiếp diễn trên máy đó". Shaper kiểm land (`land.rs:487-509`: không kiểm
  máy giữ claim) và viết danh mục S1-S11.

## 6. Thiết kế đã chốt {#design}

(Chưa có.)

## 7. Danh mục hạng mục / task {#tasks}

(Chưa có.)
