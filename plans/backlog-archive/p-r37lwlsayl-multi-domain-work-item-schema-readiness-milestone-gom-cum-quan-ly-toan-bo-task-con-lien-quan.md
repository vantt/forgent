---
id: p-r37lwlsayl
title: Multi-domain work-item schema readiness -- milestone gom cum quan ly toan bo task con lien quan
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Multi-domain work-item schema readiness -- milestone gom cum. KET QUA THAT (2026-08-07, sau khi scan lai codebase): tsk-38t (Phase 2, statusCategory/domainFields) DA SHIP -- merged 8 sub-task, status cleanup, decision record docs/decisions/0027-domain-so-huu-status-doan-truoc-delivered-supersede-base-workflow-model-d1-d3.md formalize dung thiet ke round-4 cua report nhung THU HEP dung cho: chi 6 status DOAN DAU (truoc delivered) domain so huu, 4 status DOAN DUOI (delivered/retrospective/cleanup/done) la chuoi tuyen tinh pho quat KHONG domain nao relabel duoc -- khai niem report goc chua he nghi toi. Domain that thu 2 (fixture-marketing, workflow-stage-graphs.mjs) chung minh end-to-end. tsk-2rp (Phase 1, verifyKind) BI BAC, dong wontfix -- quyet dinh that: giu runGoalCheck 1 logic duy nhat (luon spawn that, phan xu exit status), domain can xac nhan thu cong dung ATTESTATION ARTIFACT doc boi verify shell binh thuong (vd fgos attest-check), khong phai nhanh moi trong runGoalCheck -- ne duoc dung 2 lo hong round-12 tu tim ra (self-report vong tron o return, khong-ai-de-approve o catchup). tsk-3p1 (RUL12 marker) dong wontfix, KHONG co decision/reason ghi lai -- van de goc (done tra loi 2 cau hoi) da giai qua tach delivered/done, nhung y goc (mo dependent SOM, truoc ceremony) CHUA thay implement -- RUL12 spec hien tai van doc dep chi mo khi that done, ma done gio dung SAU ca retrospective/cleanup -- do tre co the con dai hon truoc, chua ro co con can giai hay khong. Muc tieu 1 cau cua milestone nay (domain thu 2 THAT SU chay duoc) DA DAT qua tsk-38t -- 2 nhanh con lai (tsk-2rp/tsk-3p1) khong phai chua xong, ma la BI THAY bang thiet ke khac hoac can xet lai rieng (tsk-3p1). Full audit: plans/reports/research-260730-0931-work-item-schema-multi-domain-upgrade-report.md muc round 13.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3w3
old status: doing
kind: feature
deps: tsk-2rp, tsk-3p1, tsk-38t, tsk-5wr, tsk-3m6
refs: plans/reports/research-260730-0931-work-item-schema-multi-domain-upgrade-report.md, docs/decisions/0027-domain-so-huu-status-doan-truoc-delivered-supersede-base-workflow-model-d1-d3.md, docs/history/phase-2-status-category-schema/DISCUSSION.md, src/state/workflow-stage-graphs.mjs, src/state/work.mjs
