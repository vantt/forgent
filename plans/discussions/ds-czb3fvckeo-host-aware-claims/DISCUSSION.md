---
id: ds-czb3fvckeo
title: "Host-aware claims and orchestration events: host id on every claim and coordination event, and pinning an item to a host"
status: settled
source:
  - p-4eaehl47am
created: 2026-12-21
---

discussion: settled

## Bàn giao cho planner

- **Outcome.** Quyền sở hữu item và sự kiện điều phối biết máy, có chủ rõ, tự phục hồi khi máy giữ không còn, và
  không máy nào đã mất quyền làm thay đổi main hay trạng thái chung.
- **Source.** `p-4eaehl47am`; discussion `ds-czb3fvckeo`; quyết định D1-D5 (§4), quyết định ghim (§3 V20) và gợi ý
  máy (§3 V21) của owner; lời mở của owner ở §5 (commit `5a23baf68c`).
- **Constraints.** Origin là trọng tài duy nhất; không daemon, không timer mới (dùng timer OS sẵn có); không component
  mới; L10: đổi contract claim thì chuyển mọi caller và xoá đường cũ cùng đợt; không bao giờ tự xoá việc của máy mất
  quyền; không nhân đôi bus/connector của ds-64l3h22msc.
- **Non-goals.** Xây fgosd/connector/bus; đổi cơ chế khoá cục bộ (holder-lock); liveness pid trong một máy (S7 giữ
  nguyên).
- **Tiêu chí nghiệm thu (owner duyệt dấu 2026-12-21).**
  1. `[core]` Claim ref mang epoch, handle, chữ ký máy; mọi caller (admission, planner claim, fast lane, lead-start)
     dùng một door; `planner_claim` và các bản dựng refusal trùng bị xoá.
  2. `[core]` Land từ chối `claim-lost` khi máy không giữ đúng epoch trên origin; test cho S4/S11; nhánh không bị đụng.
  3. `[core]` Sự kiện item epoch cũ không được tính khi gộp và hiện thành mục xem lại; test offline-rồi-về.
  4. `[core]` Presence ref mỗi máy cập nhật qua timer sẵn có; staleness đo theo đồng hồ người quan sát (test lệch đồng hồ).
  5. `[core]` Supervisor máy còn sống tự giành sau T, ghi lý do, báo owner; `--handoff`; `machine retire`.
  6. `[core]` Sự kiện điều phối có `ownerMachine`; `supervisor done` chỉ chờ sự kiện của máy mình; chuyển theo khi giành;
     `successor()`/`question-answered` lọc theo máy.
  7. `[debt-ok]` Spec work-state, supervision, questions, identity, plan-contract khớp code (V6), changelog.d cho hành vi
     người dùng thấy.
  8. `[core]` Ghim máy là ràng buộc cứng: đặt/gỡ ghim qua cửa work-item cho cả row lẫn plan, ghim đi theo item vào
     claim; chỉ máy được ghim nhận item; máy ghim chết thì không tự giành mà raise sự kiện cho owner; item không ghim
     theo D4.
  9. `[core]` Gợi ý máy là ưu tiên mềm: đặt/gỡ qua cửa work-item cho row và plan; admission và việc giao ưu tiên máy
     được gợi ý khi máy đó sống; máy đó chết hoặc bận thì máy khác vẫn nhận; không chặn gì.
  10. `[core][live-proof: supervisor]` Thử thật trên hai máy (fg-server, fg-server2): rút mạng một máy, máy kia giành,
     máy về bị `claim-lost`.

- **Điểm mở chỉ chặn một phần.** Tín hiệu nhanh qua connector chờ fgosd (ds-64l3h22msc); không chặn T1-T5.


## 1. Trạng thái hiện tại

Vòng 11 (2026-12-21), **settled**. Owner chọn A cho V21: thêm "gợi ý máy" là ưu tiên mềm, tách khỏi ghim cứng (V20).
Đã chốt D1-D5, cộng quyết định ghim (V20) và gợi ý (V21) của owner ghi ở §3. Khối bàn giao ở đầu file là bản cuối.
Chờ land: `held-low-disk` trên fg-server2 và xung đột add/add với `5a23baf68c` cần supervisor rebase (sự kiện
`1fc0fe2614d23e2f`, `812e2e11d17a7735`); trạng thái `settled` qua door chỉ đặt sau khi land.

## 2. Mục tiêu & đề bài

fgOS chạy trên nhiều máy chung một origin. Hiện chỉ claim của plan/discussion biết máy, và
nó không có cách phục hồi khi máy giữ chết. Hàng đợi sự kiện điều phối thì hoàn toàn không biết máy: hai supervisor
có thể cùng xử lý một việc, và việc chỉ máy A xử lý được có thể kẹt ở máy B. Đề bài: làm cho quyền sở hữu (của item
và của sự kiện điều phối) biết máy, có chủ rõ, và có đường phục hồi — phạm vi theo D1, cộng ghim item vào máy (V20).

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
| V17 | Ai bấm giành khi P3(b) cũ quá T: tự động (supervisor máy còn sống, ghi lý do, báo owner) hay supervisor nhận sự kiện rồi tự quyết | owner chọn A (2026-12-21): supervisor máy còn sống tự giành, ghi lý do, báo owner một dòng; T mặc định 30 phút, chỉnh trong config; chờ vòng sau để mint | Có P2 thì giành nhầm chỉ tốn công trùng |
| V18 | Chủ sở hữu theo authority model (`fgos coding authority locate`): claim ref → `work-item`; máy, khoá, presence → `identity`; hàng đợi sự kiện → `supervision`; chặn ở land → `land`. Không cần component mới | rõ | presence đặt ở `identity` là đề xuất của shaper |
| V19 | Cửa nào chặn theo epoch: land và claim đi qua origin nên chặn cứng được; nhưng `backlog set/link` ghi event cục bộ, chạy được khi offline — chặn cứng thì máy offline không ghi được gì | owner chọn A (2026-12-21): land và claim chặn cứng trên origin (`claim-lost`); sự kiện item mang epoch, ghi được cả khi offline, khi gộp thì sự kiện epoch cũ không được tính mà hiện thành mục cho chủ mới xem; tạm, chờ vòng sau để mint | |
| V20 | Ghim item vào máy (row nguồn p-4eaehl47am: "an item can be pinned to a host before or through its whole life"). Hôm nay: plan có fact `host` đọc từ frontmatter (`packages/supervision/rust/src/portfolio.rs:336`); có `host` khác máy mình thì admission giữ `held-other-machine` (`:509`), và chỉ máy đó trông/khởi lại lead (`placement`, `:528-575`). Nhưng không có cửa đặt/gỡ ghim (`backlog-door.v1.json` không có cờ host), row chưa thành plan thì không ghim được, và D4 (tự giành khi quá T) chưa nói gì về item đã ghim | owner chọn A (2026-12-21): ghim là ràng buộc cứng; đặt/gỡ qua cửa work-item cho row và plan, đi theo item vào claim; chỉ máy được ghim nhận; máy ghim chết thì raise sự kiện cho owner, không tự giành; item không ghim theo D4 | Owner duyệt chốt không hỏi lại |
| V21 | Lời mở của owner (commit `5a23baf68c`) nêu hai use case: (1) **gợi ý** máy sẽ làm item trước khi claim/giao; (2) **ghim** cả vòng đời, chỉ khi máy đó nhả thì máy khác mới được lấy. V20 đã phủ (2). (1) là ưu tiên mềm, chưa có trong thiết kế; V20 đã loại phương án hai mức (C) khi chưa thấy lời mở | owner chọn A (2026-12-21): gợi ý là ưu tiên mềm, đặt qua cùng cửa work-item; admission và việc giao ưu tiên máy được gợi ý khi máy đó sống; máy đó chết/bận thì máy khác vẫn nhận; không chặn; ghim giữ nguyên như V20 | |

### Tình huống sự cố {#failure-scenarios}

Vòng 4, owner duyệt vòng 5. "A" là máy đang giữ claim (hoặc là máy của sự kiện), "B" là máy khác.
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

Nhận xét của shaper (thành nguyên tắc của D3): điều quyết định "việc của A có thể ảnh hưởng chung hay không" là A có tới được origin
không, chứ không phải tín hiệu peer; tín hiệu peer im (S5, S6) không chứng minh A chết. Lỗ hổng nặng nhất hiện có là
S4/S11: land không được chặn bởi quyền sở hữu, nên mọi giải pháp giành lại cần thêm chặn ở land (fencing).

### Phương án xử lý (đề xuất vòng 5, chốt thành D3) {#proposal}

Nguyên tắc: origin là trọng tài duy nhất; một máy chỉ gây ảnh hưởng chung khi tới được origin, nên **chặn ở cửa ghi
chung (fencing)** quan trọng hơn **đoán máy kia sống hay chết**. Có chặn thì giành nhầm chỉ tốn công trùng, không hỏng main.

- **P1 — Bản ghi sở hữu có số thế hệ (epoch).** Ref claim hiện có (`refs/fgos/claims/<kind>/<id>`) thêm `epoch` (tăng
  mỗi lần giành/chuyển), handle phiên, và chữ ký khoá máy (Identity §5a, đã có). Một ref cho mọi loại sở hữu (plan,
  discussion, sự kiện dự án-một-lần), cùng mẫu D21 của ds-64l3h22msc.
- **P2 — Chặn ở cửa (fencing).** Land, `claim --advance/--release`, và các cửa đổi trạng thái item kiểm, ngay trên
  origin, rằng máy mình còn giữ đúng epoch. Mất thì từ chối `claim-lost`; nhánh và commit giữ nguyên, raise một sự
  kiện cho chủ mới quyết gộp hay bỏ. Không bao giờ tự xoá việc. Đóng S4, S11.
- **P3 — Hai tín hiệu sống.** (a) Nhanh, có thể mất: connector của fgosd (khi fgosd có). (b) Bền: mỗi máy cập nhật
  `refs/fgos/presence/<machine-id>` trên origin, đi kèm timer OS đã có (`mailbox-sync`/`watcher-tick`,
  `packages/distribution/rust/src/timer.rs:1-8`), không thêm timer mới, chi phí một push/máy/chu kỳ, không theo số claim.
  "Cũ" đo bằng: giá trị ref không đổi suốt T kể từ lúc chính máy quan sát thấy (đồng hồ của người quan sát, không so
  đồng hồ giữa máy, đóng S9). Đọc kết hợp: (a) im + (b) tươi = A sống, chỉ mất peer (S5, S6) → không giành; (b) cũ = A
  không tới origin (S1-S4) → được giành, an toàn nhờ P2.
- **P4 — Cửa chuyển chủ.** `claim --handoff` (chủ động, S10) và giành khi P3(b) cũ quá T (T > thời gian reboot, S2).
  Máy bị cài lại: `identity machine retire <id>` làm mọi claim của id cũ giành được ngay (S8).
- **P5 — Sự kiện điều phối có máy chủ.** Lúc raise gán `ownerMachine` (máy của phiên/plan mà sự kiện nói tới; sự kiện
  dự án-một-lần thì theo máy giữ claim). Chỉ supervisor máy chủ xử lý; `supervisor done` chỉ chờ sự kiện của máy mình.
  Máy chủ bị giành (P4) thì sự kiện chuyển theo. Đóng V8, V9; mỗi máy một supervisor là hợp lệ, spec sửa theo.
- **P6 — Dọn lệch (V6).** Lead-start đọc ref thay frontmatter (V4); một nơi dựng chuỗi refusal; release khi
  `done`/`withdrawn` như spec; bỏ `planner_claim` chết; sửa spec cũ.

| Tình huống | Xử lý |
|-----------|-------|
| S1 chết hẳn | P3(b) cũ quá T → giành (P4); sự kiện chuyển theo (P5) |
| S2 reboot | T lớn hơn reboot → không giành; về là chạy tiếp |
| S3 mất mạng hẳn | như S1 nếu quá T; A về thì gặp `claim-lost` (P2), việc giữ trên nhánh |
| S4 mất origin, còn API | A làm tiếp; quá T thì bị giành; A về không land được (P2), raise để chủ mới gộp/bỏ |
| S5/S6 mất peer / fgosd chết | P3(b) tươi → không giành; báo "connector down" |
| S7 head chết | như hôm nay, cục bộ |
| S8 cài lại máy | `machine retire` (P4) |
| S9 lệch đồng hồ | đo theo đồng hồ người quan sát (P3) |
| S10 chuyển chủ động | `--handoff` (P4) |
| S11 tách đôi | bên không tới origin không giành, không land được (P2) |

Phụ thuộc: P3(a) chờ fgosd (ds-64l3h22msc); P1, P2, P3(b), P4-P6 không chờ.

## 4. Quyết định đã chốt

| D-ID | Quyết định | Vòng | Nguồn |
|------|-----------|------|-------|
| D1 | Phạm vi: một cơ chế sở hữu biết máy cho cả item (plan, discussion) lẫn sự kiện điều phối, có đường phục hồi khi máy giữ không còn, kèm dọn lệch spec/code (V6) | 2→6 | owner "A" vòng 2, giữ nguyên tới vòng 6 |
| D2 | Hai cách đồng thời: mỗi máy phát tín hiệu còn sống (nhanh, có thể mất — connector của fgosd theo ds-64l3h22msc D5/D10), còn việc giành lại là thao tác bền trên ref ở origin; tín hiệu là bằng chứng, không phải quyết định | 3→6 | owner vòng 3, giữ qua vòng 4-6 |
| D3 | Hình dạng P1-P6 (§3 "Phương án xử lý"): claim ref có epoch + handle + chữ ký máy; chặn ở cửa theo epoch; tín hiệu bền là ref presence mỗi máy trên origin đi kèm timer OS sẵn có, đo cũ theo đồng hồ máy quan sát; cửa handoff, giành khi cũ quá T, retire máy; sự kiện điều phối có máy chủ; dọn lệch V6 | 5→7 | shaper vòng 5, owner "ok" và không sửa qua vòng 6-7 |
| D4 | Khi tín hiệu bền của máy giữ cũ quá T, supervisor của máy còn sống tự giành, ghi lý do, báo owner một dòng; T mặc định 30 phút, khoá config | 6→7 | owner "A" cho V17 |
| D5 | Chặn hai mức: land và lệnh claim kiểm epoch cứng trên origin (`claim-lost`); sự kiện item mang epoch, ghi được kể cả offline, khi gộp sự kiện epoch cũ không được tính mà hiện thành mục cho chủ mới xem | 7→8 | owner "A" cho V19, "ok đồng ý" vòng 8 |

## 5. Q&A log

- 2026-12-21 09:00 — Lời mở (owner qua Miu, commit `5a23baf68c` trên main, shaper chỉ thấy ở vòng 10): "Upgrade the
  claim mechanism, and make every watcher, keeper and supervisor coordination event carry the id of the host it came
  from, so orchestration decides by machine and one machine never takes work another already holds." Use case:
  owner gợi ý máy trước khi item được claim/giao; owner ghim cả vòng đời item vào một máy, chỉ sau khi máy đó nhả thì
  máy khác mới lấy. Câu cần chốt: pin nằm ở đâu, owner ghi thế nào, máy ghim chết/mất thì sao, đọc điều phối lọc theo
  máy thế nào. Bằng chứng: row và workflow case chỉ có trên fg-server chặn supervisor trên fg-server2
  (checkpoint-row-invalid; q-fserjjgffs).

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
- 2026-12-21 — Owner: "ok, vậy cách xử lý là sao". Shaper kiểm timer OS đã có (`timer.rs`) và đề xuất P1-P6; hỏi V17.
- 2026-12-21 — Owner trả lời V17: "A". Shaper chạy `fgos coding authority locate` (V18), mint D1, D2; hỏi V19.
- 2026-12-21 — Owner trả lời V19: "A". Shaper mint D3, D4; dựng §6, khối bàn giao nháp, §7 T1-T5; chờ owner duyệt.
- 2026-12-21 — Owner: "ok đồng ý" (§6, §7, bộ dấu tiêu chí). Shaper mint D5. Mở row thì gặp near-duplicate
  `p-4eaehl47am` (row nguồn có sẵn); đóng row trùng `p-o2fecug62k` (wontfix, lý do trùng), link `p-4eaehl47am --source
  discussion:ds-czb3fvckeo`. Row nguồn có yêu cầu ghim máy chưa được thiết kế; hỏi V20 trước khi chốt.
- 2026-12-21 — Owner trả lời V20: "A". Shaper thêm ghim vào §6/§7/tiêu chí 8, chốt discussion, giao planner.
- 2026-12-21 — Land bị `held-low-disk`; raise supervisor `1fc0fe2614d23e2f`. Owner hỏi "land xong chưa". Shaper phát
  hiện lời mở `5a23baf68c` trên main (xung đột add/add), gộp nó vào file, mở lại để hỏi V21.
- 2026-12-21 — Owner trả lời V21: "A". Shaper thêm gợi ý vào §6/§7/tiêu chí 9, chốt lại.

## 6. Thiết kế đã chốt {#design}

**Bài toán.** fgOS chạy một project trên nhiều máy chung một origin. Hôm nay chỉ plan/discussion có claim biết máy
(ref `refs/fgos/claims/<kind>/<id>`), và claim đó kẹt mãi khi máy giữ chết; land không kiểm ai giữ claim, nên máy đã
mất quyền vẫn đổ code vào main; hàng đợi sự kiện điều phối không biết máy, nên hai supervisor có thể cùng xử lý một
sự kiện, còn sự kiện của máy chết thì kẹt (§3 V1-V12, S1-S11).

**Nguyên tắc.** Origin là trọng tài duy nhất. Một máy chỉ ảnh hưởng tới trạng thái chung khi tới được origin, nên an
toàn đến từ việc **chặn ở cửa theo epoch**, không từ việc đoán máy kia sống hay chết. Có chặn thì giành nhầm chỉ tốn
công trùng, không hỏng main, và việc trên máy mất mạng không bao giờ bị xoá (D2, D3).

**Thành phần (chủ sở hữu theo authority model, V18; không component mới).**

1. **Claim có epoch** (`work-item`). Ref claim mang `{holder, host, handle, epoch, base, at, nonce}`, ký bằng khoá máy
   của Identity. Epoch tăng ở mỗi lần giành hoặc chuyển chủ. Một kiểu ref cho plan, discussion và việc một-lần-mỗi-
   project. Nhả khi item về `done`/`withdrawn`. Lead-start đọc ref thay frontmatter; một nơi dựng refusal.
2. **Chặn hai mức** (`land`, `work-item`; D5). Mức cứng: land, `claim --advance/--release/--handoff` kiểm trên
   origin rằng máy mình giữ đúng epoch, không thì `claim-lost`; nhánh và commit giữ nguyên, một sự kiện được raise cho
   chủ mới quyết gộp hay bỏ. Mức mềm: sự kiện item (`backlog set/link`) mang epoch, ghi được kể cả khi offline; lúc
   gộp, sự kiện epoch cũ không được tính và hiện thành mục cần chủ mới xem.
3. **Tín hiệu sống** (`identity`). Bền: mỗi máy cập nhật `refs/fgos/presence/<machine-id>` trên origin, đi kèm các
   timer OS sẵn có (`mailbox-sync`, `watcher-tick`), không timer mới. Máy quan sát coi là cũ khi giá trị không đổi suốt
   T tính theo đồng hồ của chính nó. Nhanh: connector của fgosd khi fgosd có (ngoài phạm vi, ds-64l3h22msc); chỉ làm
   phân biệt sớm "mất peer" với "mất origin", không bao giờ một mình quyết giành.
4. **Ghim và chuyển chủ** (`work-item`, `supervision`). Ghim máy (V20): fact `host` của item đặt/gỡ qua cửa
   work-item cho cả row và plan, đi theo item vào claim; item đã ghim chỉ máy đó nhận, và khi máy đó chết thì raise sự
   kiện cho owner thay vì tự giành. Gợi ý máy (V21): fact mềm, cùng cửa; admission và việc giao ưu tiên máy được gợi ý
   khi máy đó sống, không chặn máy khác. Với item không ghim: `claim --handoff` (chủ động); giành tự động bởi supervisor máy còn sống
   khi presence của máy giữ cũ quá T (mặc định 30 phút, lớn hơn thời gian reboot), ghi lý do, báo owner một dòng (D4);
   `identity machine retire <id>` làm claim của máy đã cài lại giành được ngay.
5. **Sự kiện điều phối có máy chủ** (`supervision`). Lúc raise gán `ownerMachine` (máy của phiên/plan mà sự kiện nói
   tới; việc một-lần-mỗi-project theo máy giữ claim). Chỉ supervisor máy chủ xử lý; `supervisor done` chỉ chờ sự kiện
   của máy mình; khi máy chủ bị giành, sự kiện chuyển theo. Mỗi máy một supervisor là hợp lệ (sửa supervision spec
   §6). `successor()` và `question-answered` lọc theo máy của asker như questions spec đã nói (V12).

```mermaid
flowchart LR
  subgraph A[Máy A - giữ claim]
    AW[agent làm việc] --> AL[land / claim]
    AP[timer OS] --> PR
  end
  subgraph O[origin]
    CR[(claim ref + epoch)]
    PR[(presence ref A)]
    MAIN[(main)]
  end
  subgraph B[Máy B]
    BS[supervisor B] -- đọc, đo theo đồng hồ B --> PR
    BS -- cũ quá T: giành, epoch+1 --> CR
  end
  AL -- kiểm epoch --> CR
  AL -- epoch đúng --> MAIN
  AL -. epoch cũ: claim-lost, việc giữ trên nhánh .-> BS
```

**Bảng tình huống → xử lý**: §3 "Phương án xử lý".

## 7. Danh mục hạng mục / task {#tasks}

### T1 — Claim có epoch, một door {#task-claim-epoch}
Mục tiêu: §6 thành phần 1. D-ID: D1, D3. Chủ: `work-item`. Đi trước T2, T4, T5.
Verify nháp: `fgos coding test run --base <branch point>` trên crate work-item và wiring backlog_door/start.

### T2 — Chặn hai mức {#task-fencing}
Mục tiêu: §6 thành phần 2. D-ID: D3, D5. Chủ: `land`, `work-item`. Cần T1.
Verify nháp: test land `claim-lost` (S4/S11) và test gộp sự kiện epoch cũ.

### T3 — Presence ref mỗi máy {#task-presence}
Mục tiêu: §6 thành phần 3 (phần bền). D-ID: D2, D3. Chủ: `identity`. Song song với T1.
Verify nháp: test staleness theo đồng hồ người quan sát; doctor row nếu thêm phụ thuộc runtime.

### T4 — Ghim và chuyển chủ {#task-takeover}
Mục tiêu: §6 thành phần 4, gồm ghim máy (V20) và gợi ý máy (V21). D-ID: D3, D4. Chủ: `work-item`, `supervision`. Cần T1, T3. Khoá config T mới vào
`core/config-standard` + `core/config-schema`.
Verify nháp: test giành sau T, handoff, retire; item ghim không bị tự giành, đặt/gỡ ghim và gợi ý trên row và plan, gợi ý không chặn máy khác.

### T5 — Sự kiện điều phối có máy chủ {#task-event-owner}
Mục tiêu: §6 thành phần 5. D-ID: D1, D3. Chủ: `supervision`, `questions`. Cần T1, T4.
Verify nháp: test hai supervisor hai máy không cùng xử lý; `done` không kẹt vì sự kiện máy khác.
