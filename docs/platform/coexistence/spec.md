# Coexistence

```txt
Document type: Spec
Audience: Maintainer, implementer, agent
Purpose: Define the stated scope and preserve its source provenance and limits
Design status: Accepted at atomic cutover
Implementation: Historical source retained; current truth not certified
Provenance: docs/coexistence.md at ad2ca83e245bbd76c0d275cc30366457b26c8df3
Writer type: Agent draft writer
Canonical: Yes
Canonical for: The document scope stated above; source implementation limits remain explicit
Use this when: Reading the scope, contracts and implementation limits stated here
Do not use this for: Standalone implemented-behavior proof or claims outside the stated scope
Last reviewed: 2026-10-14
Related:
- docs/platform/coexistence/spec.md#coexistence
Supersedes: The mapped source location at atomic cutover
Superseded by: None
```

fgOS đôi khi chạy trong một project **cùng lúc với một harness agent khác** đã
có mặt (một công cụ điều phối agent bên ngoài fgOS — ví dụ có thể là quy trình
quản lý phiên, hook chặn ghi, hay bộ skill riêng của công cụ đó). Tài liệu này
là doctrine thi hành cho yêu cầu nền tảng ở `docs/decisions/0009-chong-giao-thoa-luc-cai.md` (deleted in 4722361ae):
fgOS không giao thoa tiến trình với harness khác cùng máy. Nội dung dưới đây
mô tả hành vi của fgOS — không mô tả, không sửa, hành vi phía harness khác.

## Lãnh địa (territory)

fgOS chỉ ghi/khóa trong phạm vi:

| Path | Vai trò |
|---|---|
| `.fgos/` (theo cwd của project) | data dir — event log, view, manifest coexistence |
| `<tmpdir>/fgos-worktrees` (ngoài cây project) | worktree tạm cho mỗi work-item runner xử lý |
| nhánh `fgw/*` | nhánh git runner tạo cho mỗi worktree |

Ngoài ba phạm vi trên, fgOS chỉ ghi vào đúng hai cửa **có chủ** — luôn qua một
cổng có kiểm soát, không phải một hook quơ rộng:

1. **Merge-vào-trunk qua cổng duyệt người** (`fgos review`/`approve`/`reject` (removed in `bc25b57334`)
   — spec: `docs/platform/runner/operations/h-51f5cd7279fd.md#cổng-duyệt-pr-nội-bộ-approval-gate-reviewapprovereject`) — ghi vào trunk repo chỉ sau khi người
   duyệt một đề xuất.
2. **Chính source repo khi một runner worker được giao việc** — worker nhận
   dispatch, làm việc, commit lên nhánh `fgw/*` của chính nó; đây là bề mặt đã
   có chủ (runner), không phải một ghi tùy tiện ngoài lãnh địa.

Lãnh địa được ghi thành **manifest máy-đọc được**: `.fgos/coexistence.json`
(xem [Manifest schema](#manifest-schema-fgoscoexistencejson) dưới đây) — một
harness khác có thể đọc file này để biết chính xác fgOS ghi ở đâu, thay vì
đoán hoặc quét toàn cây.

## Một-nhạc-trưởng-mỗi-phiên

Trong một phiên agent, chỉ **một** bên điều phối: harness mà người gọi phiên
đó chỉ định. fgOS không tiêm mệnh lệnh điều phối vào phiên của một harness
khác — fgOS không chèn khối điều phối của mình vào `AGENTS.md` của project host,
và không tạo `AGENTS.md` nếu host chưa có. Với text hướng dẫn, chiều ngược lại là
việc khác: khối marker của tool khác nằm trong file mà agent CLI đọc nguyên văn thì
fgOS chuyển ra, giữ nguyên từng byte và chọn nạp theo persona (xem
[outside text](../packaging-distribution/spec.md#91-outside-text-scan-capture-and-check)). Khi một runner worker của fgOS được spawn, nó nhận
đúng contract dispatch của riêng fgOS (spec: `docs/platform/runner/contracts/routing-handoff.md#khung-prompt-4-phần`) — không
liên quan gì tới nhạc trưởng của phiên host.

Với text hướng dẫn, fgOS chuyển khối của tool khác ra khỏi các file mà agent CLI đọc nguyên văn và giữ chúng không đổi
(ds-2la64d7syu). Vẫn không bao giờ tiêm điều phối vào phiên của harness khác.

## Nhường-nhịn lúc init (marker detection)

`fgos init` quét **read-only** project để nhận diện dấu hiệu (marker) một
harness khác đã có mặt: một số thư mục dấu ấn phổ biến (`.claude/`, `.codex/`,
`.cursor/` — tập khởi đầu, mở rộng được bằng cách thêm dòng dữ liệu, không phải
nhánh logic mới). Khối marker của bất kỳ tool nào trong file hướng dẫn không còn
thuộc phần này: đó là việc của lượt quét outside text (mọi marker không phải của
fgOS, không cần adapter), xem spec packaging-distribution mục 9.1.

Ứng xử khi phát hiện:

- **Ghi nhận** — in ra output của `init` và lưu vào manifest
  (`detected_harnesses`), để cả người lẫn agent thấy ngay.
- **Không đè, không sửa** — fgOS không bao giờ ghi, đổi tên, hay xóa thư mục
  riêng của harness khác (`.claude/`, `.codex/`, `.cursor/`). Khối marker trong
  file hướng dẫn thì được capture chứ không bị xóa: chuyển ra, giữ nguyên từng
  byte, khôi phục được. Nếu host không có `AGENTS.md`, `fgos init` bỏ qua bước
  đó và **không tạo** file này — fgOS không tự ý đưa mình vào doctrine của một
  phiên do harness khác điều phối.
- **Lỗi đọc không chặn `init`** — một thư mục dấu ấn không đọc được thì `init`
  bỏ qua dòng đó chứ không làm hỏng lượt `init`; một file hướng dẫn không đọc
  được là dữ liệu của lượt quét outside text, không bao giờ là lỗi ném ra.

`init` luôn thành công bất kể phát hiện gì.

## Manifest schema (`.fgos/coexistence.json`)

```json
{
  "v": 1,
  "territory": {
    "data": ".fgos/",
    "worktrees": { "descriptor": "<tmpdir>/fgos-worktrees", "resolved": "/abs/path" },
    "branches": "fgw/*"
  },
  "detected_harnesses": [{ "name": "example-harness", "markers": [".example-dir"] }]
}
```

`territory` mô tả đúng những gì `fgos.mjs`/`worktree.mjs` đã làm từ trước —
không phải một quy ước path mới được tính lại. `detected_harnesses` là mảng
gộp theo tên, mỗi entry ứng với các thư mục dấu ấn của một harness.

## Hook trùng lặp và quyền sở hữu

fgOS chỉ sửa những hook entry do chính nó ghi, nhận biết qua guard marker (lệnh
đi qua shim `.fgos/installation/bin/fgos` hoặc một lệnh fgOS đời cũ). Entry của
tool khác (ví dụ `ak`) chỉ được báo, không bao giờ bị sửa.

Doctor row `agent-hooks-not-duplicated` tìm hook trong `.claude/settings.json`
và `.codex/hooks.json` mà cùng một lệnh xuất hiện nhiều lần dưới cùng một event
với cùng một matcher. Bản sao thừa của hook fgOS làm row fail; fix
(`fgos doctor --fix`) giữ một bản, xoá phần còn lại, sau khi sao file cũ bên
cạnh (`.fgos-backup-<unix seconds>`). Bản trùng của tool khác chỉ làm row cảnh
báo (vẫn pass) kèm danh sách để người tự gỡ hoặc chạy lệnh sửa của tool đó.

## Known Gaps (thành thật, chưa flip)

Nguyên tắc 2 của record ADR0009 (detect other harnesses and require ownership before shared-path writes) ("hook gate theo path của mình — không quơ lên
path harness khác") hiện **chưa được thi hành ở phía harness ngoài fgOS**
trong đợt cài này. Một canary thật (spawn hook chặn-ghi thật của một harness
tham chiếu, chạy trong xưởng phát triển fgOS — xem
báo cáo canary-run của xưởng phát triển fgOS (nguồn ngoài repo), hồ sơ xưởng, không
thuộc repo sản phẩm này) đo được **hai loại chặn nhầm lãnh địa fgOS, hai CƠ
CHẾ hoàn toàn khác nhau**:

1. **Chặn theo-phase (phase-contingent):** một cổng "idle intake" của harness
   đó, khi phiên harness ở trạng thái nghỉ, deny MỌI ghi ngoài một allowlist
   tĩnh — bao gồm cả ghi vào `.fgos/`. Đây không phải luật nhắm riêng fgOS:
   một ghi bất kỳ khác ngoài allowlist (không liên quan gì tới fgOS) bị deny
   y hệt. Flip khi cổng này biết đọc territory manifest (`.fgos/coexistence.json`
   hoặc một registry tương đương) thay vì chỉ dùng allowlist tĩnh.
2. **Containment phi-phase (phase-independent):** một guard containment của
   harness đó deny ghi ra ngoài checkout vật lý của chính nó, kể cả khi đích
   ghi là worktree tạm hợp lệ của fgOS (`<tmpdir>/fgos-worktrees`) — guard này
   không quan tâm phase, chặn vô điều kiện. Flip khi guard này biết miễn trừ
   (exempt) một lãnh địa đã đăng ký của harness khác.

Hai fix trên **độc lập với nhau** — không có một sửa chung nào giải quyết cả
hai. Cả hai đều thuộc về cây mã nguồn của harness kia, không thuộc fgOS: fgOS
không tự sửa một harness khác. Bash — tức là gọi `fgos <verb>` như một lệnh
shell thường — không bị chặn bởi cả hai cơ chế trên.

Phần fgOS của STR10 (manifest, detection, nhường-nhịn) đóng đủ ở đợt này. Gap ở trên là gap phía-ngoài, được pin làm known-gap
có bằng chứng sống, không phải bị che giấu — flip khi phía kia sửa.

## Pointers

- `docs/decisions/0009-chong-giao-thoa-luc-cai.md` (deleted in 4722361ae) — quyết định nguồn của 4
  nguyên tắc trên.
- `packages/distribution/rust/src/coexistence.rs` — cài đặt detection + manifest (writer; module Node coexist đã bị xoá khi `init` chuyển vào host).
- `apps/fgos/src/wiring/init.rs` — bước `init` gọi detection.
- `plans/backlog.md` (STR10) — trạng thái backlog, trỏ tới hồ sơ xưởng.


## Source Metadata

````text
---
title: Coexistence — chạy cạnh một harness agent khác
status: living
relates_decisions: [ADR0009]
relates_backlog: [STR10]
---
````
