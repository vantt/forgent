---
id: ds-3nk7xtpaof
title: "Discovery: anti-loop suy ra co-nguoi-can-thiep tu su-kien-mang-vai-nguoi, va dai dien do suy thoai dan"
status: open
source:
  - p-99592f2a
created: 2026-12-24
case: wf-run-1798127338992-832aa8d4
---

# Discovery: anti-loop suy ra co-nguoi-can-thiep tu su-kien-mang-vai-nguoi, va dai dien do suy thoai dan

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The row's premise is gone. It asks to replace the role-derived proxy at anti-loop.mjs:88-93 with an explicit flag on the event, but the repository has no src/ tree; the last commit touching src/runner/anti-loop.mjs is c59e306753 (delete the Node Work store core, harden 5m). A name search of live code found no successor gate. Recommendation: retire the row as obsolete (decision 78: Work is deleted, not ported) instead of planning it.

**Open: the missing point**

> Whether any goal survives the deletion: (a, recommended) close p-99592f2a as obsolete; or (b) state a new behaviour, naming which current component needs a human-intervention signal and what it gates. The row names only the deleted gate, so (b) cannot be derived from the repository. Scope of the answer: this row only. With no answer, nothing should be built.

**Evidence**

> plans/backlog/p-99592f2a-anti-loop-suy-ra-co-nguoi-can-thiep-tu-su-kien.md:18 - done-when targets anti-loop.mjs:88-93 and the RUL29 gate
> docs/platform/runner/spec.md:60 - runner loop and pull door deleted under decision 78 (not ported); claim-port.mjs and its anti-loop leaves were to stay only until the Work test harness went
> git log -- src/runner/anti-loop.mjs src/runner/claim-port.mjs - newest commit is c59e306753 'delete the Node Work store core and fgos rebuild (harden 5m)'; src/ is absent from the repository root
> rg over packages, apps, test, scripts for human-intervention, since_last_human, max_visits, visits_since - no match
> docs/platform/runner/subcomponents/h-6979005beaf7/spec.md:56 - RUL29 is still written as a current rule although its code is gone

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> anti-loop suy ra co-nguoi-can-thiep tu su-kien-mang-vai-nguoi, va dai dien do suy thoai dan
> 
> 
> # Why
> 
> anti-loop suy ra co-nguoi-can-thiep tu su-kien-mang-vai-nguoi, va dai dien do suy thoai dan
> 
> # Done when
> 
> anti-loop.mjs:88-93 dung dieu kien vai la human VA co answer hoac reason lam dai dien cho cau hoi that su la co nguoi can thiep khong. Dai dien do chi dung khi gia tri human chi xuat hien o cho nguoi that su quyet dinh. STR46 lam human xuat hien o nhung canh ma nguoi chi go lenh con may moi la thu quyet dinh (park tu dong trong return va approve), va STR46 phai them mot gia tri vai thu tu (system) chi de tranh dai dien nay. Moi lan gan vai len nhieu canh hon thi dai dien lai suy thoai them. Viec can lam: thay dai dien bang mot dau hieu tuong minh tren chinh su kien (vi du mot co human-intervention) thay vi suy ra tu vai. CHAM RUL29 (cong chong-lap reset theo can thiep nguoi cuoi cung, per-item, executing-phase-only) nen phai co quyet dinh rieng, khong sua qua cua sau tu mot feature khac.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> Whether any goal survives the deletion: (a, recommended) close p-99592f2a as obsolete; or (b) state a new behaviour, naming which current component needs a human-intervention signal and what it gates. The row names only the deleted gate, so (b) cannot be derived from the repository. Scope of the answer: this row only. With no answer, nothing should be built.

Source: p-99592f2a
