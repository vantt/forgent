---
id: p-pcrswm5ksy
title: data.work co BA shape khac nhau giua list/show va list phan trang, cung ten field cung contract
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Cung mot ten field 'data.work', trong cung contract fgos.v1, mang BA kieu du lieu khac nhau tuy verb va tuy flag. Moi consumer doc JSON deu phai doan.

DO DUOC, KHONG PHAI SUY DOAN
1. fgos list --id X --json      => data.work la MAP theo id.   data.work['tsk-4qu'].title
2. fgos list --limit 2 --json   => data.work la {items, nextCursor}.  (do duoc: keys = ['items','nextCursor'])
3. fgos show X --json           => data.work la CHINH object item.    data.work.title
Ba lenh, ba kieu, mot ten field.

HAU QUA THAT
Trong mot phien lam viec, viec nay lam hong parse HAI lan lien tiep: code doc data.work[id] chay dung voi 'list' roi nem KeyError khi doi sang 'show'. Khong co loi bao gi ro rang - chi la KeyError o tang consumer, phai mo ra doc moi hieu.

CO PHAI CO Y KHONG - da kiem
Registry co mo ta tung cai rieng le:
- list: 'omit both to get the flat id->item map unchanged; pass either to get {items, nextCursor} instead'
- show: 'Full detail of one work item... the work record plus every per-item log'
Tuc la moi shape deu duoc khai o cho cua no. Van de KHONG phai thieu tai lieu, ma la mot ten field duoc tai su dung cho ba kieu khac nhau - nguoi doc phai biet truoc minh goi verb nao va co truyen flag nao thi moi biet data.work la gi.

HUONG - de xuat, quyet luc plan
a. Doi ten cho tach bach: vd show tra 'data.item' (so it), list phan trang tra 'data.page'. Ro nhat, nhung LA THAY DOI CONTRACT - phai ra soat consumer truoc, ke ca ngoai repo JS (herdr-plugin/src/fgos.rs deserialize theo ten field).
b. Hoac giu ten, them mot truong phan biet kieu (vd data.workShape: 'map' | 'page' | 'item') de consumer doc duoc thay vi doan.
c. Hoac chi sua tai lieu: ghi ro ba shape o mot cho, canh nhau, thay vi tan mac trong mo ta tung verb.
(c) re nhat va khong pha gi; (a) sach nhat nhung dat. Can do so consumer that truoc khi chon.

PHAI GIU DUNG
- Khong doi hanh vi cua 'list' khong flag: 'the flat id->item map UNCHANGED' la cam ket dang co.
- herdr-plugin/src/fgos.rs deserialize output cua fgos theo ten field - bat ky viec doi ten nao cung phai tinh ca no, khong chi code JS.

BOI CANH
Phat hien khi viet script doc trang thai item trong mot phien lam viec dai; khong phai loi chuc nang, nhung la bay cho moi nguoi/agent viet consumer.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-3gv
old status: doing
kind: bug
deps: none
refs: bin/fgos.mjs, herdr-plugin/src/fgos.rs
