---
id: ds-eydma2xjff
title: "Discovery: anti-loop suy ra co-nguoi-can-thiep tu su-kien-mang-vai-nguoi, va dai dien do suy thoai dan"
status: paused
source:
  - p-99592f2a
created: 2026-12-24
case: wf-run-1798127728601-53edfe00
---

# Discovery: anti-loop suy ra co-nguoi-can-thiep tu su-kien-mang-vai-nguoi, va dai dien do suy thoai dan

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item's premise is out of date. Commit c59e306753 deleted src/runner/anti-loop.mjs and its tests with the Node Work store, and a search of the current code found no replacement anti-loop gate. Just before that commit, visitsSinceLastHumanEvent already had no caller. The runner specs still describe RUL29 as a live rule. The item's Done-when therefore has no code to change.

**Open: the missing point**

> Should this row be closed as obsolete (with RUL29 and the related runner spec text marked retired), or restated as a requirement that a future anti-loop gate reads an explicit human-intervention fact instead of inferring it from role? The commit records the deletion as removal of the Node Work store and what only it kept alive; I found no decision on whether RUL29's behaviour is retired or still wanted, and the item says a RUL29 change needs its own decision.

**Evidence**

> plans/backlog/p-99592f2a-anti-loop-suy-ra-co-nguoi-can-thiep-tu-su-kien.md - Done-when targets anti-loop.mjs:88-93 and says a RUL29 change needs a separate decision
> git show c59e306753 (2026-12-16) - deletes src/runner/anti-loop.mjs and test/runner/anti-loop.test.mjs as part of deleting the Node Work store core
> git grep at c59e306753^ over src, bin, scripts - visitsSinceLastHumanEvent appears only at its definition, anti-loop.mjs:135; claim-port.mjs:16 imports only visitCount
> c59e306753^:src/runner/anti-loop.mjs:145-146 - the proxy was role === 'human' with answer or reason, as the item describes
> grep for anti-loop, max-visits, visits-since, visit-count, human-intervention over packages, apps, domains, core (rs, mjs, json, yaml, md) - no match
> docs/platform/runner/subcomponents/h-6979005beaf7/spec.md:56 - RUL29 still written as a current rule
> docs/platform/runner/spec.md:93 - still names visitsSinceLastHumanEvent as the gate budget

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

> Should this row be closed as obsolete (with RUL29 and the related runner spec text marked retired), or restated as a requirement that a future anti-loop gate reads an explicit human-intervention fact instead of inferring it from role? The commit records the deletion as removal of the Node Work store and what only it kept alive; I found no decision on whether RUL29's behaviour is retired or still wanted, and the item says a RUL29 change needs its own decision.

Source: p-99592f2a
