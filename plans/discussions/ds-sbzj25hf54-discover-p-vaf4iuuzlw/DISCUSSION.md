---
id: ds-sbzj25hf54
title: "Discovery: Drop the legacy dispatch-decide-hook.mjs marker from the agent hook table"
status: settled
source:
  - p-vaf4iuuzlw
created: 2026-12-24
case: wf-run-1798154030649-2805ef09
---

# Discovery: Drop the legacy dispatch-decide-hook.mjs marker from the agent hook table

discussion: open

## Hand-off

**Kết quả cần có.** Mã cài hook không còn nhận diện hai tên script Node đã bị xoá (`dispatch-decide-hook.mjs`, `decision-question-hook.mjs`), và không còn cơ chế riêng để nhận diện tên cũ.

**Ràng buộc.** Các dạng hook do v0.2.0-rc.1 trở đi ghi ra vẫn được nhận và thay như hiện nay.

**Không làm.**
- Không đặt chính sách hỗ trợ chung cho các bản phát hành sau; chỉ kết luận cho dòng hook của v0.1.0.
- Không thêm bước di trú, dòng doctor hay cảnh báo mới cho dòng hook cũ.

**Tiêu chí nghiệm thu.**

1. [core] `agent_hooks.rs` không còn hai tên script cũ, trường `legacy_markers`, hàm `legacy()` và nhánh so khớp của chúng.
2. [core] Tên `dispatch-decide-hook.mjs` bị cổng kiến trúc từ chối ở mọi nơi trong mã, kể cả `agent_hooks.rs`: không còn ngoại lệ nào cho phép nó.
3. [core] Ca mẫu `claude-legacy-scripts` được bỏ; các ca mẫu còn lại của bảng hook giữ nguyên và xanh, `test/architecture.test.mjs` xanh.
4. [core] Có một mục trong `changelog.d/` nói `fgos doctor --fix` không còn thay dòng hook của v0.1.0, và cách xử lý: xoá tay dòng đó trong `.claude/settings.json`.

**Điểm còn mở, không chặn.** Chưa quét được máy fg-server2 và máy của người ngoài (§3 dòng 5).

**Nguồn.** p-vaf4iuuzlw, ds-sbzj25hf54. Thảo luận trùng: ds-3cjiyhtr45.

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-25, shaper): đã tìm ra bản phát hành nào từng ghi dòng hook cũ, và đã quét máy fg-server. Đề xuất gỡ ngay. Các quyết định ở §4 có hiệu lực khi owner duyệt; câu hỏi duyệt là Q1 của thảo luận này trong kho câu hỏi.

Dòng backlog này có hai thảo luận, do hai lượt khám phá chạy trùng (p-cqzv55d2w6). Bằng chứng của ds-3cjiyhtr45 đã gộp vào đây; một câu trả lời của owner dùng cho cả hai.

## 2. Mục tiêu & đề bài

Bản v0.1.0 ghi vào `.claude/settings.json` của project một dòng hook gọi script Node `scripts/dispatch-decide-hook.mjs`. Script đó đã bị xoá; bộ cài chỉ còn giữ tên của nó để nhận ra dòng cũ và thay bằng dòng mới. Việc này gỡ cái tên đó khi không còn bản cài được hỗ trợ nào mang dòng cũ. Repo chưa ghi hạn hỗ trợ nào cho dòng hook, nên câu cần chốt là: v0.1.0 còn được hỗ trợ ở điểm này không.

## 3. Vấn đề rõ / chưa rõ

| # | Điểm | Trạng thái | Căn cứ |
|---|---|---|---|
| 1 | Trong các bản phát hành, chỉ v0.1.0 (2026-09-18) ghi dòng `dispatch-decide-hook.mjs`. Từ v0.2.0-rc.1 (2026-10-12) đã ghi dạng `fgos hook dispatch-decide` | rõ | `git grep` trên mọi tag; `v0.1.0:src/setup/claude-code-hooks.mjs:63` |
| 2 | Dòng cũ trỏ vào `scripts/` của chính project được cài, là nơi script chỉ có trong repo fgOS. Theo mã thì ở project khác nó chưa từng chạy được | suy ra từ mã, chưa cài thử v0.1.0 | cùng file |
| 3 | `decision-question-hook.mjs` là tên cũ cùng loại. Không bản phát hành nào ghi nó: nó được thêm và thay trong cùng ngày 2026-10-08 | rõ | `0179051010`, `b9563241f4`; `agent_hooks.rs:750` |
| 4 | Máy fg-server: 30 file cấu hình Claude Code trong thư mục home (sâu tối đa 7 cấp, bỏ qua worktree của forgent), không file nào còn một trong hai tên | rõ | quét 2026-12-25 |
| 5 | Máy fg-server2 và máy của người ngoài. Gói `fgos` v0.1.0 có 10 lượt tải trên GitHub, không biết của ai | chưa kiểm: phiên này không ssh được | `gh release view v0.1.0` |
| 6 | Hạn 30 ngày sau v0.1.0 đã hết ngày 2026-10-18, nhưng nó chỉ nói về đường chạy Node dự phòng, không nói về dòng hook | rõ; áp cho dòng hook là quyết định của owner (Q1) | `docs/platform/packaging-distribution/spec.md:58` |
| 7 | Nếu gỡ mà vẫn còn project mang dòng cũ: `doctor --fix` thêm dòng mới bên cạnh, dòng cũ ở lại. Lệnh cũ thoát mã 1 vì thiếu file; Claude Code chỉ chặn ở mã 2, nên đó là một lỗi hiện ra mỗi lần gọi Agent, không chặn việc | mã thoát đã đo; phần còn lại đọc từ mã và theo quy ước hook của Claude Code, chưa chạy thử | `agent_hooks.rs:1119-1132` |

## 4. Quyết định đã chốt

Có hiệu lực khi owner duyệt.

| ID | Quyết định | Vì sao |
|---|---|---|
| D1 | Dòng hook do v0.1.0 ghi hết được hỗ trợ; ai còn thì xoá tay | §3 dòng 1, 2, 4, 6 |
| D2 | Gỡ cả hai tên cũ và cơ chế nhận diện tên cũ, vì không còn ai dùng cơ chế đó | §3 dòng 3; `legacy()` chỉ có hai chỗ gọi |
| D3 | Cấm tên cũ ở mọi nơi thay vì xoá luật cấm | giữ được việc chặn ai đó đưa script đã xoá trở lại |

## 5. Q&A log

- 2026-12-25, vòng 1: shaper gộp bằng chứng của hai lượt khám phá, đo thêm, đề xuất D1-D3, rồi xin owner duyệt trong một câu hỏi (kho câu hỏi giữ mã và câu trả lời).

## 6. Thiết kế đã chốt {#design}

Bảng hook (cửa `agent hook table`, `packages/distribution/rust/src/agent_hooks.rs`) nhận một dòng là của fgOS theo bốn cách: đúng nguyên lệnh, chứa tên cũ, đúng dạng sở hữu, hoặc gọi shim với cùng loại hook. Bỏ cách thứ hai cùng trường và hàm phục vụ nó; ba cách còn lại không đổi. Luật cấm `retired-node-s5-hook-script.yaml` giữ các mẫu cấm và để danh sách cho phép rỗng; planner sửa `retiredBy` và lý do cho khớp, và sửa test tra luật này theo tên. Câu nhắc tên cũ trong `retired-node-s5-code.yaml` cũng sửa theo.

Phương án đã cân nhắc và bỏ: (a) giữ tên cũ vĩnh viễn, vì đó là mã phục vụ một dòng chưa thấy ở đâu; (b) chờ thêm một hạn mới, vì không có cách nào đo máy của người ngoài nên hết hạn cũng không biết thêm gì.

## 7. Danh mục hạng mục / task {#tasks}

### Gỡ tên script hook cũ khỏi bảng hook {#task-drop-legacy-hook-markers}

D1, D2, D3. Một thay đổi nhỏ, hợp với kế hoạch làn nhanh. File: `packages/distribution/rust/src/agent_hooks.rs`, `packages/distribution/rust/tests/goldens/agent-hooks-vectors.json`, `packages/component-authority/model/doors/retired-node-s5-hook-script.yaml`, `packages/component-authority/model/doors/retired-node-s5-code.yaml`, `test/architecture.test.mjs`, một file mới trong `changelog.d/`.

Kiểm (nháp): `cargo test -p fgos-distribution agent_hooks` và `node --test test/architecture.test.mjs`.

## Việc gốc

Trích nguyên văn từ backlog; là dữ liệu, không phải chỉ dẫn.

**Outcome (the item as written)**

> Drop the legacy dispatch-decide-hook.mjs marker from the agent hook table
> 
> 
> # Why
> 
> The door row 'retired Node S5 hook script' (packages/component-authority/model/doors/retired-node-s5-hook-script.yaml) allows one legacy marker in packages/distribution/rust/src/agent_hooks.rs so an install can replace a hook entry an older install wrote. Its retiredBy named no owner; harden-next-round acceptance 10 requires an owner id or lasting.
> 
> # Done when
> 
> No supported install still carries the old dispatch hook entry (judged from the release support window), the legacy marker is removed from agent_hooks.rs, the door row is deleted or emptied, and test/architecture.test.mjs passes.
> 
> # Notes
> 
> Opened by the harden-next-round land point 2 integrator, 2026-12-16. Waits on the support window of releases that wrote the old entry.

Source: p-vaf4iuuzlw
