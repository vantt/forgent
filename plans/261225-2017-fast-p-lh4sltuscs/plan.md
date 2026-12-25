---
contract: plan-v1
title: "Trunk red: the cleanup.ttlDays doc line in the bundled standard config lacks its Default sentence, so every release check fails"
lane: fast
status: running
blockedBy: []
base: 655c9a8c3c6a0b62a1f10057392482fdc0f0af72
lead: head:lead-forgent-261225-2017-fast-p-cd988
host: fg-server2-jdp2bv
source:
  - p-lh4sltuscs
footprint:
  - plans/261225-2017-fast-p-lh4sltuscs/**
created: 2026-12-25
---

# Trunk red: the cleanup.ttlDays doc line in the bundled standard config lacks its Default sentence, so every release check fails

## Outcome

Commit 2f2ea1bf2d rewrote the doc line of cleanup.ttlDays in core/config-standard/cleanup.yaml by hand and left out the closing sentence 'Default: 7.' that the schema render adds. The test every_doc_line_in_a_bundled_standard_file_is_the_render_of_its_schema_node in packages/config/rust/tests/registry_defaults.rs fails on it, so release run c-2643413-1798202706646 ended checks-failed on 2026-12-25 at 20:16 (+07). No release can be made until it is fixed; the mailbox delivery fixes (1c598cf863) wait for one.

## Acceptance criteria

1. [core] The doc line of cleanup.ttlDays in core/config-standard/cleanup.yaml equals the render of its schema node, and every test in packages/config/rust/tests/registry_defaults.rs passes unchanged.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-lh4sltuscs` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-lh4sltuscs | `config` | fast lane: modifies existing code in area `config` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-lh4sltuscs](phase-01-fast-lane.md) | - | `plans/261225-2017-fast-p-lh4sltuscs/**` | 1 | ready |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the phase branch after the pre-land verification | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Single one-phase fast-lane plan; the lead widens the footprint to the small file set it needs and closes at branch land.

## Owner questions

None.

## Risks and rollback

- If the fix exceeds 6 code files, touches a guarded path, or needs an owner decision, withdraw the plan, keep the worktree, and raise `fast-lane-escalated` for the full path.
- Rollback: revert the single land commit.
