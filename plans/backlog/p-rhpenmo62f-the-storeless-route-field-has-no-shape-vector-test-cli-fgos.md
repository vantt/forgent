---
id: p-rhpenmo62f
title: "The storeless route field has no shape vector: test/cli/fgos-manifest.test.mjs STORE_FIELDS does not list it"
status: proposed
area: host-invocation-routing
workType: task
created: 2027-01-02
createdBy: agent:claude-33tl@fg-server
---

# Why

The fix to p-n3vhv4psyw added the route descriptor field storeless (apps/fgos/src/routing.rs, with a Rust shape check). The Node test test/cli/fgos-manifest.test.mjs keeps STORE_FIELDS = ['mutates_store','store_child'] and its both-sides test demands shared vector rows for every shape list; storeless has none, so the author left it out. Today the Node side does not check the field's shape, only the Rust test does.

# Done when

Either storeless gets shared vector rows and joins STORE_FIELDS, or the manifest test states that the Rust test owns its shape, with one owning proof either way (design principle 8).

# Notes

Evidence: transcript 62446e89 (report of the p-n3vhv4psyw fix); verified by rg: storeless is in routing.rs, absent from the manifest test.
