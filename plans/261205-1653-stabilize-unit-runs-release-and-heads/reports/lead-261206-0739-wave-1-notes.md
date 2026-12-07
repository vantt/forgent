# Lead notes: wave 1 (input to the closing report)

## Run facts

- 2026-12-06 04:35-04:43: nine wave-1 units ran at once. Phases 6 and 9 were killed by the kernel OOM killer:
  each confined worker built cargo into its own target on the cage's in-memory `/tmp`, and the lead's own test run
  did the same (14 GB). The supervisor stopped it; release run `c-2731034` was SIGKILLed as collateral. Rule kept for
  the rest of the plan: workers edit and run `rustfmt` only, at most 3-4 implement units at once, and cargo/npm proof
  comes from `fgos release check` on one integration worktree (`<plan>-p12`).
- Confined seats (workers and the lead) cannot run Node tests that load the git addon: phase 8's cause, owner answer
  `q-447cqc3vz5` A.
- Every sync-only unit into the integration worktree merged and committed, then settled `execution-failure`
  (c-72121, c-89064, c-90127, c-92537, c-92636). Candidate backlog row: a sync-only unit with no conflict should
  settle pass.
- Phase 1's first round finished in 45 s with tests not run; most workers ran no tests. A worker claim is never proof.

## Scope decisions

- Phase 9: the apply-the-checked-tree half went to the owner (`q-k3mfipgecd`, answered A). It runs as its own unit
  after phase 10; the `release.apply` key change is the owner's argv (`fgos config patch`), since heads cannot patch
  protected keys. The sourceless-upgrade refusal was removed from the phase branch until then.
- Phase 11: the review hold's production wiring (`unbindable_cause` in `apps/fgos/src/wiring/supervision.rs`) waits
  for phase 10, as the phase file says.
- Footprint widens (all through `fgos supervisor widen`): phase 6 (decide and core-runner-config vectors, doctor
  mod.rs, runner_config/mod.rs, registry test and docs, git one-door declarations, census, cli_tests.rs), phase 5
  (bwrap.rs, confinement_driver.rs, terminal_args.rs), phase 2 (loop-worker fixture helper).

## Deferred review findings (for the closing report)

- Phase 1: dead branches in the `list` closure (`One`, `Some(_)`, the infallible `map_err`); no bare `--paths`/`--test`
  assert on `land`.
- Phase 2: the same-candidate replay test passes on old code too (could fold into the new case); `start.rs`
  `door_choices` and `pinned_accounts_usable` still read the runner snapshot without `with_default_executor`.
- Phase 4: a store path changed on both sides that merges cleanly is not tested on its own; a conflicted skip-worktree
  path loses its bit after the restore (existing behaviour).
- Phase 5: failed seeds are dropped when no credential was provisioned; no wiring test for the `prepare_seat` skip;
  the round's skip check is "bwrap runs and the store is claude", not "the driver seeded".
- Phase 6: "compared" counts families, not listings; the empty-listing `None` path has no test; the acceptEdits warning
  also fires for other write-capable permission flags.
- Phase 7: the standard flagship tier is `gemini-4-hydrogen-xhigh`; the owner's machine file uses `-high`.
  `scripts/record-mailbox-hook-fixtures.mjs` and `scripts/lib/mailbox-behaviour-v7i.mjs` still name
  `gemini-3.8-flash` (outside the footprint; backlog candidate). The machine-wide `~/.fgos/config.yaml` gemini rows
  (~:198-226) are the owner's.
- Phase 9: install.sh's own usage exit stays 2 (a separate tool); a manifest without `releaseVersion` prints
  `<release tag>`; the rollback check matches the file stem (`fgctl.sh` also matches).
- Phase 11: the review-unbindable raise does not count duplicates; `head-start.mjs` port doc still says
  `planOfHead -> { dir }`; `core/watcher/README.md` does not document `review-unbindable`.
- Changelog entries for phases 6 and 9 (user-visible: a doctor row, a load warning, a stricter hook, fgctl usage exit 4)
  belong to phase 12 (`changelog.d/**`).

## Wave 2

- Lands: seven land tickets sent at once (02:23Z) raced each other and a live land of another plan; only phase 9
  landed. `land-abandoned-writer-mismatch` means another writer's live chain holds main, not a dead one
  (supervisor answer to event 923027530bb9297a). Lands now go one ticket at a time, after `fgos git status` shows no
  pending Land.
- Phase 10 review of f0a0bc4195 (all accepted, one fix unit): raw `git checkout` in `restore_regenerated` (one-door
  census, blocker) replaced by the fgos-git port; the running-ticket check scoped to the caller's head and tied to the
  release lock; a dead-runner case; red checks inside `release run` carry log and names too; the log read line by line;
  `# TODO`/`# SKIP` skipped; spec and head-request contract updated (widened, criterion 10).
- Deferred from that review: the supervisor skill lines on `done` (core/skills/fgos-supervisor/SKILL.md :42-45 and its
  copies) wait for phase 11 to land and go with the supervision wiring follow-up; the changelog entry goes to phase 12;
  a failed TAP subtest also lists its parents' names (nit).

## Session 2026-12-07 (restarted lead)

- Resumed from tickets: the previous session ended 2026-12-06 03:37Z mid-run (phase 3 implement unit and the phase 10
  recheck fix both exit-11, phase 5 land git-timeout). No owner question was pending.
- Landed: phase 5 (0150b67dee), 11 (8632d54eae), 6 (58d082812c), 10 (3162c89b15, with the recheck fix d834385b3b and
  the nit fix 80d156b868), 3 (57ec4ec2eb). One land refused `land-target-ahead` (another lead's paths-land in flight)
  and one `land-target-changed` (my own widen landed under it); both landed on a plain retry.
- Phase 3 correction: the first unit added a flat 120 s launch window and a background renewal, never reached in
  production (HostRenewal overrides neither method), clashing with the seat-timeout life check and racing the launch's
  login copy. Review found that `refresh_ahead` already answers `fresh outside-window` before taking any account lock
  when the token outlives seat timeout + probe + margin. Reworked: lease.rs reverted; the owning test
  (`a_login_that_cannot_outlive_the_seat_...` in credentials.rs) extended with a busy-lock case; `reason_code` moved
  down from the app into `account_probe.rs` (one door; widened probes.rs and dispatch_subs/tests.rs, criterion 3).
- Phase 9 checked-tree apply (owner answer q-k3mfipgecd A): `fgctl upgrade` already reads `FGCTL_FROM`, so the apply
  argv does not change. Added recipe key `release.stage` (commands run in the check checkout after the checks, with
  `FGOS_RELEASE_STAGE_DIR`); apply gets `FGCTL_FROM` and `FGOS_RELEASE_RUN=1`; fgctl refuses a sourceless upgrade in a
  release run (`release-run-needs-source`, exit 3). Widened release.yaml, release.schema.yaml, the release-tree build
  script and test, fgctl main.rs, fetch.rs (criterion 9).
- Phase 11 wiring: HostReview::unbindable_cause asks decide for `review` (new `decide_purpose` over the private
  `decide_flow`; widened dispatch_decide.rs, criterion 11).

### Deferred findings (for the closing report)

- Phase 9: an irreversible release still applies whatever a hand-run `fgctl upgrade` resolves (staging runs only for
  reversible recipes; the recipe refuses `stage` without `reversible`). Owner addition if wanted. A failed stage reports
  `checks-failed`; no session-host-level stage test.
- Phase 10: one bad `land.regenerate.files` entry whose listing errors stops the whole restore; parent directories of
  a restored path are not checked for symlinks; no test for a mode-120000 entry.
- Phase 3: the two-method pair and background renewal were dropped, so nothing remains of them.

### Integration gate (2026-12-07)

- Gate 1 (`c-21948`, tip 57ec4ec2eb): red. `native-addon.test.mjs` SIGKILLed by the memory-cgroup OOM killer (journal
  10:31, several rustc and one claude killed), and the release-run panic test failed: its stand-in panicked on host call
  5, which phase 10's `restore_regenerated` config read moved before the checkout removal. Test fixed to trigger on the
  first host call after the checkout is gone (`450efa4f97`), every assertion kept.
- Gate 2 (`c-34870`, tip 450efa4f97): red, 924 npm failures and 54 cargo failures with one cause: phase 9's
  `release.schema.yaml` stage description was a plain YAML scalar containing "`reversible: true`", which the fgos
  config parser refuses (Python's loader accepted it, and the land gate's test subset never parsed config). It broke
  every working-tree fgos call on main from 5748c34e69 to 81186b9cc9 (about 40 minutes); the supervisor was told when
  found and when repaired. Fixed in `af4ba72fba`, landed at 81186b9cc9. Lesson for the backlog: the land gate's subset
  should parse the config standard and schema when either changes.
- Gate 3 (`c-44036`, tip 40108bd213): see the closing report.
