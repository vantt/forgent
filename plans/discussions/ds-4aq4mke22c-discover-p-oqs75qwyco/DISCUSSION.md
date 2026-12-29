---
id: ds-4aq4mke22c
title: "Discovery: A peers-granted head keeps its pid namespace (agent confinement, priority medium)"
status: open
source:
  - p-oqs75qwyco
created: 2026-12-24
case: wf-run-1798144983534-3d820b6b
planner: head:shaper-ds-4aq4mke22c
host: fg-server-sqs7es
---

# Discovery: A peers-granted head keeps its pid namespace (agent confinement, priority medium)

discussion: open

## Hand-off

**Kết quả cần có.** Hai agent thư ký (secretary) và giám sát (supervisor) chạy trong vùng cách ly như mọi agent khác: chỉ thấy tiến trình của chính mình, không đụng được phiên Claude nào khác trên máy. Chúng nhắn các agent khác bằng mailbox (hộp thư của fgOS). Quyền `peers`, và phần mã chỉ phục vụ quyền đó, bị xoá.

Kết quả này **thay** điều kiện hoàn thành gốc của p-oqs75qwyco: bỏ yêu cầu "ListAgents thấy peer và SendMessage tới nơi hai chiều", giữ yêu cầu "có pid namespace riêng, không gửi tín hiệu được cho tiến trình của máy, không ghi được đăng ký, khoá, socket của phiên khác".

**Ràng buộc.** Chủ sở hữu: `agent-confinement` (vùng cách ly), `session-host` (bảng quyền), `agent-mailbox` (kênh nhắn). Chỉ gỡ, không thêm verb, kênh hay quyền mới. Gỡ hết trong một đợt, không để lại đường cũ (L10). Chỉ xoá phần chỉ phục vụ quyền `peers`; chế độ chạy không có pid namespace còn ai dùng thì giữ.

**Không làm.** Verb để supervisor trả lời peer nào còn sống, hay công bố đăng ký và socket thay cho agent. Tăng tốc mailbox. Đổi cách các phiên Claude do người mở nhắn nhau.

**Tiêu chí nghiệm thu.**

1. [core] Không vai agent nào còn quyền `peers`; mọi agent khởi động bằng `fgos session start` có pid namespace riêng.
2. [core] Có test chứng minh: từ trong vùng cách ly của secretary và supervisor không thấy và không gửi tín hiệu được cho tiến trình bên ngoài, và không thấy đăng ký, khoá, socket phiên của máy. Mở rộng test đang sở hữu hành vi này, không thêm bộ test mới.
3. [core] Resource `peer-sessions` và các nhánh mã, contract, test chỉ phục vụ nó đã được xoá.
4. [core] Đặc tả và hướng dẫn của secretary, supervisor chỉ còn nói mailbox (và gõ vào pane, riêng supervisor, cho phiên bị kẹt).
5. [core][live-proof: head:supervisor] Sau khi bản mới được kích hoạt: secretary và supervisor khởi động thật, gửi mail cho nhau hai chiều có đánh thức, và các lệnh thường ngày của chúng (`session read`, `session stop`, `supervisor queue`) vẫn chạy.

**Điểm còn mở, không chặn.** Có việc nào khác của hai agent này ngầm dựa vào việc thấy tiến trình của máy hay không: planner rà khi lần dấu mã; tiêu chí 5 kiểm lại khi chạy thật.

**Nguồn.** p-oqs75qwyco, ds-4aq4mke22c. Bản song sinh của cùng việc: ds-kbwo4uvgiy (chưa ai nhận), discussion này thay nó.

## 1. Trạng thái hiện tại

Vòng 2 (2026-12-29, shaper). Vòng 1 nói SendMessage tới secretary và supervisor không hoạt động. Điều đó đúng ngày 2026-12-25 nhưng **nay sai**: từ 2026-12-26 hai agent này nhắn được nhau hai chiều. Đề xuất vẫn là gỡ quyền, với lý do khác: đường nhắn này chạy được nhưng gần như không ai dùng, còn lỗ hổng vẫn mở. Câu hỏi duyệt cũ (q-ta6d2k6hsn) được thay bằng câu hỏi mới có tiền đề đúng. Đang chờ owner duyệt.

## 2. Mục tiêu & đề bài

Quyền `peers` cho secretary và supervisor nhìn cả bảng tiến trình của máy và ghi thư mục phiên chung của Claude Code, để dùng SendMessage (công cụ Claude nhắn phiên Claude khác). Cái giá: hai agent này dừng được mọi tiến trình cùng user, kể cả run supervisor, và xoá hoặc sửa được đăng ký của phiên khác. Owner chấp nhận cái giá đó ngày 2026-11-18 và 2026-11-19, khi mailbox mới chạy. Cần chọn: xây cách giữ SendMessage mà bịt lỗ hổng, hay bỏ SendMessage cho hai agent này.

## 3. Vấn đề rõ / chưa rõ

Đo lại ngày 2026-12-29 trên fg-server, Claude Code 2.1.358. fg-server2 chưa đo.

| # | Điểm | Trạng thái | Căn cứ |
|---|---|---|---|
| 1 | Lỗ hổng đang mở: cả hai agent chạy trong pid namespace của máy (`pid:[4026531836]`) | rõ, đo được | `agent-binding.json` của `head-secretary-miu-27` và `head-supervisor-forgent-395` |
| 2 | SendMessage tới chúng hoạt động. Socket của secretary (`/run/user/1000/cc-socks/1428881.sock`) đang nghe; 21:07 ngày 2026-12-29 supervisor nhận một tin của secretary và gửi trả một tin, báo thành công. Thay kết luận "không ai nhắn được" của vòng 1 | rõ, đo được | `ss -xl`; bản ghi hội thoại của `head-supervisor-forgent-393` |
| 3 | Nơi gắn socket đã đổi: các lần khởi động còn lưu từ 2026-11-27 gắn `/tmp/cc-socks` (không phiên nào nghe lúc đo vòng 1); từ 12:03 ngày 2026-12-26 mọi lần gắn `/run/user/1000/cc-socks`, đúng chỗ các phiên đang nghe | rõ, đo được | `launcher.sh` của từng lần chạy |
| 4 | Vì sao đổi: commit b09424b0c8 (2026-12-26 00:00) đưa đúng thư mục runtime và vị trí socket của máy cho resolver | suy luận từ nội dung và thời điểm commit, chưa chứng minh. Giả thuyết `--remount-ro` của vòng 1 bỏ | `git show b09424b0c8` |
| 5 | Vì đường gắn nay đúng chỗ, hai agent cũng ghi được vào thư mục socket đang dùng thật của các phiên khác | suy luận từ lệnh gắn đọc-ghi; không thử ghi | `launcher.sh` (`--bind`) |
| 6 | SendMessage hầu như không được dùng: 3 lần gửi trong 808 bản ghi hội thoại của hai agent từ 2026-11-27 (2 lần ngày 2026-11-28, 1 lần ngày 2026-12-29), nhận 1 tin. Cùng các bản ghi đó có khoảng 686 lệnh gửi mailbox. Phiên secretary đang sống chưa có bản ghi nên không tính | rõ, đo được | bản ghi hội thoại dưới `.fgos/assignments/head-{secretary,supervisor}*/` |
| 7 | Mailbox đang chạy. 45 mail gần nhất còn trong số liệu: từ lúc ghi tới lúc giao, một nửa dưới 11 giây, 5% lâu hơn 31 phút | rõ, đo được | `fgos mailbox status` |
| 8 | Mailbox đã là kênh chính thức giữa các agent; SendMessage bị loại khỏi thang kênh vì không có bản ghi hay báo cáo giao | rõ | `plans/discussions/ds-h3fvnp6qbt-head-communication-and-requests/DISCUSSION.md` §3 dòng 4 |
| 9 | SP-D6 (2026-11-19) cho phép ba cách tới một phiên: mailbox, SendMessage, gõ vào pane | sẽ bị thu lại còn hai nếu owner duyệt | `plans/discussions/ds-nmk2mz6vkk-secretary-supervisor-powers/DISCUSSION.md` §4 |
| 10 | Giữ SendMessage mà bịt hẳn lỗ hổng thì phải công bố đăng ký thay cho agent, dựa vào định dạng tệp không tài liệu của Claude Code, và cần thí nghiệm có tài khoản thật. Hành vi đó đã đổi giữa các bản: dự đoán từ 2.1.337 trái với đo thật ở 2.1.340 | rõ | hai báo cáo spike dẫn ở phần cuối |
| 11 | Có đường nửa chừng: chỉ thêm `--unshare-pid`, giữ hai thư mục chung. Bịt được phần gửi tín hiệu; SendMessage đã chạy hai chiều kiểu này ở 2.1.340 (dựng tay). Không bịt phần ghi đăng ký, khoá, socket của phiên khác, và hai agent dễ trùng tên tệp vì cùng có pid nhỏ trong namespace riêng | đo ở 2.1.340, chưa thử với agent do fgOS khởi động | `plans/261208-1813-confinement-live-after-rc/reports/two-peer-spike.md`; `plans/261124-1853-confinement-to-rust/reports/cage-pid-namespace-spike.md` |

## 4. Quyết định đã chốt

Có hiệu lực khi owner duyệt.

| ID | Quyết định | Vì sao |
|---|---|---|
| D1 | Gỡ quyền `peers` khỏi secretary và supervisor, xoá resource `peer-sessions`; hai agent có pid namespace riêng | §3 dòng 1, 5, 6: lỗ hổng mở để giữ một đường nhắn gần như không dùng |
| D2 | Mailbox là kênh nhắn duy nhất của hai agent này; gõ vào pane giữ nguyên cho supervisor với phiên bị kẹt. Thu hẹp SP-D6, thay hai quyết định ngày 2026-11-18 và 2026-11-19 về quyền này | §3 dòng 6-9 |
| D3 | Không xây verb trả lời peer còn sống và không công bố đăng ký thay agent | §3 dòng 6, 10, 11 |

## 5. Q&A log

- 2026-12-25, vòng 1: shaper đo và đề xuất D1-D3, rồi xin owner duyệt trong một câu hỏi (kho câu hỏi giữ mã và câu trả lời).
- 2026-12-29, vòng 2: supervisor báo (theo yêu cầu của secretary) rằng tiền đề của câu hỏi đã sai. Shaper đo lại, xác nhận SendMessage nay hoạt động hai chiều, sửa §3 và lý do của D1-D3, giữ đề xuất gỡ, thêm đường nửa chừng (§3 dòng 11) vào các lựa chọn, và hỏi lại owner thay cho q-ta6d2k6hsn.

## 6. Thiết kế đã chốt {#design}

Gỡ, không xây. Bảng quyền bỏ `peers`; bước dựng quyền không còn thêm `peer-sessions`; resolver bỏ hai chỗ gắn thư mục phiên; driver bwrap luôn thêm `--unshare-pid --as-pid-1`; run supervisor bỏ nhánh riêng cho agent không có pid namespace nếu không còn ai dùng. Khi đó secretary và supervisor đi đúng đường khởi động mà shaper, planner và lead đang đi. Mail vào và ra qua cổng yêu cầu của agent như hiện nay.

## 7. Danh mục hạng mục / task {#tasks}

### Gỡ quyền `peers` {#task-remove-peers-grant}

- Mục tiêu: toàn bộ §6, một việc, một đợt. Quyết định: D1, D2, D3.
- Điểm chạm đã thấy: `packages/session-host/contracts/head-permissions.v1.json`, `packages/session-host/rust/src/permissions.rs`, `packages/execution/engine/src/transport_round/session_attempt.rs`, `packages/execution/engine/src/confinement/policy/resolver.rs`, `packages/execution/engine/src/confinement/driver/bwrap.rs`, `packages/run-supervisor/rust/src/controller/launch.rs`, `apps/fgos/src/wiring/head_session/start.rs`, `apps/fgos/src/wiring/unit_run_host/session_attempt.rs`, các contract và golden đi kèm, `core/skills/fgos-secretary/SKILL.md`, `core/skills/fgos-supervisor/references/answers-and-help.md`, `docs/platform/agent-confinement/spec.md` §9.1, `docs/platform/run-supervisor/spec.md`.
- Kiểm (nháp): `fgos coding test run --base <branch point>`, rồi `fgos release check --worktree <path>`.

## Dữ liệu discovery để lại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The code change point for --unshare-pid is known, but the design for the done-when is not settled. The 2026-12-07 spike (code reading and stand-in, Claude Code 2.1.337) predicts peer failure under --unshare-pid; the 2026-12-09 live run (2.1.340, hand-launched, one shared writable sessions directory) shows success.

**Open: the missing point**

> Whether, on the current Claude Code, an fgOS-launched peers head under --unshare-pid stays listed alive and exchanges SendMessage both ways while unable to write other sessions' registration, key or socket; this includes how its own registration and socket get published and how two confined heads avoid colliding on the same in-namespace pid names. It needs a live two-head run from an unconfined host shell.

**Evidence**

> packages/execution/engine/src/confinement/driver/bwrap.rs:957-976 - a launch with the peer-sessions resource gets no --unshare-pid --as-pid-1
> packages/execution/engine/src/confinement/policy/resolver.rs:348-399 - the session socket directory and the session registry are bound with the grant's read-write access
> packages/execution/engine/src/transport_round/session_attempt.rs:105-107 - a grant with peers adds peer-sessions read-write
> packages/session-host/contracts/head-permissions.v1.json:119-161 - supervisor and secretary both have peers true, while the item and spec 9.1 name only the secretary
> plans/261124-1853-confinement-to-rust/reports/cage-pid-namespace-spike.md:7-10 - verdict: ListAgents and SendMessage do not work under --unshare-pid with today's shared registry and sockets
> plans/261124-1853-confinement-to-rust/reports/cage-pid-namespace-spike.md:46-49 - confined heads would register under tiny in-namespace pids and clobber each other's files
> plans/261124-1853-confinement-to-rust/reports/cage-pid-namespace-spike.md:64-69 - answering liveness through a supervisor verb also depends on Claude Code, which has no switch for it
> plans/261208-1813-confinement-live-after-rc/reports/two-peer-spike.md:54-72 - live success under --unshare-pid with a shared sessions directory and a plain host peer; rerun with the real peers head launch before closing

### Việc gốc (nguyên văn)

**Outcome (the item as written)**

> A peers-granted head keeps its pid namespace (agent confinement, priority medium)
> 
> 
> # Why
> 
> Today the secretary head drops `--unshare-pid` so Claude Code's SendMessage/ListAgents can verify peers; measured by OPC 2026-11-18: it lists the whole host process table and can `kill(2)` any same-user process (the run supervisor included). Since 2026-11-19 (owner decision, option A) both peer-sessions mounts are read-write so the head's own Claude Code registers and listens beside its peers; the head can therefore also delete or rewrite other sessions' registrations, keys and sockets. Tighter design: keep the pid namespace and answer peer liveness (and, if needed, SendMessage delivery) through a head-request socket verb the supervisor answers outside the sandbox, and publish the head's own registration and socket from the supervisor so the head no longer writes the shared session registry and socket directory. Evidence: `docs/platform/agent-confinement/spec.md` §9.1 grant `peer-sessions`; `plans/261118-0947-session-verb-for-agent-sessions/reports/phase-07b.md`, `reports/phase-07d.md`. Residual (OPC review of the one-session-record change, 2026-11-19): with read-write peer-sessions the head writes its own `<pid>.json`, so the CLI session name and socket Identity records for it are self-declared.
> 
> # Done when
> 
> A peers-granted head runs with `--unshare-pid`, ListAgents shows peers alive and SendMessage arrives both ways; a test proves it cannot signal a host process nor write another session's registration, key or socket.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.
> 
> 2026-12-09 (supervisor): the two-peer spike of plan `261208-1813-confinement-live-after-rc` found the peer path LIVE on Claude Code 2.1.340: ListAgents and SendMessage work both ways with and without `--unshare-pid` (`plans/261208-1813-confinement-live-after-rc/reports/two-peer-spike.md`). That was a hand-launched pair, not an fgOS-launched head. The row stays open: close it only after a head started by `fgos session start` runs with `--unshare-pid` and the done-when above (peers alive, mail both ways, no host signal, no write to another session's registration) is proven.

**Open point**

> Whether, on the current Claude Code, an fgOS-launched peers head under --unshare-pid stays listed alive and exchanges SendMessage both ways while unable to write other sessions' registration, key or socket; this includes how its own registration and socket get published and how two confined heads avoid colliding on the same in-namespace pid names. It needs a live two-head run from an unconfined host shell.

Source: p-oqs75qwyco
