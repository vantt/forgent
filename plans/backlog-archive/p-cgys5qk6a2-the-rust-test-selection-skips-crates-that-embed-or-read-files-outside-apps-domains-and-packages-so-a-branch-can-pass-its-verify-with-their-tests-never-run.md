---
id: p-cgys5qk6a2
title: The Rust test selection skips crates that embed or read files outside apps, domains and packages, so a branch can pass its verify with their tests never run
status: done
statusC: done
area: coding-pack
workType: task
source:
  - discussion:ds-manamp7ukt
created: 2026-12-29
createdBy: shaper:fgos-5esw@fg-server
---

# Why

changed_crate_dirs (domains/coding/rust/src/test/cargo.rs) counts a path as Rust source only under the first path segments that hold crates (apps/, domains/, packages/) plus four workspace files. A change under core/, test/, docs/ or .github/ answers 'no Rust source changed' and cargo does not run, although crates embed or read such files: fgos-observe embeds core/observe/definitions/*.json and fgos embeds test/rust-host fixtures. Inside packages/ a file of another package is also missed when the reading crate does not depend on that package's crate (fgos-coding embeds packages/supervision/contracts/plan-vocabulary.v1.json). A scan on 2026-12-29 of literal include_str!/include_bytes! and CARGO_MANIFEST_DIR paths found 31 embedded and 32 read file pairs of this kind, in 10 crates each. Paths built at run time are not counted.

# Done when

A change to a file a crate embeds or its tests read selects that crate's tests wherever the file lies, proven by a test with a file outside the source prefixes and one in a package the crate does not depend on; a file no crate uses still selects none.

# Notes

Found by reading the code and scanning the tree; no red on main was traced to it, and Node tests may cover some cases. cargo already lists embedded files in its .d dependency files (checked for core/observe/definitions/runs-total.query.json); files read at run time are not there. The nightly and release runs are whole and still catch it. Any reuse of green results must wait for this, because an incomplete input list would mark a stale result as green. Source: discussion ds-manamp7ukt section 3. Related: p-wml7z4k6zz, p-ly3lpnt4xk.
