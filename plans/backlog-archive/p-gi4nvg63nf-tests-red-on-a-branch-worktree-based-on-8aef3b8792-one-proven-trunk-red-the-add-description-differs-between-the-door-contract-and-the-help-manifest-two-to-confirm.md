---
id: p-gi4nvg63nf
title: "Tests red on a branch worktree based on 8aef3b8792: one proven trunk red (the add description differs between the door contract and the help manifest), two to confirm"
status: done
statusC: done
area: work-item
workType: task
created: 2026-12-22
createdBy: agent:claude-xpvr@fg-server
---

# Why

2026-12-21, `cargo test --no-fail-fast -p fgos -p fgos-work-item -p fgos-choice -p fgos-host-runtime` in a linked worktree of fix/classify-resume-lock (base 8aef3b8792) ended with four red tests. One is already row p-hajxjxbhzu (session-rotation hook, the project has no name) and is not repeated. The other three:

1. apps/fgos/tests/backlog_door_schema.rs `schema_flags_and_descriptions_equal_the_manifest_used_by_help`: PROVEN on the base commit. The `add` description in packages/work-item/contracts/backlog-door.v1.json differs from the one in packages/host-runtime/contracts/command-manifest.json at character 591 ('then up to three closed rows or done pla…' against 'and the add writes no edge itself; a sea…'), checked with git show on the base commit and on the branch. The branch's own verb `classify` matches.
2. packages/work-item/rust/tests/render/roundtrip.rs `every_backlog_file_parses_renders_and_diffs_empty`: failed on plans/backlog/p-3mb6wnhusd-the-component-authority-model-has-no-exceptions-and-no-second-door.md with Change{field: strategicTheme, was: None, now: Some("GD")}. The branch changed no backlog file. NOT confirmed on the base.
3. fgos-host-runtime `external_process_tests::test_supervisor_cancellation_path`: failed in 0.42 s, cause not looked at. NOT confirmed on the base; machine load was about 12 and a load effect is possible.

# Done when

Each of the three passes on main in a clean worktree and in the main checkout, or has its own row naming an owner once its cause is known. The `add` description exists in one source and the other copy is generated from it, or the schema test names the drifting verb and text in its failure.

# Notes

Trunk red, to be owned under the trunk-red rule of the unattended-run law. For (1), hand-editing both files is what makes them drift (I edited both for `classify` by hand); the manifest should be generated from the contract. For (2) and (3) first run them on the base commit in a clean worktree to learn whether they are trunk red or load or environment.
