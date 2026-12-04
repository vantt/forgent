---
contract: plan-v1
title: "Stabilize the land door, the release gate and two reads: a footprint-listed .fgos file lands, a stale shared build directory and a remote download cannot turn a green release red, the timer resolves the launcher's release, operation choice reads results through a cap"
description: "The owner's order of 2026-12-05 06:10 relayed by the supervisor: one more small stabilization plan, run after 261204-2320, holding the new unplanned stability rows p-v5ee3ud76g, p-q3vwjxfg6o, p-ynyv25kr3d (P1), p-ah335xpqcj, p-q5zrq4pisc (P2). Fix sites checked on main at f61795e1b4."
status: draft
priority: P1
blockedBy:
  - 261204-2320-stabilize-land-heads-units
base: f61795e1b44d28433a9c954455185507850fdf50
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/standing-orders.md
  - p-v5ee3ud76g
  - p-ynyv25kr3d
  - p-ah335xpqcj
  - p-q5zrq4pisc
created: 2026-12-05
footprint:
  - plans/261205-0611-stabilize-land-door-gate-and-reads/**
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/land.rs
  - packages/git/rust/src/scoped_commit.rs
  - packages/git/rust/tests/scoped_commit_sync.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - test/rust-host/fgctl-init-fixture.mjs
  - test/rust-host/fgctl-init-download-sources.test.mjs
  - packages/host-runtime/rust/src/activation.rs
  - packages/host-runtime/rust/tests/activation.rs
  - packages/distribution/rust/src/timer.rs
  - src/runner/operation-choice.mjs
  - test/runner/operation-choice.test.mjs
  - changelog.d/**
  - plans/backlog/p-v5ee3ud76g-*.md
  - plans/backlog/p-q3vwjxfg6o-*.md
  - plans/backlog/p-ynyv25kr3d-*.md
  - plans/backlog/p-ah335xpqcj-*.md
  - plans/backlog/p-q5zrq4pisc-*.md
---

# Stabilize the land door, the release gate and two reads

The supervisor relayed the owner's order of 2026-12-05 06:10 ("gom các dòng ổn định mới vào một plan nhỏ luôn"): one more
small stabilization plan, run after `261204-2320`, holding the new unplanned stability rows. P1: p-v5ee3ud76g (the land
door's footprint check skips `.fgos/` paths), p-q3vwjxfg6o (doc-tests fail E0463 in the shared gate build directory),
p-ynyv25kr3d (the release gate's fgctl download test does a real network download). P2: p-ah335xpqcj
(`activated_host_bin` ignores the launcher's digest rule), p-q5zrq4pisc (operation choice reads stored results with no
cap). Not p-ldv3buicjb (work-item restructuring, waits for the next-plans discussion) and not p-ym7iigm6yp (the owner's A
or B is pending). p-fkx5mdmt42 is a duplicate of p-vnqtytfaes (plan `261204-2320` phase 6) and is dropped as such on
its own, not by this plan. After this plan the work stops for the owner's next-plans discussion.

**Order.** `blockedBy: 261204-2320`: the owner ordered this plan after it, and its phases 1-2 write the land door and
the release check that `2320` phases 1, 5 and 7 change. Once `2320` is done, every running-plan phase that writes these
files (`261204-1134` phase 6, `261204-1306`'s distribution phases) has landed before it, because `2320`'s own phases hold
on them; so no phase here needs a Hold line.

p-q3vwjxfg6o is worked here but stays out of `source`: its fix may need the `release` recipe (a `protectedConfigPaths`
key), in which case phase 2 stops and asks, and the row stays open.

## Outcome

1. **A lead lands a branch whose footprint lists a tracked `.fgos/` file through its normal land door;** an unlisted
   `.fgos/` path is still refused (p-v5ee3ud76g).
2. **A stale shared gate build directory cannot fail a green tree's doc-tests** (p-q3vwjxfg6o).
3. **The fgctl download-sources test never waits on a remote download** and leaves nothing behind (p-ynyv25kr3d).
4. **The timer and plain `fgos` resolve the same release,** by the launcher's digest rule (p-ah335xpqcj).
5. **Operation choice reads stored results through a byte cap** and skips an over-cap one (p-q5zrq4pisc).

## Acceptance criteria

1. [core] `packages/supervision/rust/tests/land.rs` shows a footprint-listed `.fgos/config.yaml` edit landing and an
   unlisted `.fgos/` edit refused `land-outside-footprint`; the run door case if phase 1 changed it; both crates' tests
   pass.
2. [core] The phase-2 report names the cause of E0463 with evidence; a test holds that state and shows the check no
   longer fails on it, or the report holds the owner question when the fix needs the `release` recipe. [debt-ok] part:
   the integration release check shows the doc-tests green on the shared build directory.
3. [core] `test/rust-host/fgctl-init-download-sources.test.mjs` passes with the model source at an unreachable remote,
   well inside 600 s, leaving no `fgos-tp-*` tree; the report names why the seed did not apply in ticket
   c-3339321-1796363144457.
4. [core] `packages/host-runtime/rust/tests/activation.rs` shows a `releasePath`/`artifactDigest` disagreement and a bad
   digest refused and a normal activation resolved; `cargo test -p fgos-host-runtime` and `cargo test -p
   fgos-distribution` pass.
5. [core] `test/runner/operation-choice.test.mjs` shows an over-cap `result.json` skipped while the other runs are
   chosen from; it passes.
6. [core] Each `source` row is set `done` with its commit; `npm test` and `cargo test --workspace` are green on the
   merged tree (`fgos release check --worktree <integration worktree>`).

## Non-goals

- p-ldv3buicjb and p-ym7iigm6yp.
- Any change to a `protectedConfigPaths` key (`release`, `land`, `runner.executors`, confinement) or a grant.
- A fresh build directory per check, or skipping doc-tests (phase 2 fixes the cause).
- Changing the launcher script (`launcher.sh`).
- New Node files (`test/node-files-baseline.txt` only shrinks).

## Authority map

Phase 3 changes test files only and phase 5 a runner module and its test; neither adds a contract.

| New thing | Model row | Note |
|---|---|---|
| Footprint judged with listed `.fgos/` files | supervision, git, write-scope | survivor: `fgos_write_scope::matches_including_store`, already used by the same door; retired: plain `matches` for the footprint |
| Gate build directory free of the E0463 state | run-supervisor | survivor: the release check's own build step; nothing new |
| Activated binary by the launcher's rule | host-runtime | survivor: `activated_host_bin`; retired: following `releasePath` alone |
| Capped read of stored results | runner | survivor: `readAgentFileSync`; retired: the two whole-file reads |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [A footprint-listed .fgos file lands through the normal land door](phase-01-land-footprint-sees-listed-store-paths.md) | - | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, packages/git/rust/src/scoped_commit.rs, packages/git/rust/tests/scoped_commit_sync.rs | 1 | ready |
| 2 | [A stale shared gate build directory cannot turn doc-tests red](phase-02-doc-tests-not-red-from-shared-target.md) | 1 | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs | 2 | ready |
| 3 | [The fgctl download-sources test never waits on a remote download](phase-03-download-test-offline.md) | - | test/rust-host/fgctl-init-fixture.mjs, test/rust-host/fgctl-init-download-sources.test.mjs | 1 | ready |
| 4 | [The activated host binary is resolved by the launcher's rule](phase-04-activated-host-bin-launcher-rule.md) | - | packages/host-runtime/rust/src/activation.rs, packages/host-runtime/rust/tests/activation.rs, packages/distribution/rust/src/timer.rs | 1 | ready |
| 5 | [Operation choice reads stored run results through a byte cap](phase-05-operation-choice-bounded-reads.md) | - | src/runner/operation-choice.mjs, test/runner/operation-choice.test.mjs | 1 | ready |
| 6 | [Integrate, gate, close the rows](phase-06-integrate-and-gate.md) | 1, 2, 3, 4, 5 | plans/261205-0611-stabilize-land-door-gate-and-reads/reports/**, changelog.d/**, plans/backlog/p-v5ee3ud76g-*.md, plans/backlog/p-q3vwjxfg6o-*.md, plans/backlog/p-ynyv25kr3d-*.md, plans/backlog/p-ah335xpqcj-*.md, plans/backlog/p-q5zrq4pisc-*.md | 3 | draft |

Phases 1, 3, 4 and 5 share no file and may run at once; phase 2 follows phase 1 (both may write the land door).
Capabilities: phases 1-5 `code:implement`, phase 6 `code:test`.

Prior art reused: `matches_including_store` (the land door's regeneration check); the release check's build step;
`seedModels` (`055a4e04ae`) and `docLocate.modelSource`'s local folder; the launcher's digest rule; `readAgentFileSync`.
Missing and added: nothing.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule. Phase 2's reproduction runs on a scratch copy under `.fgos/runtime/tmp/`, removed before the phase
reports; the live shared build directory is never edited by hand.

### Beyond the rule

None. Phase 2 stops and asks at run time if its fix needs the `release` recipe; no other phase touches a protected key,
a grant or a locked law.

### Split

Split by file into parallel phases with one integration phase; no staged releases, because each fix is local to its
door and reverts with one revert of its landed commit.

## Owner questions

None now. Phase 2 may produce one at run time (the `release` recipe).

## Risks and rollback

- **Phase 1 widens what the land door accepts.** Only literally listed `.fgos/` files, never a wildcard; the matcher is
  the one the door already uses for regenerated files, and an unlisted `.fgos/` path stays refused (criterion 1).
- **Phase 4 could refuse an activation that works today** if `releasePath` and `artifactDigest` already disagree on a
  machine. The doctor reads the same function, so the refusal is visible; the test covers the normal activation.
- **Phase 2 touches the shared build directory's handling.** It never deletes the directory and acts under the build
  lock; a wrong cleanup costs a rebuild, never work.
- Rollback: revert the plan's landed commits.

## Outstanding questions

None
