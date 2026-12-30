---
id: p-e2cj4h32jl
title: native-addon and mailbox-live-confined tests fail with EDQUOT on the 16 GB /tmp tmpfs of fg-server
status: proposed
priority: P1
area: process
workType: task
goal: p-o63guh5vrp
ceiling: execute
created: 2026-12-13
createdBy: secretary:fgos-hfhq@fg-server2
---

# Why

Help event a2a3f3933dba8c10: both tests fail with disk-quota errors because they write into /tmp, a tmpfs that Rust test builds also fill (see open question q-jf42sc5kvo). Plan p-fa33vwklcm is done, so no row owns the failure.

# Done when

Both tests pass on fg-server because test scratch space no longer depends on the shared /tmp tmpfs (for example a per-run TMPDIR on disk), proven by one release check run.

# Notes

Owner: release lane (same cause as q-jf42sc5kvo). Source: supervisor event a2a3f3933dba8c10 via mailbox from the supervisor.

2026-12-30: the same error (-122, EDQUOT) failed a third test on fg-server in the daily full run at ee4a14a0b0: "download: a pin tag without the leading v is normalized to the v-prefixed release tag" (test/rust-host/fgctl-init-download.test.mjs:78), while copying a model file into /tmp. It is not among the failures of the rerun later in the same log. Log on fg-server: .fgos/runtime/scheduler/nightly-full-suite.log line 25539.
