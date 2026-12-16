---
contract: plan-v1
title: "A land never drops a branch's hand-written edits: a conflict is settled by regeneration only when both sides regenerate to the same bytes"
status: running
priority: P0
blockedBy: []
footprint:
  - plans/261216-1419-land-never-drops-conflicting-rust-edits/**
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/land.rs
  - packages/git/contracts/mutation-census.v1.json
  - docs/platform/supervision/spec.md
  - domains/coding/AGENTS.md
  - domains/coding/task-specs/implement-item.md
  - changelog.d/261216-1419-land-never-drops-conflicting-edits.md
lead: head:lead-forgent-261216-1419-land-n-f0961
host: fg-server2-jdp2bv
base: 1a6b851bdbfae8e5be3da596b8932485e04d60fb
source:
  - p-2sckfs43kh
created: 2026-12-16
---

# A land never drops a branch's hand-written edits

Backlog row: p-2sckfs43kh. The owner approved a full plan for it, including the audit of past lands.

## Facts checked on 2026-12-16

**Cause.** `branch_attempt` (`packages/supervision/rust/src/land.rs:2922-2943`) treats a conflicted path as settled when
it matches `land.regenerate.files`. It takes the target's bytes for that path and trusts the regeneration to rebuild the
rest. That holds only for a file the generator writes whole. The list does not say which files those are, and the code
does not check. The branch's edits are lost in three cases:

| Case | Example | Why the edits vanish |
|---|---|---|
| A formatter rewrites the file in place | `apps/**/*.rs`, `packages/**/*.rs`, `test/**/*.rs` | `cargo fmt` formats main's copy; nothing brings the branch's lines back |
| Only a block of the file is generated | `AGENTS.md`, `docs/platform/governance.md`, `docs/platform/observe/spec.md` and the other view files | the block is rebuilt; hand-written prose around it stays main's |
| The regeneration does not run | a conflicted path outside `land.regenerate.when`, such as a change to `AGENTS.md` alone | main's copy stands untouched (`land.rs:3189-3196`) |

**It has already happened once, and luck stopped it.** On 2026-12-16 land `c-696745` took main's copy of `land.rs` over a
branch's conflicting edit. It was refused only because the mixed tree did not compile, under the code
`land-regenerate-failed`, which says nothing about a conflict (friction class `land-conflict-settled-by-regenerate-list`).

The row names the first case. The other two lose edits through the same lines, so this plan closes all three.

**Why the Rust globs are in the list.** Owner decision 2026-12-08 (Q2 option A, commit `fa6cd47522`): the land formats
Rust, so a branch that is only unformatted still lands. This plan keeps that behaviour and the config as they are.

**The same mistake is written down as advice.** `domains/coding/AGENTS.md`, "Land-ready close step" 1, tells a lead to
take the target's copy for any file in the list and never hand-merge it.
`domains/coding/task-specs/implement-item.md` tells a worker never to hand-edit a file in the list. Read literally, both
cover every Rust file.

**Audit of past merges.** 274 two-parent merges reachable from main since 2026-12-08, 149 of them made on main itself:

- No land on main dropped a Rust edit or an edit to a partly generated file.
- Two merges made on a branch kept one side of a conflicted Rust file and lost the other side's lines. Both lost fixes
  have a replacement on main, so nothing needs restoring.
- Ten more files were merged by hand on a branch and miss a few added lines. Phase 2 reviews them.

Details, method and limits: [reports/planner-261216-1419-dropped-edit-audit.md](reports/planner-261216-1419-dropped-edit-audit.md).

**Prior art.** Settling generated conflicts came with the land door (PS-4 in the supervision spec). Two places already
know that a `**/*.rs` glob names hand-written sources (`fast_lane_not_small` in `portfolio.rs`, `checkFastLane` in
`scripts/plan-contract-check.mjs`). They answer a different question, the size of a fast-lane plan, and stay.

## Approach

When a conflicted path matches the list, the land runs the regeneration twice in the same candidate: once with the
target's copies of the conflicted files, as today, and once with the branch's copies. The same result both times proves
that the generator alone decides those files, so the choice of side lost nothing and the land goes on. A different
result proves that something hand-written depends on the side, so the land refuses `land-conflict-aborted` and names the
files. It refuses the same way when either run fails, because a tree that mixes the two sides may not build.

A land with no such conflict runs the regeneration once, as now.

Alternatives weighed:

| Option | Why not |
|---|---|
| Refuse every conflict | Generated files such as the mutation census conflict often; each would cost a lead a merge and a full rerun |
| Treat `**/*.rs` as hand-written | Misses the other two cases, and hardcodes Rust into a door other projects configure for their own formatters |
| A new config key that separates generated from formatted files | An installed release whose schema forbids unknown keys would refuse the config, so it needs a release before the config change; a wrong declaration would still lose edits silently |

The cost is one more regeneration, only for a land that has a conflict in a listed file. Its duration was not measured
here; phase 1 records it.

**Overlap with the draft plan `261215-1220-land-trunk-transaction-only`.** It would remove regeneration from the land
and refuse every conflict. If it lands later it deletes this code and keeps the guarantee. This P0 does not wait for it.

## Outcome

A branch whose hand-written edit conflicts with main is refused and the refusal names the file. No land takes main's
copy of a file unless the generator rebuilds that file identically from either side. A conflict in a fully generated
file still settles itself, and a branch that is only unformatted still lands.

## Acceptance criteria

1. [core] A conflicting edit to a file that the regeneration only reformats refuses `land-conflict-aborted`, the detail
   names the file, and the remote tip does not move. The test in `packages/supervision/rust/tests/land.rs` fails on the
   base commit, where the land succeeds.
2. [core] The same holds for a conflict in the hand-written part of a partly generated file, and for a listed file when
   `when` keeps the regeneration from running. Both tests are in the same file and fail on the base commit.
3. [core] A conflict in a fully generated file still lands regenerated:
   `a_conflicting_census_lands_regenerated` and
   `two_branches_that_change_a_file_under_a_declared_glob_land_one_after_the_other_the_second_regenerated` pass
   unchanged.
4. [core] A conflict whose two sides differ only in formatting lands, proved by a test in the same file.
5. [core] `domains/coding/AGENTS.md` and `domains/coding/task-specs/implement-item.md` limit "take the target's copy" and
   "never hand-edit" to generated content, and say that a conflict in hand-written content, Rust included, is merged by
   hand. Read both files.
6. [core] `cargo test -p fgos-supervision` passes and `fgos release check --worktree <path>` shows no new red against
   the branch point.
7. [core] The audit is run again up to the commit that lands the fix, every dropped edit has a disposition (replaced by
   a named commit, or a backlog row to restore it), and the findings are mailed to the secretary.
8. [core][live-proof: supervisor] On the first activated release that carries the fix, the audit run from the closing
   report's last commit to the activation shows no dropped edit on main.

## Non-goals

- Changing `land.regenerate` in `.fgos/config.yaml`, or the config schema.
- Merging conflicting hand-written edits automatically. The land refuses and the lead merges.
- Stopping a person or agent from choosing one side when merging main into a branch. The doctrine is corrected and the
  audit looks for past cases; no new guard is added.
- Auditing branches that never reached main.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| the check that a conflicted listed file regenerates to the same bytes from either side | `supervision` | extends the land door's existing settlement of generated conflicts in `packages/supervision/rust/src/land.rs`; reuses its `regenerate` function and the refusal code `land-conflict-aborted` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Refuse a conflict the regeneration cannot settle](phase-01-refuse-unsettled-conflicts.md) | - | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, packages/git/contracts/mutation-census.v1.json, docs/platform/supervision/spec.md, domains/coding/AGENTS.md, domains/coding/task-specs/implement-item.md, changelog.d/261216-1419-land-never-drops-conflicting-edits.md | 1 | running |
| 2 | [Finish the audit and close](phase-02-finish-audit-and-close.md) | 1 | plans/261216-1419-land-never-drops-conflicting-rust-edits/reports/** | 2 | draft |

Phase 2 is also the integration phase: there is one code branch, so nothing has to be merged across phases.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the branch | fgos land <branch> --test test/state/domain-registry.test.mjs | lead |
| report the audit | fgos mailbox send --to head:secretary-miu "<summary and report path>" | lead |
| land the closing report | fgos land --paths "plans/261216-1419-land-never-drops-conflicting-rust-edits/**" --message "<message>" | lead |

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

One code land, because the check, its tests and the corrected advice are one behaviour and a single revert undoes them;
the audit closes separately because its range ends at that land.

## Owner questions

None.

## Risks and rollback

- **Lands stay exposed until a release carries the fix.** Merging does not change plain `fgos`. Until then a lead merges
  main into the branch by hand before landing; criterion 8 checks the gap.
- **The fix's own land runs on the old door.** `land.rs` changes often. The lead merges main into the branch first and
  confirms with `git merge-tree` that no path conflicts before calling `fgos land`.
- **A generator whose output varies between runs** would turn a settled conflict into a refusal. That is the safe
  direction, and such a generator already breaks the land's gates.
- **More refusals for leads.** Conflicts that used to vanish now stop the land. That is the purpose.
- **Rollback.** `git revert -m 1` of the land commit. No stored data changes shape.
