---
contract: plan-v1
title: "A release build can package an older binary from a shared cargo target directory"
lane: fast
status: draft
blockedBy: []
source:
  - p-vfx35d5fdn
footprint:
  - plans/261224-1410-fast-p-vfx35d5fdn/**
  - scripts/build-rust-distribution.mjs
  - test/rust-host/release-tree.test.mjs
created: 2026-12-24
---

# A release build can package an older binary from a shared cargo target directory

## Outcome

`node scripts/build-rust-distribution.mjs` packaged whatever release binaries already sat in the cargo target directory.
Run by hand on a second machine it reported success, activation reported Ready, and the staged `fgos` lacked a verb the
checkout had. The command now runs `cargo build --release --locked --workspace` before it packages, and stages nothing
when that build fails. The exported builder function is unchanged for callers that compile themselves (CI packaging).

## Acceptance criteria

1. [core] The build command never packages a binary without first building it from the checkout; a failed build stages
   nothing. Proof: the builder-script test in `test/rust-host/release-tree.test.mjs`.

## Non-goals

- Any change to the release recipe, to CI packaging or to what a release contains.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-vfx35d5fdn | `packaging-distribution` | fast lane: modifies the release build command |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | Compile before packaging | - | `scripts/build-rust-distribution.mjs`, `test/rust-host/release-tree.test.mjs` | 1 | done |

## Unattended run

### Host steps
None.

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Single one-phase fast-lane plan.

## Owner questions

None.

## Risks and rollback

- The release recipe already compiles first, so its second build finds everything current.
- Rollback: revert the single land commit.
