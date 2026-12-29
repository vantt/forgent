---
id: ds-xv3yks3w6f
title: "Discovery: fgOS and `ak` coexist without duplicate hooks or instruction blocks: `ak update` stops re-adding hooks and an install-order test proves both orders"
status: settled
source:
  - p-432hghaagj
created: 2026-12-25
case: wf-run-1798163441542-4c6c07ad
---

# Discovery: fgOS and `ak` coexist without duplicate hooks or instruction blocks: `ak update` stops re-adding hooks and an install-order test proves both orders

discussion: open

## Hand-off

**Kết quả cần có.** Sau khi cập nhật bộ kit của `ak`, mỗi hook chỉ đăng ký một lần cho mỗi sự kiện, và `fgos doctor` thấy được bản trùng dù hai dòng viết khác nhau. Không cần `ak` sửa gì.

**Ràng buộc.** Giữ luật sở hữu ở `docs/platform/coexistence/spec.md`: fgOS chỉ báo hook trùng của tool khác, không tự sửa. Worktree không có `.claude/hooks` vẫn chạy hook không lỗi. Mã thoát của hook phải giữ nguyên (mã 2 là chặn).

**Không làm.** Sửa `ak` hay gửi yêu cầu cho nhóm `ak`. Để fgOS tự gỡ hook của `ak`. Chép `.claude/hooks` vào worktree mới. Thêm phép kiểm mới cho khối hướng dẫn.

**Tiêu chí nghiệm thu.**

1. [core] Mọi dòng hook của `ak` trong `.claude/settings.json` của repo này dùng dạng `[ ! -f "<đường dẫn>" ] || node "<đường dẫn>"`, với đường dẫn viết thẳng sau `node`; hai bản trùng (`secret-output-guardrail.cjs`, `simplify-gate.cjs`) đã được gỡ.
2. [core] `scripts/check-hook-registrations-guarded.mjs` chấp nhận dạng mới, vẫn từ chối dòng không có phần kiểm tra file, và không còn nhận dạng cũ `P=...; node "$P"` (dạng gây trùng).
3. [core] Row `agent-hooks-not-duplicated` cảnh báo khi cùng một script của tool khác đăng ký hai lần dưới cùng sự kiện và matcher, kể cả khi hai dòng lệnh viết khác nhau. Nó vẫn chỉ cảnh báo, không sửa. Hai script khác nhau, hoặc cùng script ở matcher khác, không bị báo.
4. [core] Một test cài theo cả hai thứ tự, dùng mẫu ghi lại từ `ak` 3.4.0 thật: (a) file `ak` đã ghi, rồi fgOS cài hook; (b) file có hook fgOS rồi `ak` ghi đè lên, sau đó fgOS cài lại. Cả hai: không trùng, không mất dòng nào của bên kia.
5. [core] `docs/platform/coexistence/spec.md` và `docs/knowledge/why-hook-registrations-guard-against-gitignored-scripts/hook-registration-guard.md` ghi dạng mới và lý do; có một file trong `changelog.d/`.

**Điểm còn mở, không chặn.** Sau mỗi lần cập nhật, `ak` viết lại các dòng thành dạng trơn, mất phần kiểm tra file. Phép kiểm ở tiêu chí 2 sẽ đỏ, và người cập nhật khôi phục phần kiểm tra trước khi commit. Planner chọn cách ghi lại bước này trong tài liệu.

**Nguồn.** p-432hghaagj, ds-xv3yks3w6f.

## 1. Trạng thái hiện tại

Vòng 1 (2026-12-25, shaper): đã tái hiện lỗi bằng `ak` thật trong project tạm và tìm ra nguyên nhân nằm ở cách viết dòng hook của chính repo này. Ba điểm discovery để mở đều có đề xuất kèm căn cứ. Owner đã chọn `Approve` ở Q1 (`q-icksmikuny`) ngày 2026-12-25, nên D1-D4 có hiệu lực. Không còn câu hỏi nào mở; bước tiếp theo là lập kế hoạch theo Hand-off.

## 2. Mục tiêu & đề bài

fgOS và `ak` cùng ghi vào file cấu hình hook của Claude Code. Item gốc cho rằng `ak update` tự thêm lại hook nên phải nhờ nhóm `ak` sửa. Cần trả lời: hook trùng từ đâu ra, test thứ tự cài dùng `ak` thật hay mẫu, và phần "khối hướng dẫn nạp hai lần" còn thiếu gì.

## 3. Vấn đề rõ / chưa rõ

Các phép đo chạy trong project và HOME tạm, bằng lệnh `ak kit install engineer --local --force` với kit 3.0.0 có sẵn trên máy.

| # | Điểm | Trạng thái | Căn cứ (2026-12-25) |
|---|---|---|---|
| 1 | Với cấu hình hiện tại của repo, một lần cài làm số hook trùng tăng từ 2 lên 25. `ak` 3.0.0 và 3.4.0 (bản stable mới nhất) cho cùng kết quả. | đo thật | 42 dòng thành 69 |
| 2 | Project mới chỉ có `ak`: 27 dòng, không trùng; cài lại lần hai vẫn 27. | đo thật | `ak` 3.0.0 |
| 3 | Nguyên nhân: repo này giấu đường dẫn trong biến (`P=...; exec node "$P"`), nên `ak` không nhận ra dòng của nó. Khi đường dẫn viết thẳng sau `node`, `ak` nhận ra và thay tại chỗ, kể cả khi có phần kiểm tra file. | đo thật | thử 7 cách viết, cả 27 dòng đều còn đúng một bản; dạng biến có từ commit `0368849083` |
| 4 | Đổi cấu hình thật của repo sang dạng mới rồi chạy `ak` 3.4.0: 39 dòng, 0 trùng, đủ 12 hook của fgOS. Đúng cả khi cài mới lẫn khi cập nhật đè lên bản đã cài. | đo thật | hai lần chạy |
| 5 | Dạng mới: thiếu file thì thoát 0; script thoát 2 thì vẫn ra 2. | đo thật | chạy bằng `sh` |
| 6 | `ak` viết lại dòng thành dạng trơn, nên phần kiểm tra file mất sau mỗi lần cập nhật. | đo thật | dòng 3 và 4 |
| 7 | `fgos doctor` so nguyên văn dòng lệnh, nên sẽ không báo 23 trong 25 hook trùng ở điểm 1. | đọc mã | `scan_duplicates`, `packages/distribution/rust/src/agent_hooks.rs`; chưa chạy doctor trên file đó |
| 8 | Khối hướng dẫn của `ak` trong `AGENTS.md` và `.claude/rules` được `fgos init` chuyển ra và chỉ giữ một bản; row `outside-instruction-text` cảnh báo khi còn sót. Ở repo này row báo sạch. | rõ | spec packaging-distribution mục 9.1; `fgos doctor --json` |
| 9 | Bản hướng dẫn nằm ở thư mục cha hoặc cấu hình cá nhân thì chỉ được liệt kê trong bảng ngữ cảnh khởi động, doctor không báo. | rõ | spec mục 9.1; `apps/fgos/src/wiring/start_context/table.rs` |
| 10 | Chưa chạy được: lệnh `ak update` đúng tên (cần mạng và tài khoản; trợ giúp của `ak` nói refresh ghi lại kit với chế độ force), kit 3.4.0, và `fgctl init` thật sau `ak` (sandbox của phiên này từ chối). | chưa kiểm | |

## 4. Quyết định đã chốt

Owner duyệt cả bốn ở Q1 (`q-icksmikuny`, `Approve`, 2026-12-25):

| ID | Quyết định | Vì sao |
|---|---|---|
| D1 | Sửa cách viết dòng hook trong repo này, không nhờ `ak` sửa và không đổi luật sở hữu. | §3 dòng 1-5 |
| D2 | Doctor nhận ra bản trùng theo script, không theo nguyên văn; vẫn chỉ cảnh báo. | §3 dòng 7 |
| D3 | Test thứ tự cài dùng mẫu ghi lại từ `ak` thật, vì `ak` thật cần mạng và tài khoản. | §3 dòng 10 |
| D4 | Coi phần "doctor báo khối hướng dẫn nạp hai lần" là đã đạt nhờ row có sẵn; không làm cho bản ở thư mục cha hay cấu hình cá nhân. | §3 dòng 8-9 |

## 5. Q&A log

- 2026-12-25, vòng 1: shaper tái hiện lỗi, tìm nguyên nhân, đề xuất D1-D4, hỏi owner duyệt (Q1).
- 2026-12-25, trả lời Q1 (`q-icksmikuny`): owner chọn `Approve`, qua secretary. Phạm vi và năm tiêu chí giữ nguyên.

## 6. Thiết kế đã chốt {#design}

Bản đã duyệt ở Q1.

```sh
# cũ: ak không nhận ra, nên thêm bản thứ hai
P="${CLAUDE_PROJECT_DIR}/.claude/hooks/x.cjs"; [ -f "$P" ] || exit 0; exec node "$P"
# mới: ak nhận ra và thay tại chỗ
[ ! -f "${CLAUDE_PROJECT_DIR}/.claude/hooks/x.cjs" ] || node "${CLAUDE_PROJECT_DIR}/.claude/hooks/x.cjs"
```

Doctor giữ nguyên row và cách sửa hiện có. Với hook không phải của fgOS, khoá so sánh đổi từ nguyên văn dòng lệnh sang script mà dòng đó chạy; hook của fgOS vẫn so như cũ, vì nhiều hook cùng đi qua một shim.

Phương án đã xét và không chọn:

- Nhờ nhóm `ak` sửa: phải chờ bên ngoài, trong khi bản hiện tại đã nhận đúng dạng viết thẳng.
- fgOS tự gỡ bản trùng của `ak`: trái luật sở hữu.
- Dùng dạng trơn của `ak` và chép `.claude/hooks` vào worktree mới: không phải khôi phục gì sau cập nhật, nhưng thêm cơ chế mới và không giúp worktree tạo ngoài fgOS.
- Chạy `ak` thật trong test: cần mạng, tài khoản trả phí, và mỗi lượt cập nhật mất khoảng một phút.

## 7. Danh mục hạng mục / task {#tasks}

### Hook của `ak` và fgOS không trùng {#task-ak-hooks-once}

- Mục tiêu: năm tiêu chí ở Hand-off. Quyết định: D1-D4. Item: p-432hghaagj.
- Nơi chạm: `.claude/settings.json`; `scripts/check-hook-registrations-guarded.mjs` và test của nó; `packages/distribution/rust/src/agent_hooks.rs` (mở rộng test đang giữ hành vi này) cùng mẫu ghi lại; hai tài liệu ở tiêu chí 5; `changelog.d/`. Ước lượng: dưới 250 dòng, chưa kể mẫu.
- Lệnh kiểm tra nháp: `cargo test -p fgos-distribution duplicate`, `node scripts/check-hook-registrations-guarded.mjs`, `fgos coding test run --base <điểm rẽ nhánh>`.

## Kết quả của vòng discovery (trích, là dữ liệu)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The fgOS hook side has landed and two ak-owned duplicate hooks are still in the tracked settings. What this item must deliver for the ak side, and whether later outside-text work already meets the instruction-block criterion, is not decided.

**Open: the missing point**

> (1) How 'after ak update each hook is registered once per event' is to be met: a fix in ak (who asks the maintainers), an fgOS change that makes its guarded command form acceptable to ak, fgOS de-duplicating ak entries (contradicts the current ownership rule), or narrowing the criterion. (2) Whether the install-order test runs the real ak or a fixture imitating its writes; with ak unfixed, a test of real behaviour would find duplicates that fgOS may not remove. (3) Whether the existing outside-instruction-text row (reports units not held) satisfies 'doctor reports instruction blocks loaded twice', including copies in global or ancestor folders that are only listed as unselectable. The installed ak version and whether a newer ak recognises the guarded form were not checked (ak --version needed approval); this does not settle points 1-3.

**Evidence**

> .claude/settings.json:309 - secret-output-guardrail.cjs under UserPromptSubmit, registered again at line 322; the same pair is in HEAD
> .claude/settings.json:313 - simplify-gate.cjs under UserPromptSubmit, registered again at line 330
> plans/backlog-archive/p-bssnrehp7e-ak-update-for-claude-code-re-adds-every.md - ak 3.0.0 does not recognise the guarded command form and appends its own unguarded entry
> commit 0368849083 - the guarded form was introduced so worktrees without .claude/hooks do not fail
> docs/platform/coexistence/spec.md, section on duplicate hooks and ownership - fgOS fixes only its own hook entries; other tools' entries are only reported
> docs/platform/packaging-distribution/spec.md:284 - outside-text scan and capture moves other tools' instruction blocks out of read-whole files (b8628b5f64, 2026-12-10, after the row was written)
> docs/platform/packaging-distribution/spec.md:328 - ancestor and global outside bytes are reported as unselectable
> packages/distribution/contracts/doctor-registry.v1.json:467 - outside-instruction-text is a warn-only pointer for units not held
> packages/distribution/rust/tests and test/ - a search for 'install order', 'either order' and 'ak install/update' found no match

### Item gốc (trích)

**Outcome (the item as written)**

> fgOS and `ak` coexist without duplicate hooks or instruction blocks: `ak update` stops re-adding hooks and an install-order test proves both orders
> 
> 
> # Why
> 
> fgOS's side landed: doctor row `agent-hooks-not-duplicated` finds duplicate hook entries and its fix removes only fgOS's own copies; the ownership rule is in `docs/platform/coexistence/spec.md` (7c07c30ccc, b2931f3c34). Still open: `ak update --target claude-code` re-appends its hooks (two ak-owned duplicates sit in tracked `.claude/settings.json`: `secret-output-guardrail.cjs` and `simplify-gate.cjs` under UserPromptSubmit), instruction blocks are loaded twice, and no test installs fgOS and `ak` in either order.
> 
> # Done when
> 
> After `ak update` each hook is registered once per event; `fgos doctor` also reports instruction blocks loaded twice; one test installs fgOS then `ak` and `ak` then fgOS and finds no duplicate and no overwritten entry. The `ak` side is outside this repository and needs the owner or the ak maintainers.
> 
> # Notes
> 
> Plan 261205-1709-stabilize-install-and-other-projects closed on 2026-12-09 (main ba98ffe526, gate c-23790-1796780005420 green); the land door set every row in the plan's source to done, so this row carries the part of p-bssnrehp7e and p-7eb9e65b that is still open.

**Open point**

> (1) How 'after ak update each hook is registered once per event' is to be met: a fix in ak (who asks the maintainers), an fgOS change that makes its guarded command form acceptable to ak, fgOS de-duplicating ak entries (contradicts the current ownership rule), or narrowing the criterion. (2) Whether the install-order test runs the real ak or a fixture imitating its writes; with ak unfixed, a test of real behaviour would find duplicates that fgOS may not remove. (3) Whether the existing outside-instruction-text row (reports units not held) satisfies 'doctor reports instruction blocks loaded twice', including copies in global or ancestor folders that are only listed as unselectable. The installed ak version and whether a newer ak recognises the guarded form were not checked (ak --version needed approval); this does not settle points 1-3.

Source: p-432hghaagj
