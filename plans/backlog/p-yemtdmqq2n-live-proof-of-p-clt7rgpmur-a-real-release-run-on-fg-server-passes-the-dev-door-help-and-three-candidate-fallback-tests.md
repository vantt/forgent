---
id: p-yemtdmqq2n
title: "Live proof of p-clt7rgpmur: a real release run on fg-server passes the dev-door help and three-candidate fallback tests"
status: proposed
area: release
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-zlrs@fg-server
---

# Why

Plan 261223-1159-fast-p-clt7rgpmur is on main (f711efa948) and repaired two Node tests that ran past their 60 s limits in release runs on fg-server. The lead reports that the three-candidate fallback case has not yet been seen to hold under full-suite load, so only a real release run on that machine can prove the repair.

# Done when

One fgos release run on fg-server on a commit that contains f711efa948 passes the dev-door help case of test/rust-host/help-routes.test.mjs and the three-candidate case of test/run-supervisor/terminal-fallback.test.mjs, and reaches released or fails only for another named reason. The ticket id is recorded here.

# Notes

Owner: head:supervisor-forgent. Due 24 hours after the release that carries the plan is activated. Reported in event 047047008ffd4ac5; report: plans/261223-1159-fast-p-clt7rgpmur/reports/lead-261223-1407-fast-lane-closing.md.
