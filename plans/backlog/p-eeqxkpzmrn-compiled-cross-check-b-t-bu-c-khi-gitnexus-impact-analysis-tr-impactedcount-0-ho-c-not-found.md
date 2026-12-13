---
id: p-eeqxkpzmrn
title: Compiled cross-check bắt buộc khi GitNexus impact-analysis trả impactedCount=0 hoặc not-found
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Bien the GitNexus-cu-the cua pattern tong quat tsk-xi9 (negative finding duoc nhan lam bang chung ma khong kem lenh/output that) -- KHONG sua tsk-xi9 (item do la sua prose skill fgos-researching/fgos-coding-validating cho MOI loai negative claim, khong rieng GitNexus). Item nay rieng cho GitNexus vi can ha tang khac: compiled cross-check, khong phai skill-prose rule.

Bang chung dong luc, tsk-fxp: `impact({target:"appendWorkerLog", direction:"upstream"})` tra `impactedCount:0` trong khi src/runner/loop.mjs:702,761 goi that (grep xac nhan); `impact({target:"runVerb", direction:"upstream"})` tra "Target not found" trong khi `async function runVerb` la ham that trong bin/fgos.mjs. Ca hai xay ra tren index KHONG stale (khac tsk-1lg). tsk-38h: cung dang, GitNexus indexer bo sot Function symbol tren file lon (bin/fgos.mjs, 5000+ dong) ngay ca fresh reindex. Nang them: `gitnexus analyze` tu exit 0 ke ca khi fail noi bo (tsk-fxp) -- khong co tin hieu exit-code de bat.

Hom nay diem chan duy nhat la 1 dong prose trong CLAUDE.md ("worth a quick grep/rg cross-check before being trusted") -- agent co the lam theo hoac quen, khong co gi bat buoc.

Scope de xuat (BLOCKED tren item ha tang MCP-adapter, vi can goi duoc GitNexus's query surface tu code compiled, khong chi tu agent's own turn): khi 1 capacity impact-analysis (dang ky qua item ha tang) tra ve `impactedCount: 0` hoac "not found", tu dong chay 1 buoc doi chieu (vd `rg` theo dung target symbol name) TRUOC KHI tra ket qua ve cho consumer -- ket qua tra ve mang ca 2: GitNexus's raw answer + cross-check's raw output, khong tu quyet ho ai dung ai sai, chi dam bao khong co "0" nao duoc tra ve ma khong kem bang chung doi chieu.

Deps: tsk-45f (MCP adapter infra) -- khong lam duoc neu chua co adapter goi GitNexus's query surface tu compiled code.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3y2
old status: todo
kind: feature
deps: tsk-45f
refs: none
