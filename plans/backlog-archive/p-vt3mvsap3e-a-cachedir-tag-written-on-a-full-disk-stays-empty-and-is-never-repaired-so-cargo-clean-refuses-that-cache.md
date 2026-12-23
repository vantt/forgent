---
id: p-vt3mvsap3e
title: A CACHEDIR.TAG written on a full disk stays empty and is never repaired, so cargo clean refuses that cache
status: done
statusC: done
area: execution-core
workType: task
discoveredFrom: p-orrtgr5733
created: 2026-12-22
createdBy: lead:fgos-mxkl@fg-server2
---

# Why

write_cachedir_tag (packages/git/rust/src/land.rs) creates the file and then writes the signature. When the write fails, for example on a full disk, an empty file stays, and every later call takes it as done because the file exists. The size trim still works, because it only asks whether the file is there, but cargo clean checks the signature, so reaping that head cache would fail each time until a person repairs the file. The flaw is older than plan 261222-1831-kept-build-caches-are-marked-and-trimmed, whose review found it by reading; it was not reproduced. That plan calls the function on every kept cache, also when disk is low.

# Done when

After a failed write no marker file without the signature is left behind, or a later call repairs one that fgOS wrote incompletely, and a test proves it.

# Notes

Smallest fix: remove the file this call created when the write fails. A marker with other content that fgOS did not write stays untouched.
