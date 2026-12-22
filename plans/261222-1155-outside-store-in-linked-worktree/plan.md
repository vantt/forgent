---
contract: plan-v1
title: "A stripped linked worktree compiles with the held outside store of its main checkout, and its model lookup stays the main checkout's after a command created .fgos/runtime there"
status: draft
blockedBy: []
footprint:
  - plans/261222-1155-outside-store-in-linked-worktree/
  - apps/fgos/src/wiring/context_engine.rs
  - apps/fgos/src/wiring/portfolio.rs
  - apps/fgos/tests/context_engine.rs
  - packages/agent-context-engine/rust/src/store.rs
  - packages/agent-context-engine/rust/src/outside.rs
  - packages/agent-context-engine/rust/tests/store.rs
  - packages/agent-context-engine/rust/tests/repository_units.rs
  - docs/platform/agent-context-engine/spec.md
  - changelog.d/261222-1155-outside-store-in-linked-worktree.md
source:
  - p-aho4qjp3fl
  - p-arszphqjdi
created: 2026-12-22
---

# A stripped linked worktree reads the main checkout's held outside store

## Outcome

`npm run build:skills` and `fgos coding authority render` in a fresh linked worktree leave `AGENTS.md` byte-equal to main's (the `Outside tools` section stays), and a context-engine check run twice in a stripped linked worktree reads the rule count main reads.

## Findings (facts phase, read from code on 2026-12-22)

- p-aho4qjp3fl: `fgos worktree create` strips the tracked `.fgos/` of a linked worktree (skip-worktree). The context-engine compile read the held store (`.fgos/instructions/outside/held.json`) under the worktree root; a missing `held.json` reads as no held units, so the compiled set had no `outside:` rules and `AGENTS.md` lost the section (9 lines). Reproduced in a worktree made by `fgos worktree create`.
- p-arszphqjdi: the row's defect (`model_dir` reading a worktree's bare `.fgos` as its own project) was already fixed by `ee9ee6893e` (`domains/coding/rust/src/authority/model_dir.rs` takes the worktree's config only when a project config file is present; the old file `apps/fgos/src/wiring/authority_model_dir.rs` is gone, moved into the coding pack). The authority verbs own that proof (`domains/coding/rust/tests/authority_verb.rs`, test `a_linked_worktree_without_its_own_project_config_reads_the_model_its_main_checkout_configures`). The context engine no longer reads the authority model at all (an owner is the directory a unit sits in), so what the row's Done-when asks of the context-engine check is a wiring fact; phase 2 proves it.

## Decision: read from the main checkout, not refuse (the smaller honest door)

Refusing by name when `held.json` is absent would make `land.regenerate.run` fail in every worktree `fgos worktree create` makes, since each one is stripped; workers could never regenerate. Reading the main checkout's store is one small function in the host (`held_store_root`, the same rule `authority.modelDir` already follows: own file if present, else the main checkout) and one new optional field on `StoreHome`; the check and compile read the held store through it. Caveat recorded: a dirty held store in the main checkout is what such a worktree reads (the same is true of the model directory).

## Acceptance criteria

1. [core] Compile in a stripped linked worktree yields the same rule count and digest as main's, outside units included. Proof: `apps/fgos/tests/context_engine.rs` `compile_in_a_stripped_linked_worktree_carries_the_outside_units_its_main_checkout_holds`; fails without the change.
2. [core] `npm run build:skills` and `fgos coding authority render` in a fresh linked worktree leave `AGENTS.md` byte-equal to main's. Proof: closing report, run against a clean clone of the branch.
3. [core] A context-engine check run twice in a stripped linked worktree counts the rules main counts both times. Proof: `a_check_run_twice_in_a_stripped_linked_worktree_counts_the_rules_main_counts_both_times`.
4. [core] The spec section 9 states where the held store is read from; a changelog fragment exists.

## Non-goals

- The held store write side (`hold`, capture) is unchanged: it still writes under the project root it runs in.
- Any change to `fgos worktree create`.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `StoreHome.outside_root` and `held_store_root` | agent-context-engine | extends the existing store input; no new component |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Held store read from the main checkout](phase-01-held-store-root.md) | - | packages/agent-context-engine/rust/src/store.rs, packages/agent-context-engine/rust/src/outside.rs, packages/agent-context-engine/rust/tests/store.rs, packages/agent-context-engine/rust/tests/repository_units.rs, apps/fgos/src/wiring/context_engine.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/tests/context_engine.rs, docs/platform/agent-context-engine/spec.md, changelog.d/261222-1155-outside-store-in-linked-worktree.md | 1 | draft |
| 2 | [Check twice in a stripped worktree](phase-02-check-twice.md) | 1 | apps/fgos/tests/context_engine.rs | 2 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land after rebase on origin/main | git push origin HEAD:main | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Two phases; the second adds one test to the file the first edits, so it waits for it.

## Owner questions

None. The choice between refusing and reading is made above and is reversible by one commit.

## Risks and rollback

Risk: a worktree reads the main checkout's working-tree held store, so an uncommitted change there is read by every stripped worktree until landed (the model directory already behaves so). Rollback: revert the commit; nothing outside the repository changed.
