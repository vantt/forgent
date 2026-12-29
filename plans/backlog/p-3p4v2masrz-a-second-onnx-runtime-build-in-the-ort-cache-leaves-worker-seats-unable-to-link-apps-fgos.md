---
id: p-3p4v2masrz
title: A second ONNX Runtime build in the ort cache leaves worker seats unable to link apps/fgos
status: proposed
area: agent-confinement
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-3cui@fg-server
---

# Why

On fg-server the ort cache (~/.cache/ort.pyke.io/dfbin) has held two builds since 2026-12-15 08:34: x86_64-unknown-linux-gnu (libonnxruntime.a) and x86_64-pc-windows-msvc (onnxruntime.lib, DirectML.dll). `single_ort_lib_dir` in packages/execution/engine/src/confinement/policy/resolver.rs counts every directory under dfbin/<triple>/<hash> and answers none unless there is exactly one, so a confined seat gets no library directory. On 2026-12-22 the lead of plan 261222-1321-free-agent-slots-per-machine reported that its worker seats cannot link apps/fgos, which its phases 1, 3, 4, 5 and 6 need. Fetching the library for another platform once is enough to cause this on any machine.

# Done when

With builds for several target triples in the cache, a seat on a Linux host is given the build of the host triple and links apps/fgos; a build for another triple never changes the answer; two builds of the same triple are still refused, and the refusal is visible in the run's result. The existing proof in packages/execution/engine/tests/confinement_policy.rs is extended to show this.

# Notes

The function's comment says several builds cannot be told apart, but the path carries the triple. Moving the Windows copy aside by hand (owner question filed on 2026-12-22 against plan 261222-1321) unblocks one machine only. Who fetched the Windows build is not known.

2026-12-29, fg-server2, the same fault: `~/.cache/ort.pyke.io/dfbin` holds three targets (x86_64-unknown-linux-gnu, x86_64-pc-windows-msvc, aarch64-apple-darwin), so a seat gets no library directory. The producer seat of phase 4 of plan 261228-2356 (unit-run-1798478127250-36669f18, 00:15) could not link `cargo test -p fgos`, spent part of about 22 build minutes on rustflags workarounds and a cold target in /tmp, and was cut at `runner.timeoutMs` (35 min); the retry took 14 minutes. The host side uses a different cache (`ORT_LIB_LOCATION`, `scripts/ort-static.mjs`, ~/.cache/fgos/ort-static) that the seat does not receive (p-xmmthyoyff).
