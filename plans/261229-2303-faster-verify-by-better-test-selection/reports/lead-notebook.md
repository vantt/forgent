# Lead notebook: 261229-2303 faster verify

Working notes of the lead; not landed step by step.

## Cases
- Phase 1: wf-run-1798584230083-38ccccd9. Phase 3: wf-run-1798584319382-3d69494f.
- Plan check passed: unit-run-1798584252947-3a455c06 (one check for the whole plan).

## Deviations from the plan's text
- Phase 1 says `Capability: code:implement`. unit-run-1798584327290-74955663 stopped `blocked`: that seat cannot move or
  delete files. The phase is a behaviour-preserving move, so it runs as `code:refactor`. Same rigor, writes and review.

## Watch for later phases
- Phases 7, 8 and 10 delete files (`toolchain.rs`, `depmap.rs`, log readers). A `code:implement` seat may stop there too.

## Measured
- Branch point 7c5c260236: `cargo test -p fgos-coding` 290 passed (106 unit, 184 integration).

## Owed outside phase footprints
- docs/platform/component-authority/spec.md:357 names the old adapter paths (phase 12 owns docs).

## Phase 3
- unit-run-1798584332545-2d3d9546 ended `findings`. Wrapper: four cases pass, rerun by the reviewer. F1 (a test that ignores
  SIGTERM holds a part past 30 minutes): accepted, reproduced by the reviewer.
- Found by the lead on reading the scripts: an overrun lost all measurements of the part; a binary already red plain hid new
  reds under the trace; 16 part units would not fit the case's 20 writing dispatches.
- Decision: one resumable batch unit instead of fixed parts. The runner commits before it runs a unit's verify, so
  measurements go below Cargo's target directory and only the summary is committed.

## Phase 1 result
- unit-run-1798584737848-c2bfc4f6, tip 100e3537ad. 290 test names before and after, identical (lead's own comparison). Red team
  passed in round 2. Reviewer's F1 (no green affected-test run on the host): accepted; the harness's verify ran after round 2,
  exit 0, 669 tests. Independent recheck: ticket c-13770-1798587338005.
- Main not synced for this phase: since the plan branch it changed only plan and backlog text.
- Plan-branch case: wf-run-1798587319652-0f69e608.
- Advice, deferred to phase 2 (same files): fixtures copied into three test files; `run_cargo`, `run_node`, `read_failed`,
  `merge_recorded`, `runner_spec`, `RunPorts::runtime` are `pub` where `pub(crate)` may do.

## Route for phases that delete files
- Phase 2 replaces toolchain.rs by adapter.rs. First slice: the rename alone, behaviour-preserving, as code:refactor. Second
  slice: the new contract, code:implement. Same split for the deletions of phases 8 and 10.

## For the phase 5 brief
- Reported by a phase 1 worker, not yet reproduced by the lead: scripts/run-tests.mjs line 170 calls `spec(counted)` when
  stdout is a terminal; the run then ends with exit 2 and no case counts. Workers run in terminal panes, so their own Node
  runs are red. Reproduce it first.
- Phase 1 closed: F1 recheck passed (unit-run-1798587338480-1b53c4a0). Merged into the plan branch at 2888b0b29a (same tree as
  p01), recorded done.
- `fgos plan-branch-push` refuses a lead that runs from the main checkout (known: p-rpukmgbse6). The plan branch exists only on
  this machine until it lands; name this in the closing report.
- Kept: worktree p01 (provisioned ignored files; the keeper removes it), its case left open (`workflow close` would ask the
  owner and nothing waits on it).

## Phase 2
- Case wf-run-1798587497041-9aa4cc62. Order in one worktree: (a) rename toolchain.rs, shared fixtures, pub(crate), as
  code:refactor, ticket c-15557-1798587509035; (b) report line, configuration keys, rusqlite allowance; (c) adapter contract,
  test identity, both adapters, registration, flags, core_is_language_neutral. Three units, not two, so that none outgrows a
  seat's 35 minutes.
- Phase 11 depends only on phase 1 but waits: its load runs would distort the timings of phase 3.
- Phase 3 scripts accepted: unit-run-1798586331624-a02c74a9 passed after round 2 (review found an escaped descendant and stale
  hashes; both fixed and proven by check-wrapper.sh). Measuring units run from reports/units/tracing-*.yaml (the same files at
  rigor standard, the case's floor).
- Measuring is blocked on a door, not on the scripts: `fgos can-i run --unit` says allow, but a lead's request is refused
  `flag-not-forwarded:--unit`. Did not try `workflow start --units` with the same verify: the limit exists so that a lead starts
  no shell command outside its cage. Asked the supervisor (event 86d581634c85ce3c) to run the listed argv. Phase 11's census
  units meet the same door.
- Supervisor's answer (mail ddb53bbda7ef7723): the refusal of --unit is by design for every head
  (packages/run-supervisor/contracts/head-request.v1.json); can-i's wrong answer is row p-tduwtwcsgu. Owner asked:
  q-ufij5osvxg. Phase 3 parked on it. When results exist, take the data directory from the output line "Tracing data dir" and
  pass it to summarize.mjs with --data-dir.
- Phase 11: its census cannot be a unit's verify started by a lead either. To settle before it starts: a worker may run the
  census in its own cage (strace and the wrapper do work there, see the reviewer's run), at the price that tests which cannot
  run in a cage stay unproven; or the same owner route.
- Phase 2 (a): unit-run-1798587512812-8734ee7b ended held-low-disk before its second review round (19 GiB free, floor 20). Code
  sound: 290 test names unchanged; harness run green at a8963bc5d5 (669 tests). A lead may not resume a unit run, so the held
  round runs as a review: ticket c-22278-1798591025771.
- Disk: 70 GiB free at start, 19 at 07:33. Removed worktree p01 (4.4 GB; ignored files checked: copies, builds, test logs).
  Each phase worktree costs several GB: remove it as soon as the phase is merged. Reaping other build directories asks the
  owner (`worktree targets --reap`).
- Phase 2 (a) accepted: recheck passed (unit-run-1798591029264-db6c23c8), tip a8963bc5d5. Phase 2 (b) dispatched as
  code:implement: report line, configuration keys, rusqlite allowance.
- Phase 3 measuring, 2026-12-30 07:5x: the owner answered A in the lead's pane; the question store still shows q-ufij5osvxg
  open (a lead may not record an answer). Two runs of tracing-compile.yaml were started outside this session before that:
  unit-run-1798590399130-7d1af18f (held-low-disk, 18 GiB) and unit-run-1798591618217-dcc93a1c (terminal:delivery-unknown).
  Nothing measured. Both counted as unlisted routes, so the case has no deviation left: the old command is now refused
  `deviation-limit-reached`.
- Replaced by reports/units/measure-tracing.sh, which the owner runs directly: no agent, no case. Waits for 45 GiB free,
  resumable, data and log in the p03 worktree under .fgos/runtime/tracing-measure (pass it to summarize.mjs as --data-dir).
- The daily whole run was building and testing at 07:51 in targets/nightly-full-suite-run (29 GB): never clean it while it runs.
- 2026-12-30 08:30: disk full on fg-server. Phase 2 (b), unit-run-1798591234697-961944c1, lost its runner (ticket runner-gone).
  Its work is committed at eee4f74e39; reviewer pass with two P2, red team one P3, no functional defect. The verify (01:29Z,
  node 1, cargo 101) ran while the disk filled: no evidence either way, run it again. Raised to the supervisor.
- Open from that review, all accepted: the fixture of the active release's reader names rc.54 instead of the active source
  revision dfc32d018e; test/config, the authority check and the engine reds were not compared with the branch point.
- (b) left two things: the sql-on-store-data entry waits for the unit that creates store.rs (phase 7; the authority model
  refuses a path that does not exist), and docs/platform/component-boundary.md must then be regenerated: outside the plan's
  footprint, so widen before phase 7. The doctor's packaging.rs changed for a sound reason: the new default must not make
  its row claim that the cache is on.
- p02 has an uncommitted change of the generated core-rules.json (08:18:57, during the verify): the rule documentation-door
  dropped out, probably because its end date passed. Likely stale on main too.
- 08:52: 34 GiB free (the keeper trims). Phase 2 (c), the adapter contract, dispatched: ticket c-31796-1798595576045. Its verify
  also re-proves (b).
- Phase 3: q-ufij5osvxg answered A by the owner; measure-tracing.sh runs in the owner's terminal since 08:47 and waits for
  45 GiB. It may overlap phase 2's compiling: the four runs of a binary follow each other and each records the load, so check
  the load of any binary near the 20% / 5 s rule before using its decision.
- 09:25: why the disk keeps filling. Each failed keeper release leaves a 5.3 GB release-check worktree; removal fails, most
  likely because the generated core-rules.json is modified there (rule documentation-door ended 2026-12-29: p-5bxagyhnws).
  Same cause as the stray change in p02. Raised. The owner asked for space; commands given for two leftovers and the daily
  run's cache (28 GB, last run ended 07:51, next due about a day later).
- Phase 2 (c), unit-run-1798595579782-00bd0e80, committed e1a1242ead. Findings, all accepted: unknown reach can leave units out;
  duplicate identities swallowed; missing never computed on a run; killed child or named doctest judged wrongly; a second
  adapter's units dropped; core-rules.json committed (by the runner, not the worker). The equivalence diffs the worker could not
  run were run by the red team: 0 differences on three samples. Fix brief: reports/units/brief-phase-02-fix.txt.
- Its verify timed out at 35 minutes: Cargo.lock changed (rusqlite), so the whole workspace was chosen. A unit's verify cannot
  prove this phase. Proof instead: `fgos coding verify --base faster-verify-by-better-test-selection/plan --worktree <p02>`
  (allowed to a lead), which also compares reds with the branch point.
- Disk 5 GiB at 09:47 (a release and this verify building at once). Hold every build of this plan below 40 GiB free.
- Phase 2 widened itself to the changelog fragment (phase 12's file); keep its text for phase 12.
- Asked by the supervisor: no text-only land from this plan until 261230-0736 is on main, since each commit on main starts a
  release that fails and leaks 5.3 GB.
- 10:14: the owner removed the four leftovers and cleaned the daily run's cache: 60 GiB free. Phase 2 fixes dispatched, ticket
  c-38480-1798600478158. A fifth release (keeper-release-1798599396707) runs and will probably fail and leak too.
- Phase 3: the first start of measure-tracing.sh died between 10:12 and 10:17 (cause unknown; lock free, no END line). The owner
  started it again at 10:53; it began compiling at 10:58 with 46 GiB free. The owner expects the lead to watch it to the end:
  a background watcher reports end, death, 30 minutes of silence or less than 18 GiB free.
- The rule fix (p-5bxagyhnws) is on main at d00f860bea. The release running at 10:56 (7297f18738) is older than it, so it can
  fail and leak once more. Leftover now: release-check-keeper-release-1798599396707.
- Phase 2 fixes, unit-run-1798600483875-24da835d (fa527fe9a7): most points closed; its verify timed out again (whole workspace).
  Left, accepted: jobs adds unmapped units; exit 1 of a generic JUnit runner; doctest code overwrites a killed child's code.
  The partial/complete dispute came from the lead's brief, which mixed "reds all named" with "missing could be judged".
  Decision: two separate booleans, namesAreWholeFailure and the new missingJudged.
- Plan branch synced with origin/main at 27cc1820ff (brings the replaced-rule fix d00f860bea).
- Phase 3 measuring: 230 binaries, 920 runs; started 10:58, 17 done at 11:00.
- Sync into p02 refused (generated files modified there); merge p02 into the clean plan branch instead. Fix 2 runs without a sync.
- To settle when phase 2 is in: a unit's verify compares with main, and this branch changes Cargo.lock, so every later unit of
  the plan (5, 6, 4, 7...) would choose the whole workspace and time out at 35 minutes. Candidate: land phases 1 and 2 early,
  which moves the merge base; the plan says one land for all code, so weigh that first.
- Phase 2 merged into the plan branch at a011953c0a (from 21b277185b; red team passed, reviewer one P1). Its last finding,
  nextest behind cargo options, fixed by the lead in 633e1f1bf5 (one file, 15 lines); `cargo test -p fgos-coding` 114 + 200
  green; review by another model: ticket c-59737-1798606512630. Unit verify timed out a third time, as expected.
- Worktree p02 (14 GB) cannot be removed: `worktree-worker-state-preserved`, because tests run there wrote .fgos/observe
  records. There is no force flag, so it stays; every phase worktree whose tests write such records will do the same.
- Next: `fgos coding verify --base main` on the plan branch. It compiles a whole workspace again, so not while the measuring
  runs and less than 40 GiB are free.
- 11:56: measuring stopped at 354 of 920. The shared seat cache lost 88 of 230 built binaries (trimmed by something else; that
  directory is the old shared one, which nothing is meant to build into any more, yet .cargo/config.toml of a worktree still
  names it). measure-tracing.sh now rebuilds what is missing and goes on, up to 8 times, and logs a stop by signal. The owner
  must start it again. Finished measurements are kept.
- Review of 633e1f1bf5 (unit-run-1798606513079-11eaa541): the merge lost nothing. P1 accepted: `cargo -- nextest run` still
  missed. P2 (another cargo command with the word nextest judged as nextest): kept on purpose, it only keeps a red. Second fix:
  no argv parsing, any cargo command line with the word nextest falls under the strict rule.
- Lead's second fix committed, plan branch tip 5e7c2e8f32; 114 + 200 green. Recheck ticket c-87766-1798606900207. Pre-land
  verify of phases 1 and 2 on that tip against main: ticket c-87769-1798606900369.
- Recheck of 5e7c2e8f32 (unit-run-1798606902360-bd41eadb): F2's reasoning holds; F1 again, by a cargo alias. Third spelling of
  one class, so the guess itself is dropped: any runner behind cargo is judged by nextest's rule (only exit 100 is explained by a
  named red). A custom cargo plugin that exits 1 then keeps its red after a green rerun: conservative, accepted.
- Lead's mistake: `fgos can-i ticket cancel` answers allow but no such verb exists (same class as p-tduwtwcsgu), and the file
  was edited before the cancel's answer was read. Verify ticket c-87769-1798606900369 therefore ran on a changing tree: its
  result is no evidence, whatever it says. Verify again on the new tip.
- Mail 6fc473e455978b1d (supervisor, fg-server2): asks to set phase 3 by the runs' state; it is running/stopped as recorded
  above, kept `running`. Mail 8e20351d16aaea38: at the next `land --paths`, send the step times, uptime and whether the active
  release contains 254331f245 to head:supervisor-forgent.
- Third form of the fix committed: tip 0b205f17fa, 11 lines, 114 + 200 green. Recheck c-98772-1798607151507; verify of phases 1
  and 2 on this tip c-98775-1798607151738 (the older c-87769 is void). Leave the plan worktree untouched until it ends.
- Recheck of 0b205f17fa passed (unit-run-1798607152028-082af011).
- Measuring restarted by the owner at 12:15, then replaced at 12:29 by a run with its own CARGO_TARGET_DIR (under its data
  directory). Why: the cargo config of every worktree names one shared directory, and compiled files of two worktrees share
  names there, so other compiles overwrote binaries under measurement (31 of 58 measured twice; the done count fell from 132 to
  108). The lead designed the first version on that shared directory: a mistake. Starts from zero; delete its directory after.
- Same trap for phase 11's census and for any proof that keeps a compiled binary between two steps: give it its own directory.
- For phase 4: compiled inputs (.d files) in a shared directory may come from another worktree. Read only those of this run.

## Owner's order, 2026-12-30 12:3x (in the lead's pane)
When the measuring has ended: update the plan's status, stop the work here, and pin the plan to fg-server2, which has more
resources. Until then: finish what runs (verify of phases 1 and 2), start no new phase on fg-server.
- Added by the owner: push to origin. After the land, prove it from the remote itself: `git ls-remote origin refs/heads/main`
  contains the landed commit, and the claim ref there names fg-server2. Hand over only after both hold.

## Moved to fg-server2, 2026-12-30 13:3x (owner's order)
Stopped before the measuring and the verify ended. Verify c-98775 (on 0b205f17fa) and c-87769 are void and unread. See
handover-to-fg-server2.md.
