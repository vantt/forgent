---
id: ds-gjnfaxsz6m
title: "Discovery: Agents often fail with `Error: No such tool available: bash. Tool names are case-sensitive: call Bash instead.` (agent tooling, priority medium; source: owner 2026-11-18, seen often)"
status: paused
source:
  - p-xd3yfovkgm
created: 2026-12-24
case: wf-run-1798125471926-3af8404b
---

# Discovery: Agents often fail with `Error: No such tool available: bash. Tool names are case-sensitive: call Bash instead.` (agent tooling, priority medium; source: owner 2026-11-18, seen often)

discussion: open

## Hand-off

Không có gì để lập kế hoạch. Owner chọn đóng việc p-xd3yfovkgm mà không xây gì (2026-12-28, Q1 `q-ijtu6jpj74`). Thảo
luận dừng tại đây.

- Mở việc mới khi: nhật ký phiên lại có lời gọi `bash` viết thường từ một model đang dùng.

## 1. Trạng thái hiện tại

**Vòng 2 (2026-12-28).** Không còn điểm mở. Owner chọn phương án đầu của Q1: đóng việc, không xây gì. Trước khi ghi,
shaper đo thêm trên fg-server2, là máy mà Q1 nói chưa kiểm; số đo ủng hộ lựa chọn này.

**Vòng 1 (2026-12-24, trên fg-server).** Shaper đo nhật ký trên fg-server, khuyến nghị đóng việc và hỏi owner ở Q1. Bản
ghi của vòng này nằm ở commit `ccf1e21014` trên fg-server, không có trên fg-server2; phần dưới dựng lại từ nội dung Q1 trong kho câu hỏi.

### Số đo trước và sau

Số lời gọi công cụ shell trong nhật ký phiên, theo model:

| Máy | Model | `bash` (sai) | `Bash` (đúng) | Khoảng ngày |
|---|---|---|---|---|
| fg-server (theo Q1) | Sonnet 5.5 | 18 | tổng 9.255 lần gọi | không ghi trong Q1 |
| fg-server (theo Q1) | Sonnet 5.6 | 0 | tổng 7.056 lần gọi | 22-24/12 |
| fg-server2 | Sonnet 5.5 | 10 | 11.333 | 12/11-22/12 |
| fg-server2 | Sonnet 5.6 | 0 | 16.192 | 22-28/12 |
| fg-server2 | Opus 5.5 và 5.6 | 0 | 120.405 | 19/11-28/12 |

- Trên fg-server2 còn 2 lần sai mà dòng nhật ký không ghi model, nên không xếp vào model nào. Discovery đếm 12 lần, đều
  xếp cho Sonnet 5.5.
- Cách đo trên fg-server2: đọc các file `.jsonl` dưới `.fgos/assignments` của checkout chính, đếm khối `tool_use` tên
  `bash` hoặc `Bash`, mỗi id một lần. Thư mục nhật ký riêng của người dùng (`~/.claude/projects`) không đọc được từ phiên này, nên không tính.
- Cấu hình chuẩn gọi model bằng tên chung `sonnet` (`core/config-standard/runner.yaml:545`); không thấy chỗ nào trong
  cấu hình ghim 5.5.
- Chưa chứng minh: vì sao Sonnet 5.5 viết sai tên.

### Kết quả discovery (nguyên văn)

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Measured in .fgos/assignments: 12 distinct lowercase `bash` tool calls in 12 producer session logs, dated 2026-11-17 to 2026-12-16, under Claude Code 2.1.326 to 2.1.348. Every one came from claude-sonnet-5-5 with isSidechain false, which corrects the earlier note that blamed a Sonnet subagent model. That is 12 of 1262 session log files naming claude-sonnet-5-5 (about 1 percent), and 0 of 379 naming claude-sonnet-5-6.

**Open: the missing point**

> What the fix should be. No repository prompt or skill text was found that spells the tool name in lower case, and no door in the repository that could map the name was found. Shaping has to choose between: (A, recommended) close the row on the move off claude-sonnet-5-5, after confirming that no seat still binds it and re-counting over a longer window, at the cost that the cause stays a model habit rather than something proven and removed; (B) add a name map in one door, after first proving that Claude Code lets a project intercept an unknown tool name, which is not verified, at the cost of a new mechanism for about 1 percent of sonnet-5-5 sessions.

**Evidence**

> plans/261204-1134-tiers-0-8-late-rows/plan.md:203 - earlier finding: no repository source, calls attributed to a Sonnet subagent model, fix is model choice or name map, an owner pick
> plans/261205-1653-stabilize-unit-runs-release-and-heads/plan.md:304 - row left open: no source in the repository, the fix is a model choice
> .fgos/assignments/unit-run-1796490351968-a8024f73/producer/1/runs/01/protected/session/-home-vantt-projects-forgent-worktrees-261205-0611-stabilize-land-door-gate-and-reads-p06b/36636e8a-72cc-4807-81a8-2ddeb534fa14.jsonl:42 - tool_use name `bash`, model claude-sonnet-5-5, isSidechain false, 2026-12-05
> .fgos/assignments/unit-run-1797388390108-2bc90b90/producer/1/runs/01/protected/session/-home-vantt-projects-forgent-worktrees-261213-0816-land-and-run-fail-early-visible-p09/53d08808-acd1-4426-98ab-3d5ef5e1e171.jsonl:128 - latest dated occurrence, 2026-12-16, same model
> rg -c over .fgos/assignments for '"name":"bash","input"' and for the tool_use_error text - the same 12 files with the same per-file counts (17 matched lines, 12 distinct tool_use ids after removing request-blob duplicates)
> rg over .fgos/assignments for '"name":"Bash","input"' - 213199 matched lines in 5371 files, for scale (duplicates not removed)
> rg -l over .fgos/assignments - 1262 files name claude-sonnet-5-5, 379 name claude-sonnet-5-6, none of the 12 failing files is from sonnet-5-6
> domains/coding/skills/fgos-coding-implement/references/return-mechanics.md:6 - the only hit for 'bash tool' in core, domains and AGENTS.md, and it spells `Bash` correctly; this was a narrow phrase search, not proof that no prompt text contributes

**Outcome (the item as written)**

> Agents often fail with `Error: No such tool available: bash. Tool names are case-sensitive: call Bash instead.` (agent tooling, priority medium; source: owner 2026-11-18, seen often)
> 
> 
> # Why
> 
> An agent session calls a tool named `bash` in lower case and the harness refuses it, so the turn is wasted. Which CLI or model emits it, in which sessions, and how often is not yet known.
> 
> # Done when
> 
> The cause is proven with evidence (which seat or model, which prompt or skill text spells the tool name in lower case, or which tool-name mapping is missing); a fix removes the wrong spelling at its source or maps the name in one door; the error rate before and after is measured from logs.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

## 2. Mục tiêu & đề bài

Quyết định cách xử lý lỗi agent gọi công cụ `bash` viết thường và bị từ chối: đóng việc vì model đang dùng không còn mắc,
hay xây một chỗ tự đổi tên công cụ.

## 3. Vấn đề rõ / chưa rõ

| Điểm | Trạng thái |
|---|---|
| Model nào gọi sai? | Rõ: mọi lần có ghi model đều là Sonnet 5.5 |
| Model đang dùng còn mắc không? | Không thấy: Sonnet 5.6 có 0 lần trên cả hai máy |
| Vì sao Sonnet 5.5 viết sai? | Chưa chứng minh; owner chấp nhận để vậy khi đóng việc |
| Đóng hay xây chỗ đổi tên? | Rõ: đóng, không xây gì (owner, Q1 `q-ijtu6jpj74`, 2026-12-28) |

## 4. Quyết định đã chốt

- 2026-12-28, owner (Q1 `q-ijtu6jpj74`): đóng p-xd3yfovkgm, không xây gì. Không có quyết định thiết kế nào nên không cấp D-ID.

## 5. Q&A log

- 2026-12-24T15:56Z, shaper hỏi Q1 (`q-ijtu6jpj74`): đóng việc vì model mới không còn mắc lỗi (khuyến nghị), hay xây chỗ
  tự đổi tên công cụ?
- 2026-12-28T02:20Z, owner trả lời (qua secretary): "Đóng việc, không xây gì".

## 6. Thiết kế đã chốt {#design}

Không có thiết kế: owner chọn không xây gì.

## 7. Danh mục hạng mục / task {#tasks}

Không có.
