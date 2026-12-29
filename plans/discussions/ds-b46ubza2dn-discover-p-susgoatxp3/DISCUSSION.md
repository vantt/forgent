---
id: ds-b46ubza2dn
title: "Discovery: Iron Law chỉ quản được chính fgOS — trên project khác dùng fgOS, cổng an toàn tắt im lặng nhưng vẫn"
status: open
source:
  - p-susgoatxp3
created: 2026-12-25
case: wf-run-1798165935124-b7147fc2
---

# Discovery: Iron Law chỉ quản được chính fgOS — trên project khác dùng fgOS, cổng an toàn tắt im lặng nhưng vẫn

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The original defect no longer exists as written: src/evolve/iron-law.mjs, its private MODULE_RULES and the keyword half are gone. The land now asks a human based on riskPaths.classes of the project's effective config, plus deletions and reach outside the worktree. Projects can add, change or switch off classes, fgOS's own rows live in .fgos/config.yaml, and a generic set (migrations, ci, secrets) ships as default. That covers most of the item's proposed direction. Not built: a setup step that declares a project's sensitive paths, and a doctor report when it declared none.

**Open: the missing point**

> Should p-susgoatxp3 be closed as superseded, or kept with a new scope for the remaining gap: a project that declares no riskPaths classes of its own is checked only against the generic three, silently (options include a doctor warning, a setup prompt, or wider default patterns)? Nothing found decides this. The row's own triage condition (whether MODULE_RULES survives the retirement of the Work merge path) is now answered: it did not.

**Evidence**

> docs/platform/human-gate/spec.md:376 - D-ADR0096 (2026-12-18) removed the Iron Law refusal from the land; the ironLaw config keys are retired
> docs/platform/human-gate/spec.md:341 - D-ADR0091 removed keywords from every gate; risk comes from facts of the action
> packages/human-gate/rust/src/risk.rs:55 - classes are read from riskPaths.classes of the effective config; a path matching no class is low
> docs/platform/human-gate/spec.md:159 - a project adds, changes or switches off classes in .fgos/config.yaml; levels merge deep
> core/config-standard/riskPaths.yaml:8 - the bundled default is migrations, ci and secrets only
> packages/human-gate/rust/src/decide.rs:45 - deleting tracked files or reaching outside the worktree is high regardless of classes
> packages/human-gate/rust/src/decide.rs:79 - a merge asks only when its real diff is high (or a caller raised a reason)
> docs/platform/human-gate/spec.md:283 - doctor coverage: none new; no riskPaths match found under packages/distribution
> apps/fgos/tests/supervision_verbs.rs:2318 - a land matching no class goes through and records a policy grant
> apps/fgos/src/wiring/land.rs:311 - fgos land asks the human gate for consent on the branch diff
> plans/261125-2137-domain-agnostic-item-component/reports/frozen-work-triage.md:290 - tsk-1js was to be decided by whether MODULE_RULES survives
> plans/discussions/ds-qwsd77h3dx-iron-law-gate-human-ux/DISCUSSION.md:38 - an earlier discussion already said the row is written against deleted code and needs refreshing

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Iron Law chỉ quản được chính fgOS — trên project khác dùng fgOS, cổng an toàn tắt im lặng nhưng vẫn
> 
> 
> # Why
> 
> Iron Law chỉ quản được chính fgOS — trên project khác dùng fgOS, cổng an toàn tắt im lặng nhưng vẫn báo đã kiểm. MODULE_RULES là hằng số private trong src/evolve/iron-law.mjs (9 dòng, đóng cứng src/runner/, bin/fgos.mjs, src/state/store.mjs...), không caller nào truyền rule vào, không key config, không đọc .fgos/config.json — đã grep toàn src/ và bin/ xác nhận. docs/specs/distribution.md và docs/distribution-vision.md không nhắc Iron Law một chữ nào. Chứng minh thực nghiệm (chạy classifyIronLaw với đường dẫn project khác): Next.js sửa auth + prisma/schema.prisma -> required FALSE; Python xoá bảng + infra/terraform/rds.tf -> required FALSE; Go sửa .github/workflows/deploy.yml deploy production -> required FALSE; cả bốn ca modules rỗng 100%. Bỏ mô tả chỉ chạy trên file thì cả bốn đều required false. Chỉ nửa từ khoá còn bắn, và ca duy nhất bắt được (Rails thanh toán) trúng nhờ may vì tu thanh toan tình cờ có trong HEAVY_KEYWORDS. Tệ hơn không chạy: approve vẫn chạy gate, trả required false, tức báo đã kiểm và an toàn trong khi không kiểm gì liên quan. Đụng thẳng ưu tiên #1 AGENTS.md (tốc độ ship của project ĐANG DÙNG fgOS). Hướng chưa chốt: MODULE_RULES thành cấu hình per-project trong .fgos/config.json với 9 dòng hiện tại hạ xuống thành mặc định riêng của fgOS chứ không phải luật phổ quát; fgos setup khai tập module nhạy cảm lúc cài; fgos doctor báo khi project chưa khai gì (im lặng hôm nay là chỗ nguy hiểm nhất). Tiền lệ cùng họ khác cơ chế: tsk-65q (gate-bypass D8, fgOS cài global lên repo khác thì import repo-local hỏng). Phát hiện trong lúc shaping tsk-1y6; Q7 của tsk-1y6 (có hạ nửa từ khoá xuống warn không) BỊ CHẶN bởi item này vì ngoài fgOS nửa từ khoá là toàn bộ cổng.
> 
> # Done when
> 
> Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).
> 
> # Notes
> 
> origin: work-store
> tsk: tsk-1js
> old status: todo
> kind: bug
> deps: none
> refs: none

**Open point**

> Should p-susgoatxp3 be closed as superseded, or kept with a new scope for the remaining gap: a project that declares no riskPaths classes of its own is checked only against the generic three, silently (options include a doctor warning, a setup prompt, or wider default patterns)? Nothing found decides this. The row's own triage condition (whether MODULE_RULES survives the retirement of the Work merge path) is now answered: it did not.

Source: p-susgoatxp3
