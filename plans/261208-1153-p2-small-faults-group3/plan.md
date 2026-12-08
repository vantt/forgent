---
contract: plan-v1
title: "Small P2 faults, group 3: a unit that commits unparsable source, rows closed that the plan keeps open, doctor time, and the measurements still owed"
status: done
priority: P2
blockedBy: []
keepOpen:
  - p-eiwz6yypdg
  - p-whvn2fgyep
  - p-6rkfzc5n6i
  - p-gjurdvd6a7
  - p-ancvomg2vt
footprint:
  - plans/261208-1153-p2-small-faults-group3/**
  - packages/execution/engine/src/unit_run/git_port.rs
  - packages/execution/engine/src/unit_run/run.rs
  - packages/execution/engine/tests/unit_run.rs
  - docs/platform/runner/subcomponents/h-6979005beaf7/spec.md
  - scripts/plan-contract-check.mjs
  - test/scripts/plan-contract-check.test.mjs
  - core/skills/_shared/plan-contract.md
  - packages/git/rust/src/wal.rs
  - packages/git/rust/src/incidents.rs
  - packages/git/rust/tests/incidents.rs
  - docs/platform/git/spec.md
  - apps/fgos/src/wiring/doctor/**
  - apps/fgos/src/wiring/identity_log.rs
  - packages/identity/rust/src/signing.rs
  - packages/identity/rust/src/shared.rs
  - packages/identity/rust/tests/signing.rs
  - docs/platform/identity/spec.md
  - plans/backlog/p-ancvomg2vt-*.md
  - plans/backlog/p-5zmej72z2l-*.md
  - plans/backlog/p-5iq6tnsjdl-*.md
  - plans/backlog/p-eiwz6yypdg-*.md
  - plans/backlog/p-gjurdvd6a7-*.md
  - plans/backlog/p-6rkfzc5n6i-*.md
  - plans/backlog/p-whvn2fgyep-*.md
  - changelog.d/261208-1153-p2-small-faults-*.md
base: a15dbd862413176d5423c962344eaa7512f4d903
host: fg-server-sqs7es
source:
  - plans/reports/handoff-261208-1148-throughput-planners.md
  - p-ancvomg2vt
  - p-5zmej72z2l
  - p-5iq6tnsjdl
  - p-eiwz6yypdg
  - p-gjurdvd6a7
  - p-6rkfzc5n6i
  - p-whvn2fgyep
created: 2026-12-08
---

# Small P2 faults, group 3

Answers group 3 (E, P2) of the throughput hand-off (owner order 2026-12-08 11:48: do first what makes later items less
blocked, faster and more stable). Every row was checked against main at `a15dbd8624` before it was planned; the
result is in "Prior art". Rows run in the owner's order, except that the ones that touch no shared door run beside the
first, and the one that can only be measured late runs last.

## Outcome

- A unit run cannot settle `pass` while a file it commits fails a cheap syntax check; the refusal is named in the unit
  summary (the fault that broke main).
- A plan that names a source row as named debt in its closing report cannot flip that row to done at its closing land:
  the plan check refuses the plan unless the row is listed in `keepOpen`, and the contract says so. The door already
  honours `keepOpen`; what was missing is that nothing made a lead write it.
- `fgos doctor` spends its time where the measurement says: the git journal count stops decoding about 159 000
  compacted ledger files when only counts are wanted, and the identity group's largest cause is named and fixed inside
  its existing door. The result is measured against the 12 s target with numbers before and after.
- The row about the system ordering two overlapping plans is closed as superseded by the owner's later decision
  (overlap warns, conflicts are met at land), with the evidence on the row.
- The measurements still owed are taken and written down: mailbox latency and loss per delivery means, the live
  head-mail suite on idle heads, and two release gates meeting on the new host (the last only after its precondition).

## Acceptance criteria

1. [core] A test in `packages/execution/engine/tests/unit_run.rs` proves a round whose in-scope `.mjs` file does not
   parse (`node --check` fails) is not committed and is refused `policy-refusal` with reason `writes-unparsable` naming the file; a script
   `node` cannot check (`writes-unchecked`) is not committed and settles as an infrastructure `execution-failure`;
   a parsing file still commits (phase 1).
2. [core] A test in `test/scripts/plan-contract-check.test.mjs` proves a `done` plan whose closing report lists a
   source row under `## Named debt` without listing it in `keepOpen` fails the check, and passes once listed; plans
   created before 2026-12-09 are exempt; `core/skills/_shared/plan-contract.md` documents `keepOpen` and the shape
   (phase 2).
3. [core] `reports/overlap-disposition.md` carries the evidence that p-5iq6tnsjdl is superseded, and the row ends
   `dropped` with the decision cited, at the closing land (phases 3, 9).
4. [core] `reports/doctor-baseline.md` records `fgos doctor --json` wall time, per-group time and spawn counts on the
   activated release before any change (phase 4).
5. [core] A test in `packages/git/rust/tests/incidents.rs` proves the journal counts of a journal holding many
   compacted ledger entries read no entry body, and the count-only read and the verifying `Wal::scan` agree on a
   healthy journal (phase 5).
6. [debt-ok] The identity group's largest cause named by phase 4 is fixed with one owning test in
   `packages/identity/rust/tests/signing.rs` or the doctor's identity row test, and the after-time is recorded in
   `reports/doctor-final.md`; `fgos doctor --json` reaches the 12 s target or the report states the remaining
   figure for the owner to accept or defer (phases 6, 9).
7. [debt-ok] `reports/mailbox-measure.md` reports recorded-to-offered latency, wake-to-turn latency and loss per
   delivery means from `fgos mailbox status` and the live suite, with numbers before any change; the live suite passes
   on idle heads or the report names which cases could not run (phase 7).
8. [debt-ok] `reports/gate-meeting.md` records two release gates started together, the second waiting or refusing
   `gate-lane-busy`, the shared Cargo build directory, no leftover check checkout, and the warm `npm test` time next to
   the cold 1435 s; if the precondition is unmet when the plan closes, the phase is withdrawn and the row stays open
   (phase 8).
9. [core] `npm test` and `cargo test --workspace` are green and `fgos release check --worktree <path>` passes on the
   integrated tree (phase 9).

## Non-goals

Any file of the land or gate door owned by the group 1 planner (`packages/git/rust/src/land.rs`, the gate seat, the
merge slot); a mechanism that orders overlapping plans; a new syntax checker framework or a language list beyond what
the phase names; the event-store memory fix and the identity shared-directory fix (landed in the speed umbrella);
changing the 12 s doctor target itself (the owner decides it from the measured figure); the live heads of another
project. A fix for mailbox latency is not planned until the measurement names a cause (RUL104); then it is a plan
extension, not a guess here.

## Prior art

Checked with the code on main and `git log -S`.

- **p-ancvomg2vt: open, no syntax check exists.** `rg "node --check"` finds nothing in `packages/execution`;
  `git log -S'node --check'` finds only a doc line of the 2026-11-19 run-result commit. The one door that decides
  what a unit commits is `commit_inner` in `packages/execution/engine/src/unit_run/git_port.rs`; it already refuses
  with a named reason (`merge-in-progress`, `foreign-staged-index`) and `run.rs` already turns a failed commit into
  `execution-failure` (`work-missing`). Reused: that refusal path. Missing: the parse check.
- **p-5zmej72z2l: half fixed.** The land door honours a frontmatter `keepOpen:` list (`close_cited_items_in` in
  `packages/supervision/rust/src/land.rs`, commits `2a2abbf16a`, `2273e4605a`, test
  `a_plan_close_leaves_a_source_row_the_plan_lists_under_keep_open_untouched`, spec `docs/platform/supervision/spec.md`
  "Plan close and the landed branch"). Plan 261205-1653 simply had no `keepOpen`. Missing: the contract
  (`plan-contract.md` lists no `keepOpen` key) and any check that a closing report's named debt is listed.
- **p-5iq6tnsjdl: superseded, not open work.** The row asks the system to order overlapping plans (wait, then
  rebase). Discussion `ds-yf3vnbidi6` D1 (owner, 2026-11-26 23:11, after the row's 12:41 and 16:12 notes) settled the
  opposite: overlap is a warning at ready and at admission, conflicts are met at land. Plans
  `261126-2318-plan-footprint-overlap-warns` and `261127-0143-widen-running-plan-footprint` delivered it
  (`held-footprint-overlap` deleted; one verb widens a footprint); the 16:12 point (append-only and generated files
  never block) was delivered by changelog fragments and `land.regenerate`. Measured then: 3 land conflicts on hand
  written source in about 70 merges. Reversing D1 is an owner decision this plan does not take.
- **p-eiwz6yypdg: partly fixed.** Event-store memory (`3cdda6f8ab`) and the identity shared-directory row
  (`288550ad0c`) landed. The seat-binding spawns, `lock-status` and `getMainFgosDir` were measured and are not where the
  time is (`plans/261207-1719-speed-stability-umbrella/reports/m2-doctor-time.md`). What remains is that report's
  named debt: `Wal::scan` (`packages/git/rust/src/wal.rs`) calls `compacted()` on every ledger entry (open, parse,
  digest check) on every call, over about 159 000 files, and `journal_counts` (`incidents.rs`) already exists as
  the count-only reader but still goes through that scan; the identity group (22 s, 10 578 `ssh-keygen` runs in the
  speed plan's measure) is not bisected. Reused: `journal_counts`, the existing `Wal` reader, `signing::verify`.
- **p-gjurdvd6a7: measurement only.** The gate lane, shared Cargo build directory and reaper are in `67539ec413`, an
  ancestor of main. Nothing measured them. It waits for p-oltzcvhioi (release run and lead check share one gate
  seat), which another planner owns, and for an activated release that contains both.
- **p-6rkfzc5n6i and p-whvn2fgyep: measurement only.** `fgos mailbox status` already reports recorded-to-offered
  latency, nudge outcomes, queue age and offered-never-answered (agent-mailbox spec section 9), and
  `test/live/mailbox-heads.live.mjs` is the live suite. The Observe sources
  (`packages/observe/rust/src/sources/`) read no mailbox evidence, so the row's intended data source does not exist;
  the status counters are the evidence used. No fix is planned before the numbers.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| a parse check of the files a unit commits | execution-core | grows the existing refusal path of `commit_inner`. at: packages/execution/engine/src/unit_run/git_port.rs |
| a done plan's named debt must be listed in `keepOpen` | supervision | the plan check beside the land door's existing `keepOpen`. at: scripts/plan-contract-check.mjs |
| journal counts that read no ledger entry body | git | uses the existing `journal_counts`; `Wal::scan` stays the verifying reader. at: packages/git/rust/src/wal.rs |
| fewer `ssh-keygen` runs per doctor run | identity | inside the existing `signing::verify` door, only where phase 4 names it. at: packages/identity/rust/src/signing.rs |

No `declare:` row: nothing new is created. No `survivor:` or retired line: nothing overlaps an existing mechanism.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [A unit that commits unparsable source settles execution-failure](phase-01-unit-syntax-gate.md) | - | packages/execution/engine/src/unit_run/git_port.rs, packages/execution/engine/src/unit_run/run.rs, packages/execution/engine/tests/unit_run.rs, docs/platform/runner/subcomponents/h-6979005beaf7/spec.md, changelog.d/261208-1153-p2-small-faults-unit-syntax-gate.md | 1 | draft |
| 2 | [A done plan must list its named debt in keepOpen](phase-02-keep-open-check.md) | - | scripts/plan-contract-check.mjs, test/scripts/plan-contract-check.test.mjs, core/skills/_shared/plan-contract.md, changelog.d/261208-1153-p2-small-faults-keep-open-check.md | 1 | draft |
| 3 | [Overlap ordering: evidence that the row is superseded](phase-03-overlap-disposition.md) | - | plans/261208-1153-p2-small-faults-group3/reports/overlap-disposition.md | 1 | draft |
| 4 | [Doctor baseline on the activated release](phase-04-doctor-baseline.md) | - | plans/261208-1153-p2-small-faults-group3/reports/doctor-baseline.md | 1 | draft |
| 5 | [Journal counts read no ledger entry body](phase-05-journal-counts.md) | 4 | packages/git/rust/src/wal.rs, packages/git/rust/src/incidents.rs, packages/git/rust/tests/incidents.rs, docs/platform/git/spec.md, changelog.d/261208-1153-p2-small-faults-journal-counts.md | 2 | draft |
| 6 | [Identity group: the named cause, fixed](phase-06-identity-group.md) | 4 | apps/fgos/src/wiring/doctor/**, apps/fgos/src/wiring/identity_log.rs, packages/identity/rust/src/signing.rs, packages/identity/rust/src/shared.rs, packages/identity/rust/tests/signing.rs, docs/platform/identity/spec.md, changelog.d/261208-1153-p2-small-faults-identity-doctor.md | 2 | draft |
| 7 | [Mailbox latency, loss and the live suite: measured](phase-07-mailbox-measure.md) | - | plans/261208-1153-p2-small-faults-group3/reports/mailbox-measure.md | 1 | draft |
| 8 | [Two release gates meeting: measured](phase-08-gate-meeting.md) | 5, 6 | plans/261208-1153-p2-small-faults-group3/reports/gate-meeting.md | 3 | withdrawn |
| 9 | [Integrate, final doctor time, close rows](phase-09-integrate-and-close.md) | 1, 2, 3, 5, 6, 7, 8 | plans/261208-1153-p2-small-faults-group3/reports/doctor-final.md, plans/261208-1153-p2-small-faults-group3/reports/closing.md, plans/backlog/p-ancvomg2vt-*.md, plans/backlog/p-5zmej72z2l-*.md, plans/backlog/p-5iq6tnsjdl-*.md, plans/backlog/p-eiwz6yypdg-*.md, plans/backlog/p-gjurdvd6a7-*.md, plans/backlog/p-6rkfzc5n6i-*.md, plans/backlog/p-whvn2fgyep-*.md | 4 | draft |

Order. Phase 1 first: it is the row that breaks main, and it shares no file with any other phase, so phases 2, 3, 4
and 7 start with it (they write only reports or the plan check). The doctor chain follows measure then fix (4, then 5
and 6 together, disjoint files). Phase 8 is last because it needs another plan's release; the closing phase reads its
result, or withdraws it. Phase 5 touches `wal.rs` and `incidents.rs`, which the speed umbrella's journal phase also
wrote (landed on main); the overlap is advice and the umbrella's code is already in the base. Row closes all go in
phase 9's one land, because closing a row while its plan runs is refused by the backlog drift check.

Plan-contract reading: required keys and sections are present; every phase sits in a later wave than its dependencies;
phases in one wave have disjoint footprints (`node scripts/plan-contract-check.mjs --plan` and
`fgos resource-check --plan`, to run before `ready`). Phase 8 carries its `Parked:` line.

**Capabilities.** Phases 1, 2, 5, 6 are `code:implement`; phases 3, 4, 7, 8 are read-only measurement or report
(`code:review`); phase 9 is `code:test`. No executor, provider or model is named.

**Impact analysis.** Each code phase runs `fgos dispatch decide --for impact-analysis --json` and, when GitNexus is
full, `impact` upstream on the symbols it changes, with an `rg` cross-check of callers (large files: `wal.rs`,
`run.rs`, `git_port.rs`); the blast radius goes in the phase's land message notes.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| full gate on the integrated tree (phase 9) | fgos release check --worktree <integration worktree> | lead |
| ask the supervisor for a quiet window to run the live head-mail suite, and for one doctor run on the activated release (phases 4, 7) | fgos supervisor raise --kind coordination-help --ref plan:261208-1153-p2-small-faults-group3 --reason "<which measurement, which window>" | lead |
| ask for two release gates started together once the gate-seat release is active (phase 8) | fgos supervisor raise --kind coordination-help --ref plan:261208-1153-p2-small-faults-group3 --reason "<two gates, tip sha, release digest>" | lead |
| record a pending footprint widen when the identity bisect names a file outside the footprint (phase 6) | fgos supervisor widen plans/261208-1153-p2-small-faults-group3 <paths> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Parallel small phases and no staged releases: each fix is one commit whose reverse path is `git revert`, and none
touches state outside the worktree before it lands; the measurements need an activated release and a quiet machine,
so they are separate phases that never hold a code phase.

## Owner questions

None. Dropping p-5iq6tnsjdl follows the owner's own later decision D1 of `ds-yf3vnbidi6` (cited, not reversed); the
12 s target and any mailbox fix come back to the owner as measured figures in the closing report, not as questions
here.

## Risks and rollback

| Risk | Level | Proof point carried to validation |
|---|---|---|
| The syntax check refuses a file that is valid for its runtime but not for `node --check` | medium | phase 1 checks only `.mjs`, `.cjs` and `.js` files, uses the `node` on the host PATH, and an unavailable `node` is `infrastructure`, never a refusal of the work |
| Counting ledger entries without decoding hides a corrupt ledger entry from doctor | medium | the verifying `Wal::scan` stays the reader of admission, recovery and `fgos git compact`; phase 5's test keeps both readers and the doctor row says "counted" |
| The speed umbrella's closing land closes p-eiwz6yypdg before this plan runs | medium | that row is in both footprints; whichever plan lands second restores it with `keepOpen` (the very fault of phase 2) and the supervisor is told |
| The doctor measurement is taken on a loaded host and misleads (the umbrella's was) | medium | phase 4 records load average and disk use with the figures and repeats three times |
| The gate-meeting precondition never arrives | low | phase 8 is withdrawn at close and p-gjurdvd6a7 stays open through `keepOpen` |

Rollback: each code phase is one commit on main; `git revert` it. Reports and row edits revert the same way.

## Outstanding questions

None
