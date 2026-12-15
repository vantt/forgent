---
id: p-szigpcnqw5
title: "cargo clippy -p fgos-git -D warnings red: too_many_arguments on delete_claim_ref"
status: wontfix
statusC: dropped
priority: P1
area: git
workType: task
created: 2026-12-13
createdBy: secretary:fgos-hfhq@fg-server2
---

# Why

Help event 02ef432a5af9d3c9, raised by the lead of plan 261213-0816-land-and-run-fail-early-visible: clippy too_many_arguments fires on delete_claim_ref at packages/git/rust/src/remote.rs:219, introduced by commit c699fda664.

# Done when

cargo clippy -p fgos-git -D warnings is green on main, fixed by reshaping the arguments of delete_claim_ref (not by an allow attribute), and its callers updated in the same change.

# Notes

Owner: git lane. Source: supervisor event 02ef432a5af9d3c9 via mailbox from the lead.
