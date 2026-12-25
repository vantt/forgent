---
contract: plan-v1
title: "A doctor row scope change meets its proof before it lands"
status: running
lead: head:lead-forgent-261224-0737-doctor-9b011
host: fg-server-sqs7es
base: a5a29a8b1d6d36d14ae1e442b445bff7edc00ed1
blockedBy: []
footprint:
  - apps/fgos/src/wiring/doctor/mod.rs
  - test/rust-host/closing-block.test.mjs
  - packages/git/contracts/mutation-census.v1.json
  - plans/261224-0737-doctor-scope-change-meets-its-proof/**
source:
  - p-3ycelhhfa5
created: 2026-12-24
---

# A doctor row scope change meets its proof before it lands

## Outcome

Every doctor row has a scope, and only a failing row of scope `release` stops `fgctl init`, `upgrade` and `repair`. One
end-to-end test, `test/rust-host/closing-block.test.mjs`, proves that stop with a real row, `main-checkout-hook-wired`.
After this plan, a change of that row's scope turns a fast host test red in the checks that run before a land, and the
failure names the end-to-end test to update. Today those checks stay green, and only a full run on main finds the stale
test.

## Acceptance criteria

1. [core] A Rust test of the `fgos` crate reads the registry the host embeds and fails when `main-checkout-hook-wired`
   is not of scope `release`; its failure message names `test/rust-host/closing-block.test.mjs`. Proof: the test passes
   with `cargo test -p fgos <its name>`, and the phase report quotes its red output while it temporarily names
   `workflow-case-bindings`, a row of scope `project`.
2. [core] The checks before a land run that test for a change of the registry alone. Proof: in a scratch clone where
   only `packages/distribution/contracts/doctor-registry.v1.json` differs, `fgos coding test plan` lists `fgos` under
   `crates.tests` (commands and first measurement: Facts); the phase report quotes a repeat.
3. [core] `test/rust-host/closing-block.test.mjs` passes with its assertions untouched.

## Non-goals

- Changing the 20-second limit of the test selection, or exempting a test from it. The closing-block test costs 113 CPU
  seconds; running it for every change that reaches `fgctl` would slow every such land.
- A copy of every row's scope in a test. It would repeat the registry and fail on every intended change.
- Changing the scope of any row, or the rule of what stops a release.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The check that the row the closing-block test fails is a release row | `doctor-readiness-registry` | one test beside the host's existing registry tests; at: apps/fgos/src/wiring/doctor/mod.rs |

## Design

**Cause.** The selection already picks the closing-block test for a registry change (reason: `uses rust:fgctl, which a
Rust change rebuilds`). It then defers the test: one chosen only through a dependency and costing 20 CPU seconds or more
is left to the full run (`defer_heavy` in `domains/coding/rust/src/test/select.rs`). A new mapping alone would change
nothing.

**Choice.** The backlog row allows a mapping, or a proof kept next to the registry. This plan takes the second. The
crates a change reaches are never deferred, and a registry change reaches `fgos`, so a test there always runs. It asserts
only the one scope the end-to-end test relies on.

**Why one row is enough.** The closing-block test names one doctor row by id. Its other cases expect either `Ready` with
no `Note:` line, so no row fails and no scope matters, or the repair of a missing gateway token, which follows the row's
fix and not its scope (that case checks only the start of the output, so a new `Note:` line would not break it).
`fgctl-init.test.mjs` takes the ready state from the run, and the `ready-degraded` cases of
`fgctl-init-preflight-tail.test.mjs` and `fgctl-upgrade.test.mjs` break a tail step, not a row.

**Alternatives rejected.** Running deferred tests when their input file changed: a registry edit defers 24 heavy tests
today, and all would run. A check in `test/setup/doctor-registry.test.mjs`: that file costs 17.7 CPU seconds, just under
the limit, so it could be deferred later without anyone noticing.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Check the scope beside the registry](phase-01-check-the-scope-beside-the-registry.md) | - | apps/fgos/src/wiring/doctor/mod.rs, test/rust-host/closing-block.test.mjs, packages/git/contracts/mutation-census.v1.json | 1 | running |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the branch | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| The row asks that "a scope change cannot reach main with a stale test". The plan guards the one row an existing test depends on, not every row; a future slow test that relies on another row's scope needs its own check. | q-w65qomdaim |

### Split
One phase and one land: a small test and the comment that points to it; one revert undoes both.

## Owner questions

- q-w65qomdaim, "Duyệt kế hoạch: thêm một test nhanh để đổi phạm vi dòng doctor không còn lọt lên main với test cũ?": the owner answered `Approve` on 2026-12-24, including the narrowing to one guarded row.

## Reality check

Reader: a fresh agent started for this check, which did not write the plan and wrote no file in the repository.
Worst case: the closing-block test later moves to another row and the Rust test is not updated; a scope change of that new
row then passes the checks before a land and only a full run finds the stale test, as on 2026-12-11.
Not checked: no build, lint or test was run, so the new test and the closing-block test are unproven; whether a worker's
cage can run the closing-block test; macOS and Windows, where its failing-row case can be skipped.

| finding | disposition |
|---|---|
| The fallback proof of criterion 2 asked the lead to edit the registry, which a lead may not do | accepted: the worker proves it in a scratch clone |
| The temporary registry edit was outside the footprint | accepted: the red run now changes only the new test, and the registry changes only in the scratch clone |
| One guarded row is narrower than the text of the backlog row | accepted: listed under Beyond the rule and put to the owner in the approval question |
| The row id lives in two tests, tied only by a comment | accepted: kept as a named risk and stated as the worst case |
| "No `Note:` line" is not checked by the repair case | accepted: the sentence in Design now says so |

## Risks and rollback

- If the closing-block test later uses another row, the Rust test would guard the wrong one. A comment at that case
  names the Rust test, and editing the file makes the closing-block test itself run before the land.
- Rollback: `git revert` of the land commit. No stored state changes.

## Facts

- The incident: `c632d8984c` changed scopes in the registry on 2026-12-10; `e82930d61d` fixed the stale test.
- The rule itself is proven over made-up rows in `packages/distribution/rust/src/init.rs`
  (`only_a_failing_release_scope_row_stops_a_release_and_a_scopeless_row_counts_as_one`). Only the deferred end-to-end
  test ties it to the real registry.
- Measured on `base`, and repeated by the reader: `fgos coding test plan` deferred 24 heavy tests, the closing-block test
  among them, and listed `fgctl`, `fgos`, `fgos-distribution` and `fgos-event-store` under `crates.tests`. Commands:
  `git clone --shared <main checkout> <scratch>/probe`; copy `.fgos/runtime/test-deps.json` of the main checkout to the
  same path in the clone; change one scope in the clone's registry; from the main checkout run
  `fgos coding test plan --dir <scratch>/probe --base HEAD --json`.
