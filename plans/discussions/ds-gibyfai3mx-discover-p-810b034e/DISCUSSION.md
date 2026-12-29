---
id: ds-gibyfai3mx
title: "Discovery: Ý tưởng nêu ra lúc điều tra `p-4c81ca74` (2026-07-28, dogfood `tsk-1wd`): `bin/fgos.mjs` là cửa CLI"
status: settled
source:
  - p-810b034e
created: 2026-12-24
case: wf-run-1798149988936-762470c5
---

# Discovery: Ý tưởng nêu ra lúc điều tra `p-4c81ca74` (2026-07-28, dogfood `tsk-1wd`): `bin/fgos.mjs` là cửa CLI

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Already delivered. A malformed fgos call (unknown verb, unknown flag, bad sub-command, bad --dir, missing store or worktree-snapshot store on the guarded paths) appends a record with writer identity, argv shape and cwd to .fgos/logs/invocation-faults.jsonl, read with `fgos metrics faults`. Limits fixed by locked decisions: no skill name (D3); missing required flags and invalid ids are not recorded (D7). A read verb that finds no store from a linked worktree warns and records nothing.

## 4. Quyết định đã chốt

**D1**

> D1/D2: record pre-handler input faults only, in a side log under .fgos/, never events.jsonl

**D2**

> D3: provenance is writer identity, argv and cwd; a self-declared skill label is excluded and would be a separate item

**D3**

> D4: observe only; verb validation and exit codes do not change

**D4**

> D7: missing-required-flag and invalid-id faults are not covered

## Hand-off

**Outcome (the item as written)**

> Ý tưởng nêu ra lúc điều tra `p-4c81ca74` (2026-07-28, dogfood `tsk-1wd`): `bin/fgos.mjs` là cửa CLI
> 
> 
> # Why
> 
> Ý tưởng nêu ra lúc điều tra `p-4c81ca74` (2026-07-28, dogfood `tsk-1wd`): `bin/fgos.mjs` là cửa CLI duy nhất cho mọi verb, nhưng KHÔNG có tầng kiểm cú pháp/đầu vào chung nào ghi lại NƠI GỌI SAI khi một lời gọi verb bị sai (thiếu flag bắt buộc, id không hợp lệ, cwd sai khiến verb đọc nhầm store — như `p-af05e742`/`p-4c81ca74` từng gặp) — lỗi hiện chỉ trồi lên như StoreError/exit-code tại điểm gọi, KHÔNG có provenance (session nào, skill nào, lệnh gốc nào) được ghi lại để soi lại sau. Khác root cause với `p-af05e742` (đó là thiếu ngữ cảnh TRONG prompt gửi model, không phải cú pháp gọi binary sai) — tách riêng theo đúng ranh giới root cause. Chưa rõ hình dạng cụ thể (guard wrapper quanh spawn? log riêng caller-id vào `.fgos/`? convention đặt tên session/skill để tự khai báo?) — cần `fgos-coding-exploring` thật cho item này trước khi thi công, không tự quyết kiến trúc ở đây.
> 
> # Done when
> 
> Một quyết định rõ hình dạng cơ chế kiểm-đầu-vào (nếu làm) + bằng chứng dogfood: một lời gọi verb sai cú pháp/cwd được ghi lại kèm nơi gọi (session/skill/lệnh gốc), không chỉ lỗi exit-code trần tại điểm gọi
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> cargo test -p fgos-observe invocation_fault && cargo test -p fgos invocation_doors

**Evidence**

> docs/history/cli-invocation-fault-provenance/CONTEXT.md:42 - D1-D7 lock the mechanism's shape and scope
> packages/observe/rust/src/invocation_fault.rs:252 - a record carries ts, faultClass, verb, message, cwd, argv and writer
> packages/observe/rust/src/invocation_fault.rs:80 - argv keeps verb and flag names; other values are reduced to their length
> apps/fgos/src/invocation_doors.rs:272 - the doors record refusals for calls, roots and store access before the verb runs
> apps/fgos/src/routing.rs:291 - check_call files arg-parse and unknown-flag faults
> packages/observe/rust/src/metrics_cli/faults.rs:12 - `fgos metrics faults` reads the log
> .fgos/logs/invocation-faults.jsonl - dogfood record 2026-12-20T03:32:18Z: unknown flag --name on `session read`, cwd the main checkout, writer 299eb941-d7bc-443b-b8df-3604b5a20619 (source env)

Source: p-810b034e

discussion: settled
