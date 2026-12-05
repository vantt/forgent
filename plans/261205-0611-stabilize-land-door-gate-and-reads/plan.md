---
contract: plan-v1
title: "Stabilize the land door, the release gate and two reads: a footprint-listed .fgos file lands, a stale shared build directory and a remote download cannot turn a green release red, the timer resolves the launcher's release, operation choice reads results through a cap"
description: "The owner's order of 2026-12-05 06:10 relayed by the supervisor: one more small stabilization plan, run after 261204-2320, holding the new unplanned stability rows p-v5ee3ud76g, p-q3vwjxfg6o, p-ynyv25kr3d (P1), p-ah335xpqcj, p-q5zrq4pisc (P2). Fix sites checked on main at f61795e1b4."
status: done
priority: P1
blockedBy:
  - 261204-2320-stabilize-land-heads-units
base: 1b9873790234e57c32c89195d5b3a0c6af93f5f6
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/standing-orders.md
  - p-v5ee3ud76g
  - p-ynyv25kr3d
  - p-ah335xpqcj
  - p-q5zrq4pisc
  - p-gujymqbnry
  - p-ytkdj7qfho
  - p-5bqyx2ukp7
  - p-ym7iigm6yp
  - p-xfesr7xwgr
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
  - packages/mailbox/rust/**
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/tests/permissions.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/src/wiring/git_incidents.rs
  - .fgos/config.yaml
  - core/skills/fgos-supervisor/SKILL.md
  - .agents/skills/fgos-supervisor/SKILL.md
  - plugins/fgOS/skills/fgos-supervisor/SKILL.md
  - apps/fgos/src/wiring/session_write_publish.rs
  - bin/fgos.mjs
  - domains/coding/skills/fgos-coding-shaping/SKILL.md
  - .agents/skills/fgos-coding-shaping/SKILL.md
  - plugins/fgOS/skills/fgos-coding-shaping/SKILL.md
  - changelog.d/**
  - plans/backlog/p-v5ee3ud76g-*.md
  - plans/backlog/p-q3vwjxfg6o-*.md
  - plans/backlog/p-ynyv25kr3d-*.md
  - plans/backlog/p-ah335xpqcj-*.md
  - plans/backlog/p-q5zrq4pisc-*.md
  - plans/backlog/p-gujymqbnry-*.md
  - plans/backlog/p-ytkdj7qfho-*.md
  - plans/backlog/p-5bqyx2ukp7-*.md
  - plans/backlog/p-ym7iigm6yp-*.md
  - plans/backlog/p-xfesr7xwgr-*.md
  - apps/fgos/src/wiring/doctor/identity.rs
  - apps/fgos/src/wiring/mailbox_verbs.rs
  - apps/fgos/src/wiring/mailbox_identity.rs
  - docs/platform/agent-mailbox/spec.md
  - apps/fgos/tests/mailbox_routes.rs
  - packages/mailbox/contracts/frame.v1.txt
  - src/cli/command-registry.mjs
  - src/session-host/head-request.mjs
  - test/session-host/head-request.test.mjs
  - packages/execution/node-addon/src/git/write_scope.rs
  - packages/execution/node-addon/src/lib.rs
  - packages/execution/engine/src/assignment/write_scope.rs
  - src/native/door.mjs
  - test/git/native-load.test.mjs
  - packages/git/rust/src/incidents.rs
  - packages/git/rust/tests/incidents.rs
  - test/rust-host/closing-block.test.mjs
  - plans/backlog/p-5dp7ira76a-*.md
  - test/helpers/config-fixture.mjs
lead: head:lead-forgent-261205-0611-stabil-be5d3
host: fg-server2-jdp2bv
---

# Stabilize the land door, the release gate and two reads

The supervisor relayed the owner's order of 2026-12-05 06:10 ("gom các dòng ổn định mới vào một plan nhỏ luôn"): one more
small stabilization plan, run after `261204-2320`, holding the new unplanned stability rows. P1: p-v5ee3ud76g (the land
door's footprint check skips `.fgos/` paths), p-q3vwjxfg6o (doc-tests fail E0463 in the shared gate build directory),
p-ynyv25kr3d (the release gate's fgctl download test does a real network download). P2: p-ah335xpqcj
(`activated_host_bin` ignores the launcher's digest rule), p-q5zrq4pisc (operation choice reads stored results with no
cap). Not p-ldv3buicjb (work-item restructuring, waits for the next-plans discussion). p-fkx5mdmt42 is a duplicate of p-vnqtytfaes (plan `261204-2320` phase 6) and is dropped as such on
its own, not by this plan. After this plan the work stops for the owner's next-plans discussion.

**Amended 2026-12-05 06:2x** with the owner's second order (06:1x, "đồng ý, mở 3 dòng và đưa vào plan nhỏ"): Miu's three
new P1 rows. p-gujymqbnry (a reply to a supervisor wake bounces `unknown-name` because the wake session ended): phase 7.
p-ytkdj7qfho (a confined head cannot read why a land, release or gate is stuck): phase 8. p-5bqyx2ukp7 (stale component
views block release checks until lead:SUPERVISOR renders by hand): phase 9. Phases 8 and 9 each change something
protected (a new read row in the head permission table; `land.regenerate` or a supervisor grant), so each waits on one
owner question, q-4u4ew5k73z and q-vzneisaq66, and the plan stays `draft` until both are answered; every other phase is
`ready`.

**Amended 2026-12-05 09:5x** with the owner's answers relayed by the supervisor (09:51): q-4u4ew5k73z A (lead and supervisor;
whether the secretary persona joins the row is a separate owner question, and the planner widens phase 8 only on its
answer); q-vzneisaq66 A (each model land renders its views through `land.regenerate`); and
p-ym7iigm6yp A (the supervisor's socket forwards `fgos land --catch-up`, supervisor only, under the merge slot), added
as phase 10 and recorded as q-t7z2kp3z5b. p-ytkdj7qfho, p-5bqyx2ukp7 and p-ym7iigm6yp are now in `source`.

**Amended 2026-12-05 13:5x** at lead:SUPERVISOR's relay of the owner's ask (13:11): Miu's P1 row p-xfesr7xwgr (a
confined shaper cannot commit in its own discussion worktree; round 3 of ds-mjoeii6rtx waited about 3 h for a hand
commit, `5d3ad62405`) joins the other head-rights rows as phase 11. The `fgos session save` door already exists; the
phase proves first whether the door fails in the sandbox or the coding shaping skill sends shapers to raw git, then
fixes that one cause. No new grant: a fix that needs one stops and asks.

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
6. **A reply to a supervisor wake reaches the supervisor role's mailbox** and the next live supervisor reads it
   (p-gujymqbnry).
7. **A lead or the supervisor can read why a land, release or gate is stuck,** read-only (p-ytkdj7qfho,
   q-4u4ew5k73z A).
8. **Stale component views no longer block a release check:** a model land renders its views (p-5bqyx2ukp7, q-vzneisaq66 A).
9. **The supervisor runs `fgos land --catch-up` through its socket,** supervisor only, under the merge slot
   (p-ym7iigm6yp, q-t7z2kp3z5b).
10. **A confined shaper saves each round and lands its discussion through its own door,** with no hand step
   (p-xfesr7xwgr).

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
6. [core] A mailbox test shows a reply sent after the asking supervisor session ended delivered to the role's mailbox
   and read by a later session, and a never-known name still refused `unknown-name`; the mailbox crates' tests pass.
7. [core] A test shows the read through the socket returning the ticket record, journal entry, log tail and live PIDs
   for the lead and supervisor personas and changing nothing, and another persona refused
   `read-not-granted`.
8. [core] `packages/supervision/rust/tests/land.rs` shows a model change landing with its rendered views in the same
   commit. [debt-ok] part:
   `fgos authority render --check` clean after the next model land, in the closing report.
9. [core] Through the socket the supervisor's `land --catch-up` runs under the merge slot and another persona's is
   refused; the supervisor skill names it as a verb it runs.
10. [core] The owning proof of `session save` (`apps/fgos/src/wiring/session_write_publish.rs`) shows a confined
   shaper's round in a discussion worktree committed by `session save` and the branch landed with no other step; the
   phase-11 report names the proved cause with its refusal text.
11. [core] Each `source` row is set `done` with its commit; `npm test` and `cargo test --workspace` are green on the
   merged tree (`fgos release check --worktree <integration worktree>`).

## Non-goals

- p-ldv3buicjb.
- Any change to a `protectedConfigPaths` key (`release`, `land`, `runner.executors`, confinement) or a grant, beyond the
  two the owner answers (q-4u4ew5k73z, q-vzneisaq66).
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
| Reply to an ended head session reaches its role | agent-mailbox | survivor: the mailbox's name rules; nothing new |
| Stuck-ticket read for heads | git, session-host | survivor: an existing read door (tickets or `git status`) and the permission table; added: one read row |
| Model views rendered with their land | component-authority, supervision | survivor: `land.regenerate`; added: one entry |
| Supervisor catch-up through the socket | session-host, supervision | survivor: the host's `land::catch_up` under the merge slot; added: one permission row |
| Shaper round commit and discussion land | session-host, run-supervisor | survivor: `session save` and `land` through the socket; retired: the coding shaping skill's doorless "commit" wording, if that is the cause |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [A footprint-listed .fgos file lands through the normal land door](phase-01-land-footprint-sees-listed-store-paths.md) | - | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, packages/git/rust/src/scoped_commit.rs, packages/git/rust/tests/scoped_commit_sync.rs | 1 | done |
| 2 | [A stale shared gate build directory cannot turn doc-tests red](phase-02-doc-tests-not-red-from-shared-target.md) | 1 | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs | 2 | done |
| 3 | [The fgctl download-sources test never waits on a remote download](phase-03-download-test-offline.md) | - | test/rust-host/fgctl-init-fixture.mjs, test/rust-host/fgctl-init-download-sources.test.mjs | 1 | done |
| 4 | [The activated host binary is resolved by the launcher's rule](phase-04-activated-host-bin-launcher-rule.md) | - | packages/host-runtime/rust/src/activation.rs, packages/host-runtime/rust/tests/activation.rs, packages/distribution/rust/src/timer.rs, `apps/fgos/src/wiring/doctor/identity.rs`, `packages/run-supervisor/rust/tests/head_request.rs` | 1 | done |
| 5 | [Operation choice reads stored run results through a byte cap](phase-05-operation-choice-bounded-reads.md) | - | src/runner/operation-choice.mjs, test/runner/operation-choice.test.mjs | 1 | done |
| 6 | [Integrate, gate, close the rows](phase-06-integrate-and-gate.md) | 1, 2, 3, 4, 5, 7, 8, 9, 10, 11 | plans/261205-0611-stabilize-land-door-gate-and-reads/reports/**, changelog.d/**, plans/backlog/p-v5ee3ud76g-*.md, plans/backlog/p-q3vwjxfg6o-*.md, plans/backlog/p-ynyv25kr3d-*.md, plans/backlog/p-ah335xpqcj-*.md, plans/backlog/p-q5zrq4pisc-*.md, plans/backlog/p-gujymqbnry-*.md, plans/backlog/p-ytkdj7qfho-*.md, plans/backlog/p-5bqyx2ukp7-*.md, plans/backlog/p-ym7iigm6yp-*.md, plans/backlog/p-xfesr7xwgr-*.md, `packages/git/rust/src/incidents.rs`, `packages/git/rust/tests/incidents.rs`, `test/rust-host/closing-block.test.mjs`, `plans/backlog/p-5dp7ira76a-*.md`, `test/helpers/config-fixture.mjs` | 7 | done |
| 7 | [A reply to a supervisor wake reaches the supervisor role](phase-07-wake-replies-reach-the-role.md) | - | packages/mailbox/rust/**, `apps/fgos/src/wiring/mailbox_verbs.rs`, `apps/fgos/src/wiring/mailbox_identity.rs`, `docs/platform/agent-mailbox/spec.md`, `apps/fgos/tests/mailbox_routes.rs`, `packages/mailbox/contracts/frame.v1.txt` | 1 | done |
| 8 | [A confined head can read why a land, release or gate is stuck](phase-08-heads-read-a-stuck-land.md) | 2 | packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, apps/fgos/src/routing.rs, apps/fgos/src/wiring/git_incidents.rs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs | 3 | done |
| 9 | [Stale component views no longer block a release check](phase-09-model-views-never-stale-at-release.md) | 1, 8 | .fgos/config.yaml, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, packages/supervision/rust/tests/land.rs, `src/session-host/head-request.mjs`, `test/session-host/head-request.test.mjs`, `packages/execution/node-addon/src/git/write_scope.rs`, `packages/execution/node-addon/src/lib.rs`, `packages/execution/engine/src/assignment/write_scope.rs`, `src/native/door.mjs`, `test/git/native-load.test.mjs` | 4 | done |
| 10 | [The supervisor runs fgos land --catch-up through its socket](phase-10-supervisor-catch-up-through-socket.md) | 8, 9 | packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, apps/fgos/src/routing.rs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, core/skills/fgos-supervisor/SKILL.md, .agents/skills/fgos-supervisor/SKILL.md, plugins/fgOS/skills/fgos-supervisor/SKILL.md, `src/cli/command-registry.mjs` | 5 | done |
| 11 | [A confined shaper saves each round and lands its discussion through its own door](phase-11-confined-shaper-saves-and-lands-through-its-door.md) | 10 | apps/fgos/src/wiring/session_write_publish.rs, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs, bin/fgos.mjs, domains/coding/skills/fgos-coding-shaping/SKILL.md, .agents/skills/fgos-coding-shaping/SKILL.md, plugins/fgOS/skills/fgos-coding-shaping/SKILL.md | 6 | done |

Phases 1, 3, 4, 5 and 7 share no file and may run at once; phase 2 follows phase 1 (both may write the land door);
phase 8 follows phase 2 (`head_request.rs`); phase 9 follows phase 1 (its `.fgos/config.yaml` edit lands only once
the footprint check sees listed `.fgos/` files) and phase 8 (the permission table); phase 10 follows phases 8 and 9 (the permission table, `routing.rs`,
`head_request.rs`); phase 11 follows phase 10 (`head_request.rs`). Capabilities: phases 1-5 and 7-11 `code:implement`,
phase 6 `code:test`.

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

| item | question |
|---|---|
| A new read row for the lead and supervisor personas for the stuck-ticket read (phase 8) | q-4u4ew5k73z |
| One `land.regenerate` entry running `fgos authority render` on model lands (phase 9) | q-vzneisaq66 |
| One forwarded `land --catch-up` row for the supervisor persona (phase 10) | q-t7z2kp3z5b |

Phase 2 still stops and asks at run time if its fix needs the `release` recipe; phase 11 stops and asks if its fix
needs a new grant or a sandbox write to a git dir.

### Split

Split by file into parallel phases with one integration phase; no staged releases, because each fix is local to its
door and reverts with one revert of its landed commit.

## Owner questions

q-4u4ew5k73z (phase 8), q-vzneisaq66 (phase 9) and q-t7z2kp3z5b (phase 10), answered by the owner in the supervisor's
chat 2026-12-05 09:51 and recorded in the question store by the secretary.
Phase 2 may produce one at run time (the `release` recipe).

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
