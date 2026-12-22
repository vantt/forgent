---
contract: plan-v1
title: "A CACHEDIR.TAG written on a full disk stays empty and is never repaired, so cargo clean refuses that cache"
lane: fast
status: running
blockedBy: []
base: 23e24f7b840f43d86b856174049dba21205fc6ea
lead: head:lead-forgent-261223-0527-fast-p-076cf
host: fg-server2-jdp2bv
source:
  - p-vt3mvsap3e
footprint:
  - plans/261223-0527-fast-p-vt3mvsap3e/**
  - packages/git/rust/src/land.rs
  - packages/git/rust/tests/land.rs
  - packages/distribution/rust/tests/targets.rs
  - packages/git/contracts/mutation-census.v1.json
  - changelog.d/261223-0527-incomplete-cachedir-tag-is-repaired.md
created: 2026-12-23
---

# A CACHEDIR.TAG written on a full disk stays empty and is never repaired, so cargo clean refuses that cache

## Outcome

write_cachedir_tag (packages/git/rust/src/land.rs) creates the file and then writes the signature. When the write fails, for example on a full disk, an empty file stays, and every later call takes it as done because the file exists. The size trim still works, because it only asks whether the file is there, but cargo clean checks the signature, so reaping that head cache would fail each time until a person repairs the file. The flaw is older than plan 261222-1831-kept-build-caches-are-marked-and-trimmed, whose review found it by reading; it was not reproduced. That plan calls the function on every kept cache, also when disk is low.

## Acceptance criteria

1. [core] After a failed write no marker file without the signature is left behind, or a later call repairs one that fgOS wrote incompletely, and a test proves it.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-vt3mvsap3e` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-vt3mvsap3e | `git` | fast lane: modifies existing code of component `git` (`write_cachedir_tag`); the fixtures that depend on it are in `packaging-distribution` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-vt3mvsap3e](phase-01-fast-lane.md) | - | `plans/261223-0527-fast-p-vt3mvsap3e/**`, `packages/git/rust/src/land.rs`, `packages/git/rust/tests/land.rs`, `packages/distribution/rust/tests/targets.rs`, `packages/git/contracts/mutation-census.v1.json`, `changelog.d/261223-0527-incomplete-cachedir-tag-is-repaired.md` | 1 | running |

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
