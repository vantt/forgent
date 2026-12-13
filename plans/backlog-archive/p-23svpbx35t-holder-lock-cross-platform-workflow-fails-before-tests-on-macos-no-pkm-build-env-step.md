---
id: p-23svpbx35t
title: "holder-lock-cross-platform workflow fails before tests on macOS: no pkm-build-env step"
status: done
priority: P2
area: holder-lock
created: 2026-12-02
createdBy: lead:fgos-qt77@fg-server2
---

# Why

Run 46890982133: the macOS job cannot fetch the private pkm-core dependency because .github/workflows/holder-lock-cross-platform.yml lacks the ./.github/actions/pkm-build-env step that release-assets-check.yml has, so the workflow proves nothing on macOS or Windows. Found by the review of plan 261202-1059 phase 3 (2026-12-03).

# Done when

holder-lock-cross-platform.yml runs the pkm-build-env step before cargo, and a run on main reaches the Rust test step on every OS.

# Notes

release-assets-check.yml (windows git custody) now runs fgos-holder-lock --lib and carries criterion 4 of 261202-1059 meanwhile.

2026-12-04, plan 261203-1922: same commit and runs as p-3tokhhkr3t: pkm-build-env runs with no OS condition before every cargo step (05fd59b78b); runs 47191507438, 47245279507.
