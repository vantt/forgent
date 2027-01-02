---
id: p-wrohrsasnp
title: "Verification and eval system for the fgOS harness: discuss how to apply it and where it fits (owner request 2026-12-01)"
status: proposed
priority: P2
area: unplaced
goal: p-7ae65ll46p
ceiling: execute
created: 2026-12-01
createdBy: secretary:fgos-25mg@fg-server2
---

# Why

The owner asked on 2026-12-01 for a shaper to discuss and find a way to apply a verification and eval system to the fgOS harness, so that harness behaviour (heads, routing, land, release, skills and rules) is measured by evidence instead of by claims.

# Done when

A settled discussion states what is verified and evaluated, at which layer, with which proof and measure, how it fits the existing owning proofs and the definition of done, and hands off to a planner with acceptance criteria.

# Notes

Shaped by a shaper under plans/discussions. Check prior art first: existing proofs, fgos metrics, friction, retrospective, and the ak eval decision profiles.

Code that exists (checked 2026-12-29): phase 1 of plan 261201-2353-verification-eval-engine (check-contract and eval-suite schemas plus the Rust loader in packages/execution) is on branch verification-eval-engine/p01 on origin, commit 53ac506e54, not reviewed, not landed, about 7000 commits behind main. The plan is draft; its council amendment 7 asks to close two points of that branch (the copied source walk, the architecture-map drift) before later phases.
