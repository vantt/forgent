---
id: p-olhhatbuox
title: "Windows: make the Node test suite pass on Windows, then make cross-os (windows-latest) decide the Windows asset again"
status: done
statusC: done
priority: P2
area: test
workType: task
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-12-17
createdBy: agent:claude-x2in@fg-server2
---

# Why

The owner decided 2026-12-17 to let the Windows release asset ship when only the Windows build jobs (assets and assets check for x86_64-pc-windows-msvc) pass, because the Node suite has never run on Windows CI. With the full-suite queue switched off (probe branch fix/windows-npm-test-leg, tip 5e4e549f2f, run 50052365991) the Windows npm test shows at least 170 failing tests and at least 52 test files that hang until the 60 minute job limit. Causes: land job-keeper borrow (about 34), the Windows lock helper holderLock.lockFd missing in test helpers (about 31), event-store-unsupported-platform (10), config-platform-unsupported (7), git-lock-handover-unsupported (3), Windows path and ESM URL handling (about 10), socket EACCES and EPERM on temp paths (3), empty JSON from the real CLI (3).

# Done when

npm test on the Windows cross-os leg runs to completion inside the job time limit with every failure fixed or documented as a platform limit; the Windows asset decision in release.yml again requires cross-os (windows-latest) to pass; the release notes no longer carry the Windows limitation text.

# Notes

Related existing row p-5zpg2d67jq (Windows tests still red). Probe change is one env line FGOS_FULL_SUITE_QUEUE off on the Windows npm test step, same as commit 214926fe61 on the macOS branch. Plan the causes as separate items; the Event Store, config platform and lock gaps overlap the macOS rows p-udfc3pk6f2 and p-ciwn2xwl4i.
