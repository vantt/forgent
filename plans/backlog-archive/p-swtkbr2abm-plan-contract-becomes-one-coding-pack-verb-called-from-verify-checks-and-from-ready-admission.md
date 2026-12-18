---
id: p-swtkbr2abm
title: Plan contract becomes one coding-pack verb, called from verify.checks and from ready admission
status: done
statusC: done
priority: P2
area: coding-pack
workType: task
created: 2026-12-17
createdBy: agent:claude-c4po@fg-server
---

# Why

The plan contract content check (scripts/plan-contract-check.mjs, Node) is enforced only by .githooks/pre-commit, which does not run for rebase, auto merge, fast-forward, cherry-pick, --no-verify, land (plumbing), verify.checks, admission to ready, or CI. Measured 2026-12-17: warm run 0.5-0.9 s, cold first run 12.6 s (Node addon stage); fast-lane rules exist twice (Node script and fast_lane_not_small in packages/supervision/rust/src/portfolio.rs). The 2026-12-15 owner decision (brainstorm-261215-1137, Q4) put plan contract content in the coding pack, but plans 261215-1236 and 261215-1327 moved only authority and test/verify. Evidence: plans/reports/ (this session's investigation, to be written by the planner from the findings below).

# Done when

`fgos coding plan check <files>` exists in domains/coding/rust and owns every plan contract rule including fast-lane (one copy); scripts/plan-contract-check.mjs and its callers are gone in the same change (L10); verify.checks lists it first and it runs only when the diff carries plans/*/plan.md or phase-*.md; admission to ready calls the same verb and refuses a plan that fails; .githooks/pre-commit calls the verb or drops the check, and its stale comment (line 776) is fixed; the key verify.regenerate.files read by the land door gets a domain-neutral name or is supplied by the pack; one owning test per behaviour. Land gains no step.

# Notes

Principle (owner, 2026-12-17): never block, never do unneeded work. Land must stay free of heavy checks (it holds the merge slot). Check cheap and early in verify.checks; run only when the diff has plan files. Consider dropping `cargo fmt --check` from verify.checks (regenerate already runs cargo fmt --all; 4.6 s per branch, 0 failures in the 3 local verify records, sample too small to decide). Not in scope: the 22 minute test step (one verify record: tests 1323 s) is a separate row. Legacy plans fail `--all` (9 ERROR lines), so the gate must judge only plans in the diff. Not verified: plan_lint in fgos-execution; other consumers of is_plan_file (backlog_checkpoint, discovered_work, head_relay).
