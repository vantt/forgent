---
id: p-54h4x7m6pv
title: A sub-verb --help lists only the required parameters, so optional flags such as --stream and --since are not listed
status: done
statusC: done
area: host-runtime
workType: task
created: 2026-12-28
createdBy: agent:claude-5ifu@fg-server2
---

# Why

fgos events export --help shows required --out only; the two bounding flags are declared in the command manifest but appear only in the description sentence. This holds for every sub-verb.

# Done when

fgos events export --help lists --stream and --since as parameters, with an owning test.

# Notes

Found while closing p-v7kgptar2o; the owner chose a separate row on 2026-12-28. packages/host-runtime/contracts/command-manifest.json declares out, stream (no description) and since.
