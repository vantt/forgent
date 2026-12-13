---
id: p-dtvtgigpcf
title: "Live checks after confinement-to-rust lands: heads, cargo dirs, mailbox, friction and the two-peer spike on an activated release that contains the branch (supervision, P1; owner 2026-12-07)"
status: done
priority: P1
area: supervision
created: 2026-12-07
createdBy: secretary:fgos-sifj@fg-server2
---

# Why

Plan 261124-1853-confinement-to-rust lands on fg-server2 and goes into the next rc. Several of its claims can only be proved on an activated release that contains the branch, not in a sandbox test.

# Done when

On an activated release containing the branch: node test/live/head-grant-probe.live.mjs passes in the supervisor and secretary heads; a small cargo command and a small npm test per head prove its head-<role> dir is writable; Miu records friction (fgos friction record), sends mail (fgos mailbox send) and uses the question verb; the two-peer spike from cage-pid-namespace-spike.md runs with a temporary CLAUDE_CONFIG_DIR and XDG_RUNTIME_DIR. Each result is written in the plan's reports.

# Notes

Source: owner order via lead:SUPERVISOR 2026-12-07, confirmed by the owner. Related: p-oqs75qwyco stays open and links cage-pid-namespace-spike.md; p-fsg6aolefe is marked done although the plan was not done and is reconciled after the land. Owner decisions 2026-12-07: cargo dirs of each head get a budget later (a separate row); the mailbox-record bind stays until the live check proves it removable; p-oqs75qwyco stays open for the peer pid namespace.

Closed 2026-12-09 by plan plans/261208-1813-confinement-live-after-rc (owner answer q-wq56vloqrf, option A): the after
table in plans/261124-1853-confinement-to-rust/reports/integration.md is filled. Named debt: the npm smoke in the cage
and the secretary-to-supervisor mail are rechecked by p-sqoycz664j; the probe rows by p-dmuwwx53qu and p-u7t6ws4ezy.
