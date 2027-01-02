---
id: p-wml7z4k6zz
title: The Rust test selection falls back to the whole workspace when Cargo.lock only relinks known packages or a file under a crate-less package directory changes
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

Of 145 selective test runs recorded on fg-server since 2026-12-20, 54 ran all 56 crates (cargo p50 32 min, against 13 min for narrowed runs). Replayed from git on 2026-12-29: 27 of them only because Cargo.lock changed dependency edges between packages already there, with no package added, removed or upgraded, and 14 only because a file changed under a package root that holds no crate (packages/component-authority, domains/council, domains/marketing). Almost every plan that declares an authority row hits the second one.

# Done when

A change whose Cargo.lock diff only relinks known packages selects the crates whose dependencies changed, a change under a crate-less package root selects only the crates that read it, and an added or upgraded package still selects the whole workspace. Tests cover the three cases.

# Notes

Read in domains/coding/rust/src/test/cargo.rs: RUST_SOURCE_FILES and the unowned-path branch of changed_crate_dirs. Expected gain is small alone: in a replay of 47 runs without these two causes the selection still reached 39 of 56 crates (p50), because the crate is a coarse unit. The wider design is discussion ds-manamp7ukt (land queue), section 3 rows 20 and 22. The replay used today's crate graph and could not see uncommitted changes. Related: p-tvljgdrmqy, p-ly3lpnt4xk, p-hfsheqt3j7.
