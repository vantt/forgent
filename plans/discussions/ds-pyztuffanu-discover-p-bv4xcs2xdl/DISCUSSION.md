---
id: ds-pyztuffanu
title: "Discovery: The `executor-skills-installed` message still says a worktree gets skills \"only from worktreeSetup provisioning\""
status: settled
source:
  - p-bv4xcs2xdl
created: 2026-12-25
case: wf-run-1798164688494-65dedb4b
---

# Discovery: The `executor-skills-installed` message still says a worktree gets skills "only from worktreeSetup provisioning"

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The executor-skills-installed failure message, pass message and doc comment in packages/execution/rust/src/checks.rs still say a linked worktree gets skills only from worktreeSetup provisioning, but provision() copies the main checkout's git-ignored skill directories itself, before the setup commands. Reword them and assert the wording in the Rust unit tests of the same file, which stand in for the test/setup/model-pool-checks.test.mjs the row names and that no longer exists.

## 4. Quyết định đã chốt

**D1**

> The Rust check owns the strings; the row's .mjs paths are stale and no file needs to be recreated.

**D2**

> The released CHANGELOG.md line stays as history; a user-visible wording change gets a changelog.d fragment (AGENTS.md install/setup/doctor gate).

**D3**

> The same stale claim in core/skills/_shared/cook-worker-contract.md is outside Done when and is reported as discovered work.

## Hand-off

**Outcome (the item as written)**

> The `executor-skills-installed` message still says a worktree gets skills "only from worktreeSetup provisioning"
> 
> 
> # Why
> 
> Worktree skill provisioning is now a default step of `provisionWorktree` (`provisionSkillRoots`), not a `worktreeSetup` command (the `ak-*` command line was removed from this repository's config); the row text (`src/setup/model-pool-checks.mjs`, two strings and a comment) and the CHANGELOG line that quotes it are one wording behind.
> 
> # Done when
> 
> The two strings say a worktree receives the main checkout's git-ignored skill directories from its provisioning step; `test/setup/model-pool-checks.test.mjs` asserts the wording.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> cargo test -p fgos-execution --lib checks::

**Evidence**

> packages/execution/rust/src/checks.rs:730 - doc comment says a linked worktree gets skills from worktreeSetup provisioning alone
> packages/execution/rust/src/checks.rs:801 - failure message says skills come only from worktreeSetup provisioning
> packages/execution/rust/src/checks.rs:832 - pass message says the same
> packages/execution/checkout/src/provision.rs:212 - provision_skill_roots copies the skill directories the main checkout ignores and the checkout lacks
> packages/execution/checkout/src/provision.rs:351 - provision() calls provision_skill_roots as its own step, before run_setup_commands
> packages/execution/rust/src/checks.rs:1632 - unit tests of executor_skills_installed; those read do not assert the worktree wording
> CHANGELOG.md:950 - released line quotes the old wording

Source: p-bv4xcs2xdl

discussion: settled
