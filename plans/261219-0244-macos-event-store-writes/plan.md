---
contract: plan-v1
title: "The Event Store records on macOS, and the crates that need it run there"
status: running
priority: P2
blockedBy: []
footprint:
  - plans/261219-0244-macos-event-store-writes/**
  - packages/event-store/rust/**
  - packages/questions/rust/**
  - packages/execution/node-addon/src/event_store.rs
  - apps/fgos/src/wiring/doctor/event_store.rs
  - .github/workflows/event-store-macos.yml
  - .github/workflows/ci.yml
  - docs/platform/event-store/spec.md
  - docs/platform/packaging-distribution/spec.md
  - changelog.d/261219-0244-macos-event-store-writes.md
source:
  - p-zsy3fmbcpd
created: 2026-12-19
lead: head:lead-forgent-261219-0244-macos-d923f
host: fg-server2-jdp2bv
base: 36251d562305c5d6f70df8eae234a7f2edb5faa9
---

# The Event Store records on macOS, and the crates that need it run there

## Outcome

`fgos` on macOS records events. The Event Store, Work verbs and questions stop answering
`event-store-unsupported-platform` there. A macOS runner proves it: the Rust test
`recording_a_whole_tree_run_appends_one_score_event_to_the_projects_store_and_a_rise_leaves_the_run_green`
(`domains/coding/rust/tests/authority_check_verb.rs`) passes, the Event Store tests that were gated for lack of a Git
write or of the supported-platform switch run, and every crate the macOS leg of `ci.yml` left out for the Event Store
and that turns green there comes back into the leg.

**What this does not deliver.** The power-loss proof on a real Mac (spec section 22 item 10) stays unmeasured: a CI
runner cannot cut power. Doctor keeps reporting the APFS guarantee as unmeasured. Holder listing and the native lock
(plan 261219-0124-macos-holder-lock-driver), the spawn red of the `fgos` app and git crates (p-6vo5qjaaks), the Node
suite on macOS and Windows are not touched.

## Facts this plan rests on

| Fact | Evidence |
|---|---|
| The one switch is `lifecycle::platform_supported()` (`cfg!(target_os = "linux")`). It is asked by `append::append`, `lifecycle` maintain, the node addon, `fgos init`, `fgos events`, the invocation doors, doctor and the gateway. `fgos-questions` keeps a second copy, `platform()`, with its own `cfg!(target_os = "linux")`. | `rg platform_supported`; `packages/questions/rust/src/usecase.rs` |
| The crate source has no Linux-only primitive in the write path: no `/proc`, `renameat2`, `O_TMPFILE` or `fsync_range`. The one Linux call in the durable write, `sync_file_range`, is a writeback hint ahead of the `fsync` and is gated `cfg(target_os = "linux")`. The `fsync` is `File::sync_all`, which is `F_FULLFSYNC` on Apple systems. | `rg "/proc\|renameat2\|O_TMPFILE\|target_os" packages/event-store/rust/src packages/durable-file/rust/src`; plan 261217-2007-macos-git-wal-port read the Rust 1.99.0 source |
| The native macOS file identity, the append lock (`flock`, level `kernel`) and the Git journal already run on macOS. | closing report of plan 261217-2009-macos-event-store-native-file-identity; `git-wal-macos.yml` |
| About 20 files under `packages/event-store/rust/tests/` carry `#![cfg(target_os = "linux")]`, and `tests/all.rs` gates `reader_support` and `sync_support`; each says it needs a Git write or the switch. The macOS run lifts none of them yet. | closing report, "Named debt" |
| The refusal test `a_production_append_is_refused_where_the_store_does_not_run` is gated `not(linux)` and so needs a platform that stays unsupported once macOS is on (Windows). | `tests/registry_identity_layout.rs` |
| `cross-os-macos` in `ci.yml` excludes `fgos`, `fgos-questions`, `fgos-work-state`, `fgos-git`, `fgos-checkout`, `fgos-holder-lock`, `fgos-mailbox`, `fgos-execution-engine`, `fgos-run-supervisor`, `fgos-distribution`, `fgos-observe`, `fgos-workflow`, `fgos-coding` (main at bdd9965687). `fgos-git`, `fgos-holder-lock` and `fgos-workflow` (advance lock on the native lock) belong to the holder-lock plan; `fgos-coding` waits only for this plan's switch. | `.github/workflows/ci.yml` comment above `cargo test` |
| On macOS `fgos_holder_lock::validate_quiescent` answers `BorrowError::Unsupported`, and the Git publication, sync and land paths the seal tests reach call it; the append path uses `validate` only. So the Git-write tests phase 1 un-gates can be red on macOS on `borrow-unsupported` until plan 261219-0124-macos-holder-lock-driver lands; phase 2 names them, never re-gates them to hide it. | `packages/holder-lock/rust/src/port.rs` `validate_quiescent`; `rg -l validate_quiescent packages/git/rust/src` |
| **Not known yet:** which tests still fail on macOS once the switch is on, and why. Phases 2 and 3 read real runs and give each failure one cause; nothing is gated by guess. | none; phase 2 criterion |

Prior art: the store has been Linux only since it was written (owner decision 34, 2026-10-25); `git log -S'platform_supported'`
shows the switch has never had a second platform. The earlier plans on this row built the identity and the journal so this
switch could go on.

## Choices

| Choice | Chosen | Rejected, and why |
|---|---|---|
| How the switch turns on | `platform_supported()` is true on Linux and macOS; `fgos-questions` calls it instead of its own `cfg!` | Editing both: two switches drift (one door). A flag or env var: a test-only branch is forbidden. |
| Durability on macOS | the existing `File::sync_all` (`F_FULLFSYNC`) for files and directories; no new code unless a run shows a gap | A macOS fsync wrapper: it would copy what the standard library does. |
| Power-loss proof | stays unmeasured, stated in the spec and shown by doctor | Holding the switch until a Mac is cut off from power: it blocks the owner's goal of a green macOS CI (row ceiling set 2026-12-19). |
| Where macOS proof runs | extend `event-store-macos.yml` (push on touched paths, one more step per proof) | A new workflow file. |
| Which crates leave the exclusion list | only those whose whole test target is green on a real macOS run, one removal per proving run | Removing all nine and fixing red later: it would turn the advisory leg red for the list. |

## Acceptance criteria

1. [core] On macOS the test `recording_a_whole_tree_run_appends_one_score_event_to_the_projects_store_and_a_rise_leaves_the_run_green`
   passes in a step of `event-store-macos.yml` (`cargo test --locked -p fgos-coding --test authority_check_verb`).
2. [core] `lifecycle::platform_supported()` is true on Linux and macOS and false elsewhere, and is the only platform
   switch: `fgos-questions` has no `cfg!(target_os = ...)` of its own.
3. [core] A production append is still refused with `event-store-unsupported-platform` and leaves no `store.json` on a
   platform that stays unsupported (Windows): the existing refusal test runs under that gate.
4. [core] The Event Store tests that were gated for a Git write or the switch run on macOS, except those whose cause is
   named in the closing report with the run line that shows it. No gate is left on a test only to hide a macOS defect.
5. [core] Linux is unchanged: `cargo test -p fgos-event-store -p fgos-questions` passes.
6. [core] Each crate removed from the exclusion list in `ci.yml` has a green macOS run of its own test target, linked in
   the closing report; the comment above the step and the packaging spec list state what stays out and why.
7. [core] `docs/platform/event-store/spec.md` states that writes run on macOS, that the seal crash matrix runs there and
   that the APFS power-loss proof is unmeasured; the packaging spec copy of the list agrees with `ci.yml`.
8. [debt-ok] Every excluded crate returns to the macOS leg. A crate that stays red for a cause outside this plan
   (holder borrow, spawn, Git holder listing) keeps its name with that cause written in the comment; the remainder goes
   to the row that owns it.
9. [debt-ok] The APFS power-loss proof on a real Mac.

## Non-goals

- Holder listing, native lock, `fgos-git`, `fgos-holder-lock`, `fgos-process` listing (plan 261219-0124-macos-holder-lock-driver).
- Spawn red of the `fgos` app and git crates (p-6vo5qjaaks), the Node suite on macOS, Windows.
- A new durability mechanism for macOS.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| macOS in the Event Store platform switch | event-store | edits `lifecycle::platform_supported`; adds no switch |
| questions use the store's switch | questions | removes its copy; reuses the store door |
| macOS proof steps | event-store | extend the existing workflow; ship nothing |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Turn the switch on for macOS and prove the first write](phase-01-switch-on-and-first-write.md) | - | packages/event-store/rust/**, packages/questions/rust/**, packages/execution/node-addon/src/event_store.rs, apps/fgos/src/wiring/doctor/event_store.rs, .github/workflows/event-store-macos.yml, docs/platform/event-store/spec.md | 1 | parked |
| 2 | [Lift the in-crate gates](phase-02-lift-the-gates.md) | 1 | packages/event-store/rust/**, .github/workflows/event-store-macos.yml | 2 | ready |
| 3 | [Bring the crates back into the macOS leg and close](phase-03-crates-back-and-close.md) | 2 | .github/workflows/event-store-macos.yml, .github/workflows/ci.yml, packages/questions/rust/**, docs/platform/event-store/spec.md, docs/platform/packaging-distribution/spec.md, changelog.d/261219-0244-macos-event-store-writes.md, plans/261219-0244-macos-event-store-writes/reports | 3 | ready |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch | fgos land macos-event-store-writes/plan | lead |
| land the closing report | fgos land --paths "plans/261219-0244-macos-event-store-writes/**" --message "<message>" | lead |

The macOS runs start by themselves when the plan branch is pushed (paths of the workflow), or by `gh workflow run
event-store-macos.yml --ref <branch>`; a lead without GitHub access asks the supervisor with `fgos supervisor raise --kind
coordination-help`, as phase 3 of the earlier macOS plans did.

### Cleanup

Standing rule.

### Beyond the rule

None. Turning the switch on is inside the owner's goal recorded on the row (2026-12-19, "resolve every macOS problem so
CI builds"); the open power-loss measurement is named debt, not a silent removal.

### Split

Three phases on one branch and one land: each needs the macOS run of the one before. Nothing outside the branch changes
before the land, so one revert undoes it; no store exists on macOS in production, so no state migrates.

## Owner questions

None blocking. Unresolved for the lead's report: whether the owner wants the APFS power-loss measurement before a
release candidate (it is debt 9 here).

## Risks and rollback

- **No Mac here.** Every macOS finding comes from a CI run; phases 2 and 3 may need several pushes.
- **Overlap with plan 261219-0124-macos-holder-lock-driver.** Both edit the crate list in `ci.yml` and its copy in the
  packaging spec. That plan also edits `packages/durable-file/rust/src/lib.rs`, which this plan does not touch. We do not
  touch `holder-lock`, `fgos-git` or the `fgos-process` listing, and never remove `fgos-git` or `fgos-holder-lock`
  from the list. Whichever lands second merges the list by hand and keeps every removal.
- **Crates that borrow the holder lock** (`fgos-checkout`, `fgos-work-state`, run supervisor, and others) may stay red
  on `borrow-unsupported` until the other plan lands; they stay named, not gated.
- **Events written on macOS before a power-loss measurement** may be lost on a power cut. The spec says so.
- Rollback: revert the land commit; the switch returns to Linux only.
