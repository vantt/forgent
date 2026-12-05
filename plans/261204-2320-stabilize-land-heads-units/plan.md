---
contract: plan-v1
title: "Stabilize land, heads and units: a land leaves main clean, chosen gate tests use fresh release binaries, the contract check fits the head's reply limit, head question reads are fast, a failed session write restores its file, a resumed unit commits or names inherited edits, dead land candidates and the land target are reclaimed, macOS and Windows CI run without blocking, fgos-git is clippy clean, a renamed head closes its questions"
description: "The owner's order of 2026-12-04 23:2x relayed by the supervisor: after plans 261204-1134 and 261204-1306, one small stabilization plan holding exactly nine unplanned backlog rows, P1 then P2. Fix sites checked on main at cdb4229138 by two read-only scouts."
status: done
priority: P1
blockedBy: []
base: 06a1ce2ebb25c7ee4f454498a59cb31cf713c844
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/standing-orders.md
  - p-afcct2wcum
  - p-5l2evsjdew
  - p-6haw7lnd3t
  - p-j4tqea7c6h
  - p-vnqtytfaes
  - p-grigol6jzj
created: 2026-12-04
footprint:
  - plans/261204-2320-stabilize-land-heads-units/**
  - packages/git/rust/src/land.rs
  - packages/git/rust/tests/land.rs
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/land.rs
  - scripts/run-tests.mjs
  - test/scripts/run-tests.test.mjs
  - scripts/plan-contract-check.mjs
  - test/scripts/plan-contract-check.test.mjs
  - apps/fgos/src/wiring/questions.rs
  - apps/fgos/src/wiring/identity_log.rs
  - apps/fgos/tests/questions_verb.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/execution/engine/src/unit_run/run.rs
  - packages/execution/engine/src/settlement/pipeline.rs
  - packages/execution/engine/tests/unit_run.rs
  - packages/git/rust/src/incidents.rs
  - packages/git/rust/src/worktree.rs
  - packages/git/rust/tests/incidents.rs
  - packages/distribution/rust/src/targets.rs
  - packages/distribution/rust/tests/targets.rs
  - apps/fgos/src/wiring/worktree.rs
  - core/config-standard/cleanup.yaml
  - core/config-schema/cleanup.schema.yaml
  - .github/workflows/ci.yml
  - packages/git/rust/src/driver.rs
  - packages/git/rust/src/publication.rs
  - packages/questions/rust/src/usecase.rs
  - packages/questions/rust/tests/store_usecases.rs
  - apps/fgos/src/wiring/supervision.rs
  - changelog.d/**
  - plans/backlog/p-afcct2wcum-*.md
  - plans/backlog/p-5l2evsjdew-*.md
  - plans/backlog/p-6haw7lnd3t-*.md
  - plans/backlog/p-owuhoifa2p-*.md
  - plans/backlog/p-j4tqea7c6h-*.md
  - plans/backlog/p-vnqtytfaes-*.md
  - plans/backlog/p-jiiyn2oteu-*.md
  - plans/backlog/p-grigol6jzj-*.md
  - plans/backlog/p-siwamt2owf-*.md
  - packages/execution/engine/tests/settlement.rs
  - packages/execution/contracts/settlement/settle.json
  - packages/config/contracts/fixtures/registry-defaults.v1.json
  - packages/config/contracts/fixtures/repo-differences.v1.json
lead: head:lead-forgent-261204-2320-stabil-6d61a
host: fg-server2-jdp2bv
---

# Stabilize land, heads and units

The supervisor relayed the owner's order of 2026-12-04 23:2x ("rồi làm theo những gì em liệt kê"): after plans
`261204-1134` and `261204-1306`, run one or two small stabilization plans holding exactly these unplanned rows, P1
first: p-afcct2wcum, p-5l2evsjdew, p-6haw7lnd3t, p-owuhoifa2p, p-j4tqea7c6h, p-vnqtytfaes, p-jiiyn2oteu; P2:
p-grigol6jzj, p-siwamt2owf. Not p-ym7iigm6yp (the owner still picks A or B). After this plan the work stops for the
owner's next-plans discussion. One plan, not two: the rows share no file between them that would serialise a second
plan, and one plan takes one slot of the two-plan cap.

What the scouts found that changes a row (each phase carries the evidence): p-afcct2wcum's likely cause is a failed
main-checkout `read-tree` that `publish_land` swallows; p-6haw7lnd3t's `--acked` half is fixed (`91bd1b2948`) and what is
left is the head's 60000-byte reply limit; p-j4tqea7c6h's wait is the host child folding the whole questions stream
(3.2 s CPU), not the socket; p-vnqtytfaes's incident ran on a release built before its fix `51da293ce3`, so what is left
is a missing test and a silent exclusion; p-owuhoifa2p's second code is `worktree-delivery-unproven`; p-siwamt2owf has
no rename record to resolve through.

## Outcome

1. **A land leaves the main checkout equal to the landed commit,** or says which paths it left and the verb that
   repairs them; a later land on the same paths is not refused for the earlier one (p-afcct2wcum).
2. **A land gate that names a release-tree test runs it on release binaries of the candidate tree** (p-5l2evsjdew).
3. **The plan contract check reads owner questions within a head's reply limit** (p-6haw7lnd3t).
4. **A head's `fgos questions` answers in under a second,** and a session write that cannot publish leaves no modified
   file (p-j4tqea7c6h).
5. **A unit over inherited edits commits them after a passing round or refuses by name** (p-vnqtytfaes).
6. **Dead land candidates are freed or named with the exact next verb, and the land target has a size budget**
   (p-owuhoifa2p).
7. **macOS and Windows CI legs run after Linux and block nothing** (p-jiiyn2oteu).
8. **fgos-git is clippy clean** (p-grigol6jzj).
9. **A renamed head can ack and cancel its questions,** or the owner gets the options (p-siwamt2owf).

## Acceptance criteria

1. [core] `packages/git/rust/tests/land.rs` shows a land over stat-only changes leaving index and files equal to the
   landed commit, and a failed `read-tree` reported; `packages/supervision/rust/tests/land.rs` shows a second land on
   the same paths not refused; both crates' tests pass; the phase report names the incidents' recorded checkout state.
2. [core] `test/scripts/run-tests.test.mjs` shows a chosen run naming a release-tree test building first and one naming
   none not building; it passes.
3. [core] `test/scripts/plan-contract-check.test.mjs` covers an acked question read through `questions show`; the
   check passes on plan `261204-1134` from a confined head while `q-bazhsottln` is acked.
4. [core] `apps/fgos/tests/questions_verb.rs` shows the incremental fold; the phase-4 report holds the measured split
   before and the times after; `time fgos questions` from a confined head is under 1 s at the recorded load.
5. [core] `packages/run-supervisor/rust/tests/head_request.rs` shows a `resource-recovery-required` refusal leaving an
   existing file byte-identical; it passes.
6. [core] `packages/execution/engine/tests/unit_run.rs` shows inherited plus own edits committed after a passing round,
   and inherited edits with no disposition refused by name; it passes.
7. [core] `packages/git/rust/tests/incidents.rs` covers the three refusal states (freed when delivered, kept and named
   when not) and `packages/distribution/rust/tests/targets.rs` covers the budget trim (idle trimmed, in use kept); the
   report lists the 19 candidates' states. [debt-ok] part: free disk stays above the floor the report states over a day
   of lands after activation, recorded in the closing report or named as the wait.
8. [core] `ci.yml` has the two legs needing the Linux jobs with `continue-on-error`; the first run's URL shows them
   after Linux and not deciding the result. [debt-ok] part: one backlog row per distinct leg failure, asked of the
   secretary.
9. [core] `cargo clippy -p fgos-git --all-targets --no-deps -- -D warnings` is clean. [debt-ok] part: the workspace
   step clean; crates still failing are named with rows.
10. [debt-ok] `packages/questions/rust/tests/store_usecases.rs` shows a renamed head acking and cancelling, or the
    phase-10 report holds the options for the owner (no record exists to resolve through).
11. [core] Each `source` row is set `done` with its commit; `npm test` and `cargo test --workspace` are green on the
    merged tree (`fgos release check --worktree <integration worktree>`).

## Non-goals

- p-ym7iigm6yp (catch-up through the socket): the owner picks A or B first.
- A new host flag, a larger reply limit, a new verb or a new store record (RUL104): phase 10 stops and asks instead.
- Making a macOS or Windows leg required; the rule for that is the owner's when a leg is green.
- Any change to a `protectedConfigPaths` key (`land`, `release`, `runner.executors`, confinement) or a grant.
- New Node files (`test/node-files-baseline.txt` only shrinks).

## Authority map

Phases 2, 3 and 8 change files outside `coverage.roots` (`scripts/`, `test/`, `.github/`) and add no contract: phase 2
reuses `ensureReleaseArtifacts`, phase 3 reads through the host's existing `questions show`, phase 8 adds two CI jobs.

| New thing | Model row | Note |
|---|---|---|
| Index refresh before the land's main-checkout `read-tree`; checkout state reported | git, supervision | survivors: `publish_land`, catch-up's refresh (shared, not copied), the land door's receipt; nothing new |
| Checkpointed questions fold | questions | survivor: `read_checkpointed` and the `receipt_fold` cache; retired: the full fold per read |
| Restore on every publish refusal | run-supervisor | survivor: `write_and_publish`'s restore; retired: the two-code allow list |
| Inherited edits named or committed | execution-core | survivors: `commit_round`, `preExistingDirt`; retired: the silent exclusion |
| Candidate reclaim per refusal state; land target budget | git, packaging-distribution | survivors: `free_retained_land_chains`, the targets door and its `in_use` check; added: one `cleanup` config key |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [A land leaves the main checkout equal to the landed commit](phase-01-land-leaves-main-clean.md) | - | packages/git/rust/src/land.rs, packages/git/rust/tests/land.rs, packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs | 1 | done |
| 2 | [A land gate's named release-tree tests run on fresh release binaries](phase-02-chosen-tests-fresh-release.md) | - | scripts/run-tests.mjs, test/scripts/run-tests.test.mjs | 1 | done |
| 3 | [The contract check reads owner questions within the reply limit](phase-03-contract-check-reads-within-limit.md) | - | scripts/plan-contract-check.mjs, test/scripts/plan-contract-check.test.mjs | 1 | done |
| 4 | [A head's fgos questions answers in under a second](phase-04-questions-read-fast.md) | - | apps/fgos/src/wiring/questions.rs, apps/fgos/src/wiring/identity_log.rs, apps/fgos/tests/questions_verb.rs | 1 | done |
| 5 | [A session write that cannot publish leaves no modified file](phase-05-session-write-restores.md) | - | packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/head_request.rs | 1 | done |
| 6 | [A resumed unit commits or names inherited edits](phase-06-resumed-unit-commits-inherited.md) | - | packages/execution/engine/src/unit_run/run.rs, packages/execution/engine/src/settlement/pipeline.rs, packages/execution/engine/tests/unit_run.rs, `packages/execution/engine/tests/settlement.rs`, `packages/execution/contracts/settlement/settle.json` | 1 | done |
| 7 | [Dead land candidates reclaimed or named; land target budget](phase-07-dead-candidates-and-land-target-budget.md) | 1 | packages/git/rust/src/incidents.rs, packages/git/rust/src/worktree.rs, packages/git/rust/tests/incidents.rs, packages/distribution/rust/src/targets.rs, packages/distribution/rust/tests/targets.rs, apps/fgos/src/wiring/worktree.rs, packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, core/config-standard/cleanup.yaml, core/config-schema/cleanup.schema.yaml, `packages/config/contracts/fixtures/registry-defaults.v1.json` | 2 | done |
| 8 | [macOS and Windows CI as a stage after Linux that blocks nothing](phase-08-ci-macos-windows-stage.md) | - | .github/workflows/ci.yml | 1 | done |
| 9 | [fgos-git is clippy clean](phase-09-git-clippy-clean.md) | - | packages/git/rust/src/driver.rs, packages/git/rust/src/publication.rs | 1 | done |
| 10 | [A renamed head acks and cancels its questions](phase-10-renamed-head-closes-its-questions.md) | - | packages/questions/rust/src/usecase.rs, packages/questions/rust/tests/store_usecases.rs, apps/fgos/src/wiring/supervision.rs | 1 | done |
| 11 | [Integrate, gate, close the rows](phase-11-integrate-and-gate.md) | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 | plans/261204-2320-stabilize-land-heads-units/reports/**, changelog.d/**, plans/backlog/p-afcct2wcum-*.md, plans/backlog/p-5l2evsjdew-*.md, plans/backlog/p-6haw7lnd3t-*.md, plans/backlog/p-owuhoifa2p-*.md, plans/backlog/p-j4tqea7c6h-*.md, plans/backlog/p-vnqtytfaes-*.md, plans/backlog/p-jiiyn2oteu-*.md, plans/backlog/p-grigol6jzj-*.md, plans/backlog/p-siwamt2owf-*.md, `packages/config/contracts/fixtures/repo-differences.v1.json` | 3 | done |

Phases 1-6 and 8-10 share no file. Phase 7 follows phase 1 (both write `packages/supervision/rust/src/land.rs`).
Capabilities: phases 1-10 `code:implement`, phase 11 `code:test`.

**Dependence on running plans.** Five phases hold, written `draft` with a Hold line (not parked, p-qo6dsjzbfu), each
lifted by the planner once the named phase has landed: phase 1 on `261204-1134` phases 2 and 6 (`git` and
`supervision` `land.rs`); phase 2 on `261204-1134` phases 7 and 8 (`run-tests.mjs`); phase 6 on `261204-1134` phase 17
(`unit_run/`); phase 7 on `261204-1306` phase 3 (`packages/distribution/rust/tests/**`); phase 8 on `261204-1306` phase 2
(`ci.yml`). Tier 8 (`261204-0825`, closing) has landed every phase that writes `plan-contract-check.mjs` and
`apps/fgos/src/wiring/supervision.rs` (phases 4 and 7-10 done), so phases 3 and 10 hold on nothing. The plan has no
`blockedBy`: the supervisor admits it under the two-plan cap.

Prior art reused: catch-up's index refresh (`09953b9496`); `ensureReleaseArtifacts` (`9df0732897`); `questions show`;
`read_checkpointed` and `receipt_fold`; `publish_edit`'s restore; `preExistingDirt` (`51da293ce3`, `b6af2e1220`);
`free_retained_land_chains` (`c79bf1e40e`) and the targets door (`1da7c172cb`); the pinned Rust cache (`ccd8a2c436`).
Missing and added: one `cleanup` key, two CI jobs.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |
| remove each dead land candidate the phase-7 report lists as delivered, after activation | fgos worktree remove <candidate path> --delivered-to main | supervisor |

### Cleanup

Standing rule. Phase 4's and phase 7's measurements run from scratch directories under `.fgos/runtime/tmp/`; candidates
not proven delivered are named in the closing report, never removed.

### Beyond the rule

None. The new key sits under `cleanup`, not a `protectedConfigPaths` key; the CI jobs are additive and not required;
phase 10 asks instead of building a new mechanism.

### Split

Split by file into parallel phases with one integration phase; no staged releases, because each fix is local to its
door and reverts with one revert of its landed commit.

## Owner questions

None now. Phase 10 may produce one at run time (a rename record is a new mechanism); p-jiiyn2oteu's promotion rule is
asked when a leg is green.

## Risks and rollback

- **Phase 1 changes the land's last step on main.** The refresh is the one catch-up already runs; the land tests and the
  release check carry it. Rollback: revert the phase commit.
- **Phase 7 frees candidates.** Only through the existing removal door, which refuses undelivered work; the budget trim
  runs only when no process uses the target. A wrong trim costs a rebuild, never work.
- **Phase 4's cache could serve stale questions.** It reuses the checkpointed read already proven for receipts; the
  test reads after new events.
- **Phase 8's legs could slow CI.** They start after Linux and `continue-on-error`, so the Linux result and lands are
  unaffected.
- Rollback for the plan: revert its landed commits; the config key is removed by the same revert.

## Outstanding questions

None
