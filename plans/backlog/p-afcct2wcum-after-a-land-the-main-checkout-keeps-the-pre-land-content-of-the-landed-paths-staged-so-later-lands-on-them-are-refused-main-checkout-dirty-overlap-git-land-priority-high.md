---
id: p-afcct2wcum
title: After a land, the main checkout keeps the pre-land content of the landed paths staged, so later lands on them are refused main-checkout-dirty-overlap (git land, priority high)
status: proposed
priority: P1
area: git
created: 2026-12-04
createdBy: secretary:fgos-q2kg@fg-server2
---

# Why

After a land, the main checkout's index and worktree keep the pre-land content of the landed paths, staged. Every later land that writes those paths is refused main-checkout-dirty-overlap and the lead waits, held up to 1 hour. Seen twice: after tier-0 p06-r3 (8 paths, 2026-12-03) and after tier-9 p08 ee9b296be5 (3 paths: .github/cargo-deny.toml, .github/workflows/ci.yml, apps/fgos-gateway/Cargo.lock, 2026-12-04 15:5x). Each time it was fixed by hand with git restore --staged --worktree --source=HEAD after checking that the blobs equal the pre-land commit. p-sqppgb2jhq (release checks in the live main checkout, done) is a different cause; no existing row covers this.

# Done when

After a land, the main checkout's index and worktree for the landed paths equal the landed commit, with nothing staged left behind, proven by a Git test that lands paths and then reads the main checkout's status; or, where the main checkout was dirty on purpose, the land names the paths it left and why. A later land on the same paths is not refused main-checkout-dirty-overlap because of the earlier land.

# Notes

From lead:SUPERVISOR 2026-12-04 15:5x. Cause not yet found; it may be a fast-forward or reset step that skips paths. Related: p-l57a7tjhu7 and ds-ikrebviq4h (landing load and a dirty main checkout, done). The planner should fold it into plan 261204-1134.
