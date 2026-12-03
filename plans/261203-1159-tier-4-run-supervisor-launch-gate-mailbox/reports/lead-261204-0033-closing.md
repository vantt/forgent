# Tier 4 closing report (lead, 2026-12-04)

**Outcome.** All nine code phases landed on main. The full gate is green on the integrated tree:
`fgos release check --worktree …-p10` (ticket `c-93082-1796319197385`) at `a85112d263` ran `npm test` (exit 0) and
`cargo test --workspace` (exit 0). That tree landed as `c10f330a4d`.

Ten of the eleven source rows are delivered. `p-gu5u2zrj35` stays open because its live proof was never possible
here. The row status edits are not in the lead's grant (`session write` refused `verb-not-granted`), so the
supervisor applies them from the table below.

## Phases

| Phase | Landed at | Notes |
|---|---|---|
| 1 Trust edits take their lock | 041f32a729 | widened: engine `tests/settlement.rs` (scratch `FGOS_STATE_ROOT`) |
| 2 Gate limits measure what they say | 789da31df9 | review: tests moved to `tests/lanes.rs`; wiring test and a real pi stream through the gate |
| 3 Ack watch names its recipient | 78f8aa646e | widened: `core/src/delivery.rs` |
| 4 Mailbox head facts from Identity | a72c5f7fd2 | review: no-follow, non-blocking single open in Identity; `nudge.rs` reads through Identity (widened) |
| 5 Dead runner's ticket settles | cf0818ae22 | review: re-read after the verdict (B1); signal only on the same boot and namespace (B2); N2, N4, N7 |
| 6 pi and omp report a version | 1fddd99e7e | widened: `adapters/mod.rs`, `tests/nudge.rs`; the script's package is read before the executable's |
| 7 One assignment-layout door | 131cbcc6d5 | widened: `component-boundary.md`, `test/architecture.test.mjs`; an unlistable root is an error again |
| 8 Node twins retire | 8e4ce92471 (with 9) | sync addon exports, not async `cancel` (async would break the sync `resolveOrphan` chain); widened: `controller/mod.rs`, `cancel.rs`, two door rows |
| 9 Model rows and specs | 8e4ce92471 | widened: four rendered views plus `agent-confinement` and `runner` specs (dead references left by phase 8) |
| 10 Integrate and gate | c10f330a4d | one view cell (`dispatch-transport` door count 4 to 3) fixed after the first gate run |

## Criteria

| # | Mark | Result | Evidence |
|---|---|---|---|
| 1 | core | met | `controller_trust_store.rs` four edits refused `store-busy`, store unchanged; gate green |
| 2 | core | met | `tests/lanes.rs`: ceiling adds only the wait spent; a pi stream is not stopped under the real-output limit and is stopped over it |
| 3 | core | met | `core/tests/remote.rs` `to_label` on watch and notice; `snapshot.rs` reads a record without it |
| 4 | core | met | one own-suffix rule (`head.rs`), no second session parser (`nudge.rs` included); gate green |
| 5 | core | met | `head_request.rs` tests for a dead non-release ticket and a killed release runner; flaky-test cause proven, 20 runs green, no retry |
| 6 | core | met | `version.rs` pi and omp; `adapters.v1.json` `typedNudges` pi 1.3.0, omp 18.11.2 |
| 7 | debt-ok | **debt** | no live pi or omp head on this machine on 2026-12-03/04; the code is in, the wake is unproven |
| 8 | core | met | `fgos-run-supervisor` exports the listing; run-result and `adopt_scan` walks deleted; door row names no debt; gate green |
| 9 | core | met | both Node files deleted, `node-files-baseline.txt` shrank by two; Node suites green in the gate |
| 10 | core | met | architecture and doc-health green; no stale `contracts.yaml` note; the spec `rg` checks find nothing |
| 11 | core | met | gate green; rows below |

## Rows, for the supervisor to apply

Close each with `status: done` and a closing note that reads "Full release gate green at a85112d263 (release check
c-93082-1796319197385)", followed by the row's own text below.

| Row | Status | Closing note |
|---|---|---|
| p-dlnzf4fqru | done | Landed in 041f32a729: one `with_store_lock` door for every codex and agy trust seed and removal, refused `store-busy` while held; proof `controller_trust_store.rs`. |
| p-sksopwqyto | done | Landed in 789da31df9: the gate lowers the sealed hard ceiling by the lane wait the supervisor gave back (`lane-wait-unused.json`); proof `tests/lanes.rs` `the_gate_loads_a_hard_ceiling_lowered_by_exactly_the_wait_the_supervisor_gave_back`. |
| p-3jtwwzchjl | done | Landed in 789da31df9: the output limit skips pi streamed delta lines and counts real output. Cause confirmed from `unit-run-1796304251278-c9891d10`: deepseek via pi, stopped `output-limit` at 8.8 MB with 78k reasoning tokens. Proof `tests/lanes.rs` with the recorded pi stream fixture. |
| p-ldgg5up76w | done | Landed in 789da31df9 with p-3jtwwzchjl (same cause); proof `streamed_delta_lines_do_not_stop_a_run_but_real_output_past_the_limit_does`. |
| p-gao5iqcu7j | done | Landed in 78f8aa646e: `AckWatch` and `Notice` carry an optional `to_label`; proofs `core/tests/remote.rs`, `snapshot.rs`. |
| p-5igcekysul | done | Landed in a72c5f7fd2: Identity reads the Claude session file once (no-follow, non-blocking, with its version); one own-suffix rule; `nudge.rs` reads the socket through Identity. |
| p-2pbdhviq6w | done | Landed in cf0818ae22: `request result` settles a running ticket of any verb whose runner is dead, re-reading after the verdict; proof `tests/head_request.rs`. |
| p-o6iyixwaeo | done | Landed in cf0818ae22: settling a dead release ticket stops its check children through the process door (same boot and namespace only) and removes its release-check worktree; proof `request_result_on_a_dead_release_runner_stops_its_check_children_and_removes_its_checkout`. |
| p-l46j4fsbcd | done | Landed in cf0818ae22. Cause proven: the route child's group kill raced the runner's `setsid`, and a 0.3 s delay reproduced it every time. The test now answers only once the runner is in its own session; 20 runs in a row green, no retry. |
| p-uojivokdqy | done | Landed in 131cbcc6d5: `assignment_layout` moved to fgos-run-supervisor; `adopt_scan` and run-result use it; hand walks deleted; door row names no debt. |
| p-gu5u2zrj35 | stays open | Code landed in 1fddd99e7e (version source and typed nudges for pi 1.3.0 and omp 18.11.2). Its Done-when needs a live pi or omp head typed to or woken; none existed here. Run `fgos mailbox --wake` against one when it does. |

## Handed on

- **p-gfdhojihyf → secretary, an owner pick.** The fix is one new `land` gate entry
  `node scripts/check-decision-citation-drift.mjs` with `when: plans/backlog/**, docs/**`. That is a
  `protectedConfigPaths` key, so it is beyond the rule.
  - Reason: a session write can drift a decision citation and no gate catches it.
  - Benefit: the drift is refused at the write instead of at the next full gate.
- **p-whvn2fgyep → plan `261117-0831`.** Its measurement belongs with that plan's re-measure; the fix site is unknown
  until then.
- **New rows filed in this run:** `p-2zlv4bmufu` (P1, execution-core). A unit's inherited edits marked `commit` are
  never committed, because `result.json` evidence lacks `preExistingDirt`. It caused every `-rN` re-apply branch
  in this plan.
- **Supervisor-tracked:** `p-m5m2gjh2mt`, the `land-abandoned-writer-mismatch` class. Branch `p02` was refused three
  times; the same tip landed as `p02-r2`.
- **The main checkout went stale once.** After land `c-73993` the index and files of 8 paths stayed at the pre-land
  bytes. It was repaired through the owner (`q-qi3r7tte2n`). Its cause is not named in a row by this lead; the
  supervisor holds the evidence.

## Deferred review findings (accepted as named, not fixed here)

- **Phase 2:**
  - The byte limit skips every pi `*_delta` line. A stream with no `message_end` is bounded only by the soft, idle
    and hard deadlines.
  - The measure depends on pi writing compact JSON with `type` first. If that changes, it fails safe back to
    counting everything.
- **Phase 5:**
  - N1: session id reuse within one boot.
  - N3: the kill set is the dead runner's whole session.
  - N5: one role's read reaps every role's release tickets.
  - N6: a waiting `request result` no longer ends early on runner death; the next read settles it.
- **Phase 7:**
  - The `sweep-attempts` CLI test with a scratch root proves less, because `list_open_attempt_dirs` accepts only a
    root named `assignments`.
  - `src/runner/dispatch/assignment-layout.mjs:3` still names `fgos-execution::assignment_layout`.
  - The door row's name "list run directories (twin)" is now a misnomer.

## Tier check against ds-mqxkeqf44j §6 ("stable and done")

| Check | State |
|---|---|
| Every scanned item has an accepted disposition, applied | The plan's scope table gives a disposition for each scan row. This plan applied its eleven; the left-out items carry their named owners in `plan.md`. |
| No plan of the tier runs without a live lead | This plan closes now; no other tier-4 plan is running. |
| No unowned unmerged branch touches its paths | See Cleanup: every branch of this plan is delivered by content. |
| Owning tests pass on main; doctor rows clean | The gate is green on the integrated tree. Doctor was not run by this lead (no grant to the installed shim from the sandbox). |
| Component-authority gate: no violation on its components | `authority render --check` passes inside `cargo test --workspace` (`apps/fgos/tests/authority.rs`); architecture door checks are green. |
| Real-work items done or owner-accepted debt | Ten done. p-gu5u2zrj35's live wake is debt on a `debt-ok` criterion. |

## Cleanup (for the supervisor)

All content of these branches is on main. Each dirty worktree holds a superseded copy of edits that landed
byte-identical through its `-rN` branch (the lead checked each with `diff` before re-applying). Remove them with
`fgos worktree remove --delivered-to main` where it accepts them; it will refuse the dirty ones, which then need the
supervisor's call:

| Worktree | Branch | State | Delivered by |
|---|---|---|---|
| `…-p01` | p01 | dirty, `trust_store.rs` | p01-r2 → 041f32a729 |
| `…-p02` | p02 | clean | p02-r2 (same tip) → 789da31df9 |
| `…-p03` | p03 | dirty, `delivery.rs` | p03-r2 → 78f8aa646e |
| `…-p04` | p04 | dirty, 5 files | p04-r2 → a72c5f7fd2 |
| `…-p05` | p05 | dirty, 3 files | p05-r2 → cf0818ae22 |
| `…-p06` | p06 | dirty, 3 files | p06-r3 → 1fddd99e7e |
| `…-p06r2` | p06-r2 | dirty, 6 files | p06-r3 → 1fddd99e7e |
| `…-p08` | p08 | dirty, 17 files | p08-r2 via p09 → 8e4ce92471 |
| `…-p08r2` | p08-r2 | clean | via p09 → 8e4ce92471 |

Branches with no worktree that are delivered: `p01-r2`, `p02-r2`, `p03-r2`, `p04-r2`, `p05-r2`, `p06-r3`, `p07`,
`p09`, `p10`. The `reports/pNN-uncommitted.patch` files in this plan directory are local scratch, never landed.

## Messages from other agents

- The keeper said this lead was actionable; no action was needed.
- The supervisor sent three messages:
  - the other plan's dirty `plan.md` was an in-flight widen;
  - `fgos git recover` found nothing to recover;
  - the stale checkout was put to the owner as `q-qi3r7tte2n`.

  Each was acted on as described above.
