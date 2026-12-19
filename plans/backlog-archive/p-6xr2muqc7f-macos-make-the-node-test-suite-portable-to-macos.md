---
id: p-6xr2muqc7f
title: "macOS: make the Node test suite portable to macOS"
status: done
statusC: done
priority: P3
area: test
workType: task
ceiling: plan
created: 2026-12-17
createdBy: agent:claude-x2in@fg-server2
---

# Why

About 12 of the 147 macOS npm test failures assume Linux: GNU only tar --transform, a non UTF-8 file name that APFS rejects (EILSEQ), stray-process and seal-child detection through /proc, HOME not set in the no-activation message test, one missing tmp file; about 9 pane and herdr agent tests time out waiting for a typed brief (cause unknown: missing terminal door or a downstream effect).

# Done when

Each of these tests passes on a macOS CI runner or states why it cannot apply on macOS, and the macOS cross-os leg runs npm test green or with every exclusion documented.

# Notes

Scoped by reading run 49996400556 logs on 2026-12-17; the pane tests need a root-cause read first.
