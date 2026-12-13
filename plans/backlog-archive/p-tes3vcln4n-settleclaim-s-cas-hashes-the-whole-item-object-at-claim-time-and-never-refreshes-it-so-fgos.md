---
id: p-tes3vcln4n
title: settleClaim's CAS hashes the WHOLE item object at claim-time and never refreshes it, so fgos…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

settleClaim's CAS hashes the WHOLE item object at claim-time and never refreshes it, so fgos return fails for any item edited mid-claim by discover/plan (now the NORMAL flow since tsk-40m D5 retired releaseClaimOnExecuting)

Kind: bug (blocking infra defect in the core claim/return path)
Risk: heavy (touches the settleClaim CAS mechanism every coding-domain item's return call depends on)

## Vấn đề

Reproduced live while /fgOS:cook drove tsk-4ah end to end (submit ->
discovery clear -> planning pass-through -> executing -> return):

`fgos return tsk-4ah` fails, twice, both with and without
`--worker-verified-sha`:

```
fgos: settleClaim: item "tsk-4ah" durable revision changed from
"bf50ff46b2d239c5" to "3c19813ee227c109".
```

Root cause, confirmed by reading the actual code (not guessed):

- `getItemDurableRevision` (src/state/runtime-coordination.mjs:49)
  computes `sha256(JSON.stringify(item)).slice(0,16)` over the item's
  ENTIRE folded object — every field, not just status/stage.
- `preClaimRevision` is captured from this hash exactly ONCE, at claim
  acquisition time (src/runner/claim-port.mjs:317, inside `claimWork`).
  Confirmed by grep: it is never written anywhere else in src/ outside
  runtime-coordination.mjs's own storage of the value it's handed.
- `settleClaim` (src/state/store.mjs:1101-1105) refuses the CAS the
  moment `getItemDurableRevision(currentView, id) !== freshClaim.preClaimRevision`
  — i.e. the moment ANY field on the item changed since claim time.
- Since tsk-40m D5 retired `releaseClaimOnExecuting` (now a no-op,
  src/intake/plan.mjs:537: `const releaseClaimOnExecuting = () => {};`,
  confirmed by reading the diff comment there), a claim now persists
  continuously from `fgos pick` through `discovery`/`planning`/
  `executing` to `return` — the direct-settle redesign
  (docs/history/runtime-claim-doing-separation/CONTEXT.md D1/D2).
- But `fgos-coding-discovering`'s own Flow step 5 (D12) calls
  `fgos edit --tier ... --kind ... --risk ...` on a `clear` verdict, and
  `fgos-coding-planning`'s own Step 1/5 registers `docsRef` and syncs
  `footprint`/`action`/`verify` — all real `fgos edit`/`fgos discover`/
  `fgos plan` calls that mutate the item's durable fields UNDER THE SAME
  CLAIM, by design, per those skills' own SKILL.md.
- Net effect: any item that goes through a `clear` discovery verdict
  and/or a real planning pass (i.e. almost every non-trivial coding item)
  will have its durable hash change between claim-time and return-time,
  and `fgos return` will ALWAYS refuse with this exact CAS error — the
  claim can never be released and cannot be refreshed either (confirmed:
  `fgos pick tsk-4ah` while already claimed by the same writer refuses
  outright with "already claimed by claimId ...", it does not
  refresh/reconcile).
- The redesign's own architecture doc anticipated exactly this gap and
  left a placeholder for it that was never implemented:
  docs/architect/doing-coordination-redesign.md:477/666/812 all say
  "durable item still matches preClaimRevision OR an accepted reconcile
  rule" — `grep -rn reconcile src --include="*.mjs"` finds ZERO
  implementation of any such rule anywhere in src/.

## Bằng chứng tái hiện

Live on branch `fgw/tsk-4ah` (item stuck `status: doing`, `stage:
executing`, real implementation already committed and verified —
commit 0d6ac577, Iron Law `required: false` confirmed independently):

```
$ fgos return tsk-4ah --worker-verified-sha 0d6ac577bbc6d850d2cf17a6f22a2a9bdf55a94b
fgos: settleClaim: item "tsk-4ah" durable revision changed from "bf50ff46b2d239c5" to "3c19813ee227c109".
$ fgos return tsk-4ah
fgos: settleClaim: item "tsk-4ah" durable revision changed from "bf50ff46b2d239c5" to "3c19813ee227c109".
$ fgos pick tsk-4ah
fgos: Item "tsk-4ah" is already claimed by claimId "clm-1787728805603-fc92cc1c"
```

## Việc cần làm

1. Xác nhận lại bằng 1 test case tối thiểu tái tạo được: claim một item,
   gọi `fgos edit`/`fgos discover --verdict clear`/`fgos plan --verdict
   pass-through` dưới CÙNG claim đó (không release/reclaim), rồi gọi
   `fgos return` — xác nhận test hiện có (nếu có) không cover case này
   (test/state/store.test.mjs, test/cli/fgos-return*.test.mjs).
2. Quyết định hướng sửa đúng tinh thần thiết kế gốc (KHÔNG tự chọn, cần
   người quyết vì đây là trade-off bảo mật/optimistic-concurrency thật):
   - (a) implement "accepted reconcile rule" doc đã dự trù — CAS chỉ xét
     các field claim thật sự cần bảo vệ (status/stage?), bỏ qua field mà
     chính pipeline discover/plan được PHÉP đổi dưới claim đang giữ; hoặc
   - (b) refresh preClaimRevision (một cách có kiểm soát, ghi lại
     durably) mỗi khi `fgos edit`/`fgos discover`/`fgos plan` write
     thành công dưới một claim đang sống của CÙNG writer/claimId; hoặc
   - (c) một cơ chế reconcile/refresh verb riêng, tường minh, người hoặc
     driver tự gọi trước return khi biết mình đã tự edit dưới claim.
3. Sau khi sửa, xác nhận lại chính tsk-4ah (hoặc case tương đương) chạy
   `fgos return` thành công qua đúng luồng discover-clear + plan-pass-
   through này.

## Acceptance criteria

- Một item claim rồi trải qua discover-clear + plan-pass-through (edit
  tier/kind/risk/docsRef/footprint/action/verify thật) dưới CÙNG claim,
  sau đó `fgos return` thành công, không còn lỗi "durable revision
  changed".
- Test mới cover chính xác kịch bản này (không chỉ test path cũ không đổi
  field nào giữa claim và return).
- Không nới lỏng CAS tới mức mất khả năng phát hiện xung đột THẬT (một
  writer khác ghi đè item trong lúc claim đang giữ) — chỉ miễn trừ
  field-mutation hợp lệ do CHÍNH claim holder tự thực hiện.

## Verify

npm test (toàn bộ suite state/runner/cli liên quan claim+return), cộng
test case mới cho kịch bản trên.

## Footprint

src/state/store.mjs
src/state/runtime-coordination.mjs
src/runner/claim-port.mjs
test/state/store.test.mjs
test/cli/fgos-return.test.mjs

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5ypg
old status: todo
kind: bug
deps: none
refs: none
