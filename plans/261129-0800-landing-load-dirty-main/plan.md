---
contract: plan-v1
title: "Lands settle their own leftovers, catch-up refuses before main moves, and the main checkout needs no local edit"
status: running
priority: P1
blockedBy: []
base: ac4141cd9b2577affb6f9d5bef16646a0fca6dba
footprint:
  - plans/261129-0800-landing-load-dirty-main/**
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/land.rs
  - packages/git/rust/src/land.rs
  - packages/git/rust/src/scoped_commit.rs
  - packages/git/rust/src/publication.rs
  - packages/git/rust/src/incidents.rs
  - packages/git/rust/src/recovery.rs
  - packages/git/rust/tests/land_crash_matrix.rs
  - packages/git/rust/tests/land_push_catch_up.rs
  - packages/git/rust/tests/incidents.rs
  - apps/fgos/src/wiring/supervision.rs
  - packages/distribution/rust/src/init.rs
  - packages/distribution/rust/tests/pin_drift.rs
  - apps/fgctl/src/help.rs
  - apps/fgctl/tests/cli_surface.rs
  - scripts/test-select-mutate.mjs
  - test/scripts/test-select-mutate.test.mjs
  - docs/platform/git/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/packaging-distribution/spec.md
  - changelog.d/261129-0800-land-unknown-push-settles.md
  - changelog.d/261129-0800-catch-up-refuses-tracked-fgos-edit.md
  - changelog.d/261129-0800-catch-up-settles-dead-writer-land.md
  - changelog.d/261129-0800-land-frees-retained-candidates.md
  - changelog.d/261129-0800-upgrade-from-local-keeps-pin.md
  - apps/fgctl/tests/git_wal_activation_gate.rs
source:
  - plans/discussions/ds-ikrebviq4h-landing-load-dirty-main/DISCUSSION.md
  - p-oq4hnkqyai
  - p-l54vuzupa5
created: 2026-11-29
lead: head:lead-forgent-261129-0800-landin-73b87
host: fg-server2-jdp2bv
---

# Lands settle their own leftovers; the main checkout needs no local edit

Written from the settled discussion `ds-ikrebviq4h` (D1-D6, §6, §7, hand-off block). Every choice cites the decision
it honors; none is reopened. The discussion's line references were checked against `base`: between the
discussion's scout commit `44f472f352` and `base`, the land, git and distribution sources are unchanged; only
`apps/fgos/src/wiring/supervision.rs` (the watcher's batch raise, +34 lines) and
`packages/git/contracts/mutation-census.v1.json` moved, so wiring line numbers are approximate.

F18 (why `.fgos/runtime/git-candidates` holds 15 chains) is already answered, from an unconfined read of
`fgos git status --json` taken while writing this plan: [reports/f18-retained-land-chains.md](reports/f18-retained-land-chains.md).
All 15 are **undelivered** attempts whose chain is finished and whose candidate was kept; each branch landed later
through another attempt; every numeric writer is dead. D3's mechanism (free finished chains of own or proven-dead
writers on the normal path) covers that class as written, so criterion 3's fixture includes a kept abandoned
attempt as well as a deferred delivered one. This grounds D3; it does not change it.

## Outcome

A land no longer stalls on what an earlier land left behind, and no host session steps in. A push whose outcome is
unknown is settled by one read of the remote target ref: delivered if the remote holds the candidate, rolled back if
not; only an unreachable remote still needs `fgos git recover` (D1). Catch-up settles a pending Land chain of a writer
Identity proves dead and goes on; a live writer's chain still refuses (D2). After its own land, the door frees the
finished chains earlier lands left (own writer or proven dead), best-effort, so `git-candidates` stops growing (D3).
Catch-up refuses a locally edited tracked `.fgos/` file the move changes before main's ref moves, never after (D4).
`fgctl upgrade --from <local build>` records the release in activation and leaves the tracked pin alone (D5). The
mutation test helper keeps one checkout outside every worktree's cargo target (D6).

## Acceptance criteria

1. [core] A branch land and a paths land whose push answers unknown each settle as delivered when the remote holds the
   candidate, and roll back (branch: abandon and settle; paths: `undo_commit`) when it does not; only an unreachable
   remote leaves `fgos git recover`. Verify: `cargo test -p fgos-supervision --test land` and
   `cargo test -p fgos-git --test land_crash_matrix` (D1, phase 1).
2. [core] Catch-up, holding the merge slot, settles a pending Land chain whose writer Identity proves dead and then
   lands; a live writer's pending chain still refuses with its code. Verify: `cargo test -p fgos-git --test incidents
   --test land_push_catch_up` and `cargo test -p fgos-supervision --test land` (D2, phase 2).
3. [core] The cause of the 15 retained chains is classified ([reports/f18-retained-land-chains.md](reports/f18-retained-land-chains.md), done
   while planning; phase 3 step 1 adds the journal cause per chain). A finished land chain whose candidate was kept
   (a delivered land whose free was deferred, and an abandoned attempt whose release was deferred) is freed by the
   next land on its normal path, for its own writer or a writer proven dead; a fixture shows the retained count back
   to zero after the next land, and a failed free never fails that land. Verify:
   `cargo test -p fgos-supervision --test land` (D3, phase 3).
4. [core] A locally edited tracked `.fgos/` file (`.fgos/config.yaml`) that incoming commits change refuses
   `main-checkout-dirty-overlap` with main's ref unmoved; untracked store bytes under `.fgos/` still never refuse. The
   owning test reproduces F11 (`checkout-recovery-required` after the ref moved) before the fix. Verify:
   `cargo test -p fgos-git --test land_push_catch_up` (D4, phase 4).
5. [core] `fgctl upgrade --from <local build>` leaves `.fgos/distribution.json` byte-identical and records the local
   release in activation, as `--override-pin` does; an upgrade without `--from` still writes the pin;
   `docs/platform/packaging-distribution/spec.md` (the "pin records the tag" item, ~line 755) says so in the same
   change. Verify: `cargo test -p fgos-distribution` and `cargo test -p fgctl --test cli_surface` (D5, phase 5).
6. [debt-ok] After two full runs from two worktrees there is one mutation checkout, outside every worktree's cargo
   target (or none, removed at run end). Verify: `node --test test/scripts/test-select-mutate.test.mjs` (D6, phase 6).

## Non-goals

From the discussion, unchanged: commit volume on main (plan 261128-0105, rule writes-to-main); untracked files in
the main checkout (they never refuse, F9); reaping cargo targets outside worktrees (p-ces4w7vbsi); build-once land
gates (ds-e6j4mqobei); the machine-specific `statusLine` path in tracked `.claude/settings.json`; squash lands
keeping their worktree. Also: no new verb, door or doctor row or repair (L10, RUL104, install-setup-doctor gate); no
re-push to learn a push outcome (git spec "no blind re-effect"); no change to how a live writer's chain is treated.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The land door settles an unknown push outcome by one read of the remote target ref (delivered / rolled back / unsettled) | supervision | Changed behaviour of the existing land door; the remote read reuses the `ls-remote` call the git component already makes (`packages/git/rust/src/publication.rs:1518`, `:1716`). survivor: the land door's `unsettled()` path, kept for an unreachable remote only. |
| Catch-up settles a dead writer's pending Land chain | git | Reuse of `recover`'s dead-writer settle (`packages/git/rust/src/incidents.rs:483-627`) and Identity's `session_proven_dead` (row `identity`); nothing is added to identity. survivor: `recover_git_operations` settle; catch-up calls it, no second copy. |
| The next land frees finished retained chains of own or proven-dead writers | git | Reuse of `free_retained_land` (`incidents.rs:568`). survivor: `free_retained_land`; retired: nothing (the best-effort `let _ = acknowledge_land` in `release_delivered` stays as the own-candidate free). |
| The catch-up dirty gate checks tracked `.fgos/` paths the move changes | git | Narrowing of the `is_store_path` skip in `packages/git/rust/src/land.rs:340-375` to untracked store bytes; no new code path. |
| `fgctl upgrade --from <local build>` records the release in activation and leaves the pin | packaging-distribution | Reuse of the `--override-pin` activation record (`packages/distribution/rust/src/init.rs:980-1060`, spec ~755). |

Rows returned by `fgos authority locate` on 2026-11-29 for "supervision land door" (`supervision`), "git land
catch-up" (`git`), "distribution pin activation" (`packaging-distribution`) and "catch-up settles a pending land chain
whose writer is proven dead" (`identity`). Nothing is declared. Phase 6 changes one path constant in a repository
test script (`scripts/test-select-mutate.mjs`) and adds no decision, module, verb or contract, so it has no row.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Unknown push outcome settles by reading the remote](phase-01-unknown-push-settles.md) | - | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, packages/git/rust/src/publication.rs, packages/git/rust/tests/land_crash_matrix.rs, apps/fgos/src/wiring/supervision.rs, docs/platform/supervision/spec.md, changelog.d/261129-0800-land-unknown-push-settles.md | 1 | done |
| 4 | [Catch-up gate checks tracked `.fgos/` files](phase-04-gate-tracked-fgos.md) | - | packages/git/rust/src/land.rs, packages/git/rust/src/scoped_commit.rs, packages/git/rust/tests/land_push_catch_up.rs, docs/platform/git/spec.md, changelog.d/261129-0800-catch-up-refuses-tracked-fgos-edit.md | 1 | done |
| 5 | [Upgrade from a local build keeps the pin](phase-05-upgrade-local-keeps-pin.md) | - | packages/distribution/rust/src/init.rs, packages/distribution/rust/tests/pin_drift.rs, apps/fgctl/src/help.rs, apps/fgctl/tests/cli_surface.rs, docs/platform/packaging-distribution/spec.md, changelog.d/261129-0800-upgrade-from-local-keeps-pin.md | 1 | done |
| 6 | [One mutation checkout](phase-06-one-mutation-checkout.md) | - | scripts/test-select-mutate.mjs, test/scripts/test-select-mutate.test.mjs | 1 | done |
| 2 | [Catch-up settles a dead writer's pending Land](phase-02-dead-writer-pending-settled.md) | 1, 4 | packages/git/rust/src/land.rs, packages/git/rust/src/incidents.rs, packages/git/rust/tests/incidents.rs, packages/git/rust/tests/land_push_catch_up.rs, packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, apps/fgos/src/wiring/supervision.rs, docs/platform/git/spec.md, changelog.d/261129-0800-catch-up-settles-dead-writer-land.md | 2 | done |
| 3 | [Next land frees retained chains](phase-03-retained-frees-retried.md) | 2 | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, packages/git/rust/src/incidents.rs, packages/git/rust/src/land.rs, packages/git/rust/src/recovery.rs, apps/fgos/src/wiring/supervision.rs, docs/platform/git/spec.md, docs/platform/supervision/spec.md, changelog.d/261129-0800-land-frees-retained-candidates.md, plans/261129-0800-landing-load-dirty-main/reports/f18-retained-land-chains.md | 3 | done |
| 7 | [Integrate, gate and release](phase-07-integrate-release.md) | 1, 2, 3, 4, 5, 6 | plans/261129-0800-landing-load-dirty-main/reports/integration.md, `apps/fgctl/tests/git_wal_activation_gate.rs` | 4 | draft |

Phase ids follow the discussion's task order (§7); waves set the run order. The discussion forbids running the four
land items as parallel phases on `packages/git/rust/src/land.rs` and `packages/supervision/rust/src/land.rs`: phase 1
owns only the supervision file and phase 4 only the git file, so they share wave 1 with disjoint footprints; phases 2
and 3 touch both files and run alone, in waves 2 and 3. Phase 4 goes first among the git-land items because it turns a
half-moved main into a clean refusal, which every later phase's live lands benefit from. Phases 5 and 6 are disjoint
from everything and run in wave 1.

Generated hot file: `packages/git/contracts/mutation-census.v1.json` (file digests of every git-touching source)
changes whenever phases 1-4 change a git or supervision source. It is in `land.regenerate` (`.fgos/config.yaml:354`)
and rebuilt by the land door, so no phase lists or hand-edits it (design principle 7).

Contract check, by hand and by `node scripts/plan-contract-check.mjs --plan plans/261129-0800-landing-load-dirty-main`:
every phase sits in a later wave than its dependencies; wave 1's four footprints are pairwise disjoint (the only
shared directory, `packages/git/rust/`, holds different files in phases 1 and 4); waves 2-4 hold one phase each.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| full gate on the integrated tree (phase 7) | fgos release check --worktree <path> | lead |
| release and activate the landed change, so later lands run the new door (phase 7) | fgos release run | supervisor |

`fgos release check` answers `allow` for the lead and `fgos release run` for the supervisor
(`packages/session-host/contracts/head-permissions.v1.json`, rows `release check` and `release run`). Every other step
runs in unit sandboxes on fixture repositories (cargo and node tests); no phase touches the live store, the event
store, global config or the remote outside a land.

### Cleanup
Standing rule. In addition, the lead's closing report names two one-time edits of the main checkout that no door
runs, for the secretary to hand the owner as one item (they are housekeeping, not under any criterion):
move the `permissions.allow` block of `.claude/settings.json` into the ignored `.claude/settings.local.json`, then,
once phase 5's release is active, restore `.fgos/distribution.json` to main's version
(`git -C <main checkout> restore .claude/settings.json .fgos/distribution.json`). `fgos can-i main-checkout-reset
--sha HEAD` answers `ask` (no row), and that verb resets every dirty tracked file at once, so it would drop the
settings block before it is moved; no `fgos` verb writes `.claude/settings.local.json`, and adding one is a non-goal
(no new verb). Until the owner does it, nothing breaks: with phase 4, a dirty tracked file that incoming commits
change refuses cleanly before the ref moves, and neither file is in this plan's footprint.

### Beyond the rule
None.

### Split
Parallel where the files allow (wave 1: four disjoint phases), serial where they do not (phases 2 and 3 share both
land files), one integration phase, and one release at the end rather than staged releases: each change is internal to
its component, no store format changes, and the reverse path is a revert of the phase commits plus
`fgos release run --rollback`.

## Owner questions

None. The discussion's marks are the owner's (answer A); the two main-checkout housekeeping edits go to the closing
report (Cleanup) instead of a question, because no criterion waits on them.

## Risks and rollback

- **The remote read is wrong about delivery (phase 1).** A read that cannot decide (ref missing, network error)
  counts as unreachable and keeps today's `unsettled()` refusal, so a wrong guess can never publish or roll back.
  Delivered means the remote target ref equals or descends from the candidate, checked by object id, never by
  subject.
- **Catch-up settles a chain whose writer is alive (phase 2).** It uses only Identity's `session_proven_dead`, the
  proof `recover` already trusts; an unproven writer keeps today's refusal. A test owns the live-writer case.
- **A free fails the land (phase 3).** Every follow-on free is best-effort and its failure is logged, not returned;
  a test asserts the land succeeds while a free is refused.
- **The gate now refuses where it used to pass (phase 4).** Expected: a tracked `.fgos/` edit that the move changes
  used to pass and then break the checkout half-way; now it refuses first, naming the path. Untracked store bytes stay
  skipped, which a test keeps.
- **Pin semantics (phase 5).** A project `upgrade` without `--from` still writes the pin (test kept); only a local
  source stops writing it. `pin_drift` must read an activation recorded from a local build as intended, as it does
  for `--override-pin`; phase 5 checks that path.
- **Rollback.** `git revert` of the phase commits on main, then `fgos release run` (or `fgos release run --rollback`
  while the release step is in flight). No store data changes: journal entries, chain refs and activation records keep
  their formats.
