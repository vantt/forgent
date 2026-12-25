---
id: p-2up37tczqy
title: Doctor event-store-legacy-layout fails on a sealed legacy history that holds porting/, so no release of main can activate
status: done
statusC: done
area: event-store
workType: bug
created: 2026-12-25
createdBy: supervisor:fgos-osyg@fg-server2
---

# Why

Release c-2832410-1798182733708 of a0b88d736e passed every check and was rolled back on 2026-12-25 16:26 (+07) because fgctl upgrade ended on this doctor check: "legacy ref missing or differs from fence". The previous release does not report it. Commit bc899c4ffd (retire the legacy porting reads) removed porting/ from the entries verify_legacy_tree accepts (packages/event-store/rust/src/legacy_import.rs) and from export::allowed (packages/event-store/rust/src/export.rs). The sealed commit refs/fgos/legacy of this repository (7e456df674) still holds porting/docs/distillery/state/porting/events.jsonl, and its seal covers it, so the check answers unsafe legacy tree entry. The seal is immutable history; every clone and project whose legacy commit holds porting/ is affected. Owner decision 2026-12-25: fix this before the next release and the GitHub release candidate.

# Done when

1. verify_legacy_tree accepts a sealed legacy tree that holds porting/<dir>/events.jsonl and still recomputes the seal over it; the doctor check event-store-legacy-layout passes on this repository's refs/fgos/legacy. 2. Porting events stay retired: no read returns them and no export writes them. 3. An unsafe entry (a symlink, an unknown top directory, a tampered porting file) is still refused. 4. The proof extends packages/event-store/rust/tests/legacy_import.rs, with a legacy tree that holds porting/.

# Notes

Do not rewrite refs/fgos/legacy or its fence. export::allowed is shared by the export path and the verifier: check its other callers before widening it. The cause was read from the code and the tree listing; the failing check was not re-run alone.
