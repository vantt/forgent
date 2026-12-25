---
id: p-yzjvdsi733
title: Two human-gate tests fail in every linked worktree fgOS creates because they read the checkout's own .fgos/config.yaml
status: done
statusC: done
area: human-gate
workType: task
discoveredFrom: p-hajxjxbhzu
created: 2026-12-22
createdBy: lead:fgos-ad2t@fg-server2
---

# Why

A worktree made by fgos worktree create leaves the tracked .fgos files out of its working tree (skip-worktree). facts::every_class_pattern_in_use_is_named_by_one_entry_and_never_by_a_wide_glob and risk::every_former_module_rules_path_stays_high_in_its_class_under_this_repositorys_config (packages/human-gate/rust/tests) read .fgos/config.yaml from their own checkout, get only the bundled classes and fail. They pass on main. The code:implement capability runs cargo test --workspace after every unit, so every implementation unit in a worktree settles blocked on them whatever it changed, its case never reaches child-verified, and an extra producer round is spent.

# Done when

Both tests give the same result in the main checkout and in a fresh worktree made by fgos worktree create, still judging this repository's committed config, and cargo test -p fgos-human-gate is green in that worktree.

# Notes

Seen 2026-12-22 at 294bbe7582: 33 passed, 2 failed in a stripped worktree. Sibling group: p-zfn2pn7s2c (tests that need rules.json). Its notes say other config-reading tests were fixed by reading the main checkout; these two were missed.
