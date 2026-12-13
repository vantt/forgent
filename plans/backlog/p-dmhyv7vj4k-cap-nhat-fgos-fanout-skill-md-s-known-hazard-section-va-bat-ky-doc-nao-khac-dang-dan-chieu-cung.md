---
id: p-dmhyv7vj4k
title: Cap nhat fgos-fanout/SKILL.md's "Known hazard" section (va bat ky doc nao khac dang dan chieu cung…
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Cap nhat fgos-fanout/SKILL.md's "Known hazard" section (va bat ky doc nao khac dang dan chieu cung guidance) voi phat hien MOI, sac net hon, tu 1 su co song hom nay khi chay 4 Agent song song (drive-tsk-1am/13r/3ps/5zi qua fanout-style dispatch, khong phai fgos-fanout skill that nhung dung co che Agent-tool tuong tu): worktree-isolation state KHONG chi la 1 con tro don le ma co VE NHU la 2 co che theo doi TACH BIET, DE SYNC KHAC NHAU:

1. Bash/git-operations tracking: theo doi dung, phan hoi qua pwd/git branch --show-current, tu EnterWorktree cap nhat duoc.
2. Edit/Write TOOL's own isolation-check: 1 con tro RIENG, DINH HON -- xac nhan song 3 lan trong 1 su co: (a) drive-tsk-3ps bao cao Bash pwd dung tsk-3ps-m0AjRc SAU KHI EnterWorktree bao thanh cong, nhung Edit tool VAN tu choi voi ly do "isolated in worktree tsk-1am-q0QWjx" -- 2 lan lien tiep, ke ca ngay sau khi goi lai EnterWorktree lan 2; (b) drive-tsk-5zi gap y het: EnterWorktree bao OK, Bash pwd/branch xac nhan dung, nhung Edit VAN bi tu choi voi worktree KHAC (tsk-3ps-m0AjRc) -- 3 lan lien tiep khong doi; (c) chinh toi (session dieu phoi, KHONG phai sub-agent) cung bi: Bash pwd/branch bao dung main checkout, nhung Write tool VAN tu choi 2 lan voi ly do dang o worktree tsk-1am-q0QWjx -- chi thanh cong o lan thu 3, khi goi ExitWorktree ROI Write NGAY LAP TUC, khong xen bat ky Bash check nao o giua (2 lan truoc co xen 1 lenh Bash pwd check giua ExitWorktree va Write, ca 2 lan deu that bai).

Ket luan rut ra: cach phuc hoi tin cay DUY NHAT quan sat duoc la ExitWorktree/EnterWorktree ROI GOI NGAY thao tac ghi, ZERO lenh xen giua (moi lenh xen them la 1 co hoi de agent khac gianh lai con tro). Chi verify pwd/branch qua Bash TRUOC khi Edit/Write la KHONG DU -- Bash bao dung khong dam bao Edit/Write se dong y.

Pham vi: day la gioi han harness (Claude Code's own tool isolation), khong phai bug trong code forgentX -- item nay CHI cap nhat doc/mitigation-guidance (fgos-fanout/SKILL.md's Known hazard section + bat ky noi nao khac dang huong dan tuong tu), khong phai "fix" co che harness (khong sua duoc tu repo nay). Neu repo co kenh rieng de bao loi harness cho doi Claude Code, nen cong voi kenh do rieng, ngoai pham vi item fgOS nay.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4o7
old status: awaiting-approval
kind: bug
deps: none
refs: none
