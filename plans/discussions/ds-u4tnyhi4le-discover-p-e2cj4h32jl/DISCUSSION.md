---
id: ds-u4tnyhi4le
title: "Discovery: native-addon and mailbox-live-confined tests fail with EDQUOT on the 16 GB /tmp tmpfs of fg-server"
status: settled
source:
  - p-e2cj4h32jl
created: 2026-12-24
case: wf-run-1798110484207-e2a169fc
---

# Discovery: native-addon and mailbox-live-confined tests fail with EDQUOT on the 16 GB /tmp tmpfs of fg-server

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> No code change is expected. Both release.checks Node and Rust commands already set TMPDIR=/var/tmp/r, test/scripts/mailbox-live-confined.test.mjs was deleted on 2026-12-15, and native-addon.test.mjs takes its scratch space from TMPDIR. The row needs proof and closing, not a new mechanism.

## 4. Quyết định đã chốt

**D1**

> Reuse the existing TMPDIR=/var/tmp/r override in release.checks (answer A of q-jf42sc5kvo); add no new scratch-directory mechanism.

**D2**

> The mailbox-live-confined half of the Done condition is moot because the test no longer exists.

**D3**

> The release check runs affected tests only (`fgos coding test run`), so a green release check proves native-addon only if its report shows that file ran; otherwise run the verify command as well.

**D4**

> Paths outside release.checks that leave TMPDIR unset are outside this item's Done condition, which names a release check run.

## Hand-off

**Outcome (the item as written)**

> native-addon and mailbox-live-confined tests fail with EDQUOT on the 16 GB /tmp tmpfs of fg-server
> 
> 
> # Why
> 
> Help event a2a3f3933dba8c10: both tests fail with disk-quota errors because they write into /tmp, a tmpfs that Rust test builds also fill (see open question q-jf42sc5kvo). Plan p-fa33vwklcm is done, so no row owns the failure.
> 
> # Done when
> 
> Both tests pass on fg-server because test scratch space no longer depends on the shared /tmp tmpfs (for example a per-run TMPDIR on disk), proven by one release check run.
> 
> # Notes
> 
> Owner: release lane (same cause as q-jf42sc5kvo). Source: supervisor event a2a3f3933dba8c10 via mailbox from the supervisor.

**Verify command**

> env TMPDIR=/var/tmp node --test test/distribution/native-addon.test.mjs

**Evidence**

> .fgos/config.yaml:474 - the Node release check sets TMPDIR=/var/tmp/r (commit 19796baf0b9, 2026-12-07)
> .fgos/config.yaml:484 - the Rust release check sets TMPDIR=/var/tmp/r (commit fefb14b1669, 2026-12-14)
> plans/reports/supervisor-261213-1420-wake-p11-park.md:9 - q-jf42sc5kvo was answered A: move the Rust release step's TMPDIR to /var/tmp/r
> test/distribution/native-addon.test.mjs:1 - the test imports test/helpers/process-tmp-root.mjs first
> test/helpers/process-tmp-root.mjs:67 - the per-process temp root is made under os.tmpdir(), which follows TMPDIR
> scripts/run-tests.mjs:803 - withRunRoot bases the per-run root on env.TMPDIR and falls back to os.tmpdir()
> test/scripts/mailbox-live-confined.test.mjs:1 - file deleted by commit 657a0d8d2a (2026-12-15) and no longer tracked

Source: p-e2cj4h32jl

discussion: settled
