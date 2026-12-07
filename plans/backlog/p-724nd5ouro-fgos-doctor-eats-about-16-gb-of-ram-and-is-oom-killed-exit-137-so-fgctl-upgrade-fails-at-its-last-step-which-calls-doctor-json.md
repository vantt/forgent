---
id: p-724nd5ouro
title: fgos doctor eats about 16 GB of RAM and is OOM-killed (exit 137), so fgctl upgrade fails at its last step, which calls doctor --json
status: proposed
priority: P1
area: packaging-distribution
created: 2026-12-07
createdBy: secretary:fgos-tmsv@fg-server2
---

# Why

Owner report 2026-12-07 (via Miu): fgctl upgrade fails at the final step when it calls doctor --json. The kernel log shows the fgos doctor process itself using about 16 GB and being killed (exit 137). The owner re-ran doctor of both rc.13 and the new build under a 4 GB limit and both were killed, so the fault predates the new build. It blocks every manual release. It is not p-qetjbjkmwr, which is about the whole machine running out of memory during tests and heavy builds; here doctor alone consumes the memory.

# Done when

fgos doctor and fgos doctor --json finish on the owner's machine inside a 4 GB memory limit, on rc.13 and on the next build, and fgctl upgrade completes its last step. The check that blows up is named in the closing report and a test bounds its memory use.

# Notes

Owner's evidence: kernel OOM-kill log of the doctor process, about 16 GB before the kill; reproduced under a 4 GB cap on two releases. Related but different: p-qetjbjkmwr (machine-wide OOM from tests and builds). Fits the standing order of 2026-12-07 10:40 (blockage and stability first, release path).
