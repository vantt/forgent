# Rà soát các plan `status: draft` cũ (2026-12-05)

Phạm vi: 36 plan dưới `plans/26*/plan.md` có frontmatter `status: draft`, kiểm trên main `a4f416c259`. Nguồn chung: danh sách dọn dẹp bước 0 của đợt ổn định hoá `plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/cleanup-list.md` (gọi tắt là CL) và các file `scan-tier-N.md` cùng thư mục. Lưu ý: 261023-1619, 261030-0323 và 261030-1029 mới chuyển từ `ready` về `draft` ở `81c745a749` (owner tạm giữ plan mới), tức là chỉ đổi trạng thái, chưa ai xét nội dung.

Tổng: hủy 21, gộp 1, giữ 13, chưa quyết được 1.

| plan id | kết luận | bằng chứng (một dòng) |
|---|---|---|
| 260930-0335 | hủy | Mã Node mà plan nhắm tới đã bị xoá; cả 2 phase vẫn pending từ tháng 9 (`scan-tier-5.md:79`, closing report của tier 5) |
| 261006-1408 | hủy | Owner thu hẹp còn path M (`a91a1925e`), bản rút gọn đã land (các phase ghi partial hoặc done, ngày 10-11); các council đã chuyển sang council domain (`0250e4ac95`) |
| 261006-1445 | hủy | Nhu cầu chạy code đang sửa đã có `npm run fgos:dev` (`scripts/run-rust-dev-host.mjs`); việc này chỉ phục vụ fgOS tự phát triển chính nó (mission #3). Cần sửa mục "Dev / Source Activation" trong `runtime-identity-and-activation.md`, mục đó còn trỏ tới plan này |
| 261016-1104 | hủy | Crate holder-lock và process đã có (`fc98987727`); spec holder-lock ghi Accepted; CL dòng 12 ghi close-with-evidence |
| 261016-1306 | hủy | CL dòng 19 và 32: already-done-on-main |
| 261019-0019 | hủy | `credentialStore` có 14 chỗ trong `core/config-standard/runner.yaml`; tier 5 ghi "landed by later work" |
| 261019-2312 | hủy | Tier fallback đã có trong `packages/seat-binding/rust/src/model.rs`; tier 5 ghi "landed by later work" |
| 261020-2132 | hủy | `docs/platform/seat-binding/spec.md:10` ghi "Built and on main… plan 261020-2132 still marked draft… stale record" |
| 261021-1513 | giữ | Còn mở: chưa có `--allow-growth` (phase 1), chưa có `ROOT_DIR_ALLOWLIST` (phase 3), con trỏ chết ở `.githooks/pre-commit:36` (phase 4), template còn import `src/evolve/iron-law.mjs` ở `worker-prompt-skill-pointer.txt:38` (phase 5). Phase 6 gần xong. Cần làm lại base |
| 261021-1656 | giữ | Chưa land phần nào: `.githooks/pre-commit:39` vẫn cứng `ROOT_FILE_ALLOWLIST` (`scan-tier-1.md:61`); owner cần xác nhận lại |
| 261023-0013 | hủy | V5 đã lên main (`docs/platform/agent-mailbox/spec.md:8`); CL dòng 40 |
| 261023-0049 | hủy | Plan đo đạc V6 bị các lần đo sau thay thế (V7f, V7n), mailbox đã chạy thật; `scan-tier-4.md:50`; tier 4 xếp vào nhóm draft cũ |
| 261023-1411 | hủy | V7a–V7e đã lên main (spec mailbox dòng 8); V7f có report `research-261024-0415-…`; phần còn lại thuộc 261117-0831 và các row; CL dòng 44 |
| 261023-1619 | hủy | Part A đã land qua 261024-2008; Part B đã thành row (p-3ydqquajy2, p-zpgzqdoy4z…); CL dòng 113 ghi drop |
| 261024-2008 | hủy | Part A đã land: `8b0e37ff9e`, `resolveCollaboration` trong `case-start.mjs`, cờ `--params` trong `command-registry.mjs:2194` (`scan-tier-6.md:39`) |
| 261024-2124 | hủy | Nhánh mailbox đã nằm trên main (spec mailbox dòng 8–12); CL dòng 41 |
| 261027-1205 | hủy | Gửi mail sang máy khác đã land: `9aa08e20b0`, `mailbox_remote.rs`, `mailbox_sync.rs` |
| 261030-0323 | hủy | Cả 3 phase đã land: Codex nudge `0e6c26d432`, Claude socket `9d1c80e344`, wake từ máy khác trong `apps/fgos/src/wiring/mailbox_ingest.rs` (`RemoteWake`, `nudges`) |
| 261030-1029 | giữ | Chưa bắt đầu: không có `packages/gate`, `src/intake/risk-keywords.mjs` vẫn còn; tier 6 ghi phải chờ owner duyệt crate mới |
| 261101-2138 | hủy (thật ra là đã xong) | `src/workflow/propose-frame.mjs` đã có; CL dòng 53 ghi "set status to done" |
| 261109-1147 | hủy | need-ack đã land: `4afb59cef7`, `806fb36c6d`, `c66c2e477d` |
| 261113-0124 | gộp vào 261127-1003 | 1003 đã liệt kê plan này trong `source:` và đang giữ row p-ixrbglli5o (proposed); CL dòng 124 và 136 |
| 261114-2051 (capability-reads-one-door) | hủy | Đã land ở `0eba567d86` và `3fe1d3c53d`; tier 5 ghi "landed 2026-11-15, never closed" |
| 261115-1501 | hủy (thật ra là đã xong) | `03c9be9203` "S4 landed on main"; CL dòng 14 và 69. Các row mở nó nhắc tới (p-ffz65fjo6u…) vẫn còn trong backlog, không mất |
| 261117-0831 | giữ | Tier 4 dồn các row còn mở về đây: p-nxr47yacrc, p-s2x6ejt575, p-wwegrs5c6e, p-whvn2fgyep (đều proposed; `lead-261204-0033-closing.md`) |
| 261117-1430 | hủy | Tier 8 ghi superseded; CL dòng 131 |
| 261118-1117 | giữ (hoãn) | Ý tưởng tích hợp UI ngoài (mission #1), chưa có phase nào; plan chặn nó là 261118-1045 đã done; P3 |
| 261122-2110 | giữ | Coach chưa tồn tại (không có `core/agents/coach.yaml`); row p-kmavlfevvu trỏ tới plan này; phase 2 của tier 3 chỉ nhắc tới nó, không làm thay |
| 261124-1026 | chưa quyết được | Xem bên dưới |
| 261124-1853 | giữ | Tier 5 chọn plan này làm nơi xử lý các row confinement (p-oqs75qwyco…); `src/runner/dispatch/confinement/` vẫn còn; cần làm lại base vì base `cc78d4bf6f` đã cũ |
| 261125-1125 | giữ | Các phase 2, 8, 11–15 đều ready mà chưa chạy; chưa có `webhook.rs`, chưa có `tool_job.rs`; giữ row p-f367pplkhu (proposed) |
| 261125-2137 | giữ | Chưa có `packages/work-item`; 261205-1429 đọc nó qua read port |
| 261127-1003 | giữ | Owner chuyển về draft để nhường slot cho các tier (`7d751f3ec8`); row p-ixrbglli5o vẫn proposed |
| 261201-1234 | giữ | Hai plan chặn nó (1155, 1157) đã done; row p-pwk2jfpvqv vẫn proposed |
| 261201-2353 | giữ | Chưa land; row p-wrohrsasnp và p-w7xxmhttze vẫn proposed (tier 3 nhường p-w7xxmhttze cho plan này) |
| 261205-1429 | giữ | Plan mới (hôm nay), owner giữ lại chờ buổi bàn sau đợt ổn định hoá (`d71cd717fc`) |

## Chưa quyết được

- **261124-1026 (HARDEN next round).** Phase 0 đã xong ở tier 1 (`e074c87c91`, closing report của tier 1 có mục "For the planner of 261124-1026"). Các phase lớp T2–T9 trùng một phần với các plan tier đã chạy; tier 9 ghi phase "Layer T9" của plan này chồng lên nó. Phase T7 (Work) chồng lên 261205-1429, plan này cũng định gỡ engine thứ hai của Work. Nhưng phần chính của plan là các buổi council chốt hình dạng đích cho từng lớp và việc gỡ đường `legacy-node`, và các tier chưa làm phần đó. Đề xuất: hủy, và đưa phần council chốt hình dạng đích vào buổi bàn sau đợt ổn định hoá thay vì làm lại base cho plan này. Việc này cần owner chọn, vì nó quyết định hướng gỡ Node.

Status: DONE
Summary: 36 draft: hủy 21, gộp 1 (261113-0124 vào 261127-1003), giữ 13, chưa quyết được 1 (261124-1026). Phần lớn plan bị hủy là mailbox V5–V9, need-ack, model-pool B1/B2, seat-binding, holder-lock 4.2/4.4a, S4, capability-reads và collaboration Part A; tất cả đã land trên main, có commit hoặc spec làm bằng chứng.
