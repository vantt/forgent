---
id: p-l2kau3aqru
title: "fgOS interface daemon: REST/RPC gateway orchestrating herdr + headless runner"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Build the fgOS interface daemon that decision 0014 already locked (docs/decisions/0014-kien-truc-giao-tiep-nguoi-fgos.md, model 3: core-library + thin adapters) but that was never implemented -- STR38 (Human-UI listener) and STR48 (attention/push channel) are both still status:proposed in docs/backlog.md, and the prerequisite core/lib split (p-09351985) is also still proposed.

Scope per 0014: the daemon is a CONSUMER outside fgOS core -- it talks to the core only through the CLI (spawn `fgos <verb>` for writes, poll `fgos list`/`rollup`/data_hash for reads), it never links the core lib directly (that stays shut until/unless p-09351985's lib split lands AND a later explicit decision opts the daemon into linking it -- 0014 deliberately keeps that door closed for now). It exposes ONE machine-readable protocol surface (REST/RPC -- HTTP+JSON is the concrete default per 0014's own framing: "contract chuan = SCHEMA event-log + giao thuc append/read/subscribe, KHONG phai mot lib link duoc"). Any UI outside the terminal (web, mobile, remote) is a CLIENT of this daemon's network gate -- 0014 states plainly this makes the daemon "dieu kien CAN cho bat ky UI ngoai terminal".

Orchestration scope: the daemon should become the one place that can drive BOTH interactive session workflows (what herdr/TUI panes do today via pane-spawn) and the headless runner (`fgos-runner --once` loop) -- today these are two disconnected process families (docs/specs/runner.md RUL40: herdr is chrome-only, zero RPC channel to the Node runner; standard operation is a 4-pane cockpit with one pane running the runner loop by hand). The daemon becomes the single control-plane both TUI and future web/remote clients call into, instead of each UI shelling out or polling independently.

Directly motivating this now: the in-flight herdr-web-dashboard cluster (tsk-ldb/tsk-54j, docs/history/herdr-web-dashboard/CONTEXT.md D1) chose to embed an HTTP server directly inside the herdr-fgos TUI binary rather than build this daemon, explicitly citing "khong cho launcher tong" (not waiting for a still-undecided unified launcher). That CONTEXT.md's own D1 line, and its DISCUSSION.md (line 420), both note the daemon/push channel (STR48) is "ngoai hop dong, chua xay" but never reconcile that against 0014's explicit "daemon required for non-terminal UI" model -- an unresolved architecture tension, not a deliberate override. tsk-54j now depends on this item (see deps) so its own area spec can either (a) cite this daemon's locked interface contract once this item settles it, or (b) explicitly document embedding-in-herdr-fgos as a conscious, time-boxed v1 shortcut with a stated migration path to the daemon -- but not silently carry the unreconciled tension forward the way it does today.

Auth/threat-model note: 0014's daemon model already inherits the CLI's identity-gate + validation + single-door-lock "for free" (docs/backlog.md STR46: "daemon thua huong identity-gate + validation + single-door-lock cua CLI mien phi, khong che duoc duong ghi moi") -- this item should confirm that inheritance holds for whatever concrete write actions actually get exposed (STR38 already names submit/answer/approve-reject/priority-hint as the sanctioned verb surface), rather than the daemon inventing a second write path.

This item carries real hard-gate flags (auth, external-facing network surface, security posture, a public contract every future UI depends on) and needs its own discovery/exploring pass before any shape is locked -- everything above restates existing STR38/STR48/0014/p-09351985 evidence as a starting brief, not a settled design.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-7l9
old status: blocked
kind: feature
deps: none
refs: docs/decisions/0014-kien-truc-giao-tiep-nguoi-fgos.md, docs/backlog.md, docs/history/herdr-web-dashboard/CONTEXT.md, docs/specs/runner.md
