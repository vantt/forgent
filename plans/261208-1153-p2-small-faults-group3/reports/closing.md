# Closing report: small P2 faults, group 3

Branch `p2-small-faults-group3/main`, pushed for the fg-server2 land. Nothing was landed or released from the worker
machine.

## Done

- Phase 1 (p-ancvomg2vt): the commit-time syntax gate already existed on main (`f5fc3b7cc2`, `7b17906962`); this plan
  made a write that could not be checked (`node` missing or timed out) an infrastructure failure of the unit
  (`commit-failed:writes-unchecked`) instead of a policy refusal, kept `writes-unparsable` as the policy refusal, and
  documented both. The reason string differs from the plan's `syntax-invalid` wording.
- Phase 2 (p-5zmej72z2l): the plan check refuses a done plan whose closing report names a source row under
  `## Named debt` without listing it in `keepOpen`; plans created before 2026-12-09 are exempt.
- Phase 3 (p-5iq6tnsjdl): dropped, citing D1 of `ds-yf3vnbidi6`; 525 merges replayed, no conflict on hand-written source
  (`reports/overlap-disposition.md`).
- Phase 4: doctor baseline (`reports/doctor-baseline.md`).
- Phase 5: journal counts read no ledger entry body.
- Phase 6: one `ssh-keygen -l` per distinct key per process.
- Phase 7: mailbox measured; every signal was zero, so no cause and no fix (`reports/mailbox-measure.md`).

## Withdrawn

- Phase 8: its precondition is unmet. Row p-oltzcvhioi (release run and lead check share one gate seat) is still
  `proposed`, so no activated release contains it. The phase is withdrawn and p-gjurdvd6a7 stays open.

## Proof

- `cargo test --workspace --no-fail-fast`: 5 508 passed, 4 failed. All four are environment faults of the worker
  machine, none in files this plan changed: `authority_render_check_...` (model file missing under the main checkout's
  `.fgos/authority/model/`), `dispatch_explain_...` (no account available on this machine), and two tests that fail
  with `rule-owner-unknown` / "the project has no name" (the same refusal makes `npm run build:skills` fail here).
- `npm test`: not green on the worker machine, and not proved green. The first run had 118 failures in 6 682 tests; most
  were `ENOSPC` / `Disk quota exceeded` / `EIO` because root disk reached 99 % during the run. A rerun of the failing
  files (except `test/architecture.test.mjs`, whose 29 failures are the authority-model refusal above) after the disk
  was freed left 54 failures in 541: fixture builds that failed with `git-timeout` after 33 s under host load
  (`test/rust-host/fgctl-*`, `help-routes`), plus the authority-model refusals. No failing test is in a file this
  plan changed (`plan-contract-check`, git, identity, execution engine all pass). The fg-server2 land gate is the
  proof that owns green.
- `fgos release check --worktree <path>` was not run: the host was at load 20 to 110 and root disk reached 99 % during
  the build. The fg-server2 land gate is the owning run.
- The generated `plugins/fgOS/skills/_shared/plan-contract.md` is stale until `land.regenerate`, because
  `build:skills` fails on this machine.

## Named debt

- p-eiwz6yypdg: doctor is not at 12 s; the estimate is about 30 s. Remaining causes: `event-store-machine-id`,
  `delivered-not-on-trunk` and the 962 real `-Y verify` runs. Re-measure on a quiet host after release; the owner
  decides the target.
- p-whvn2fgyep: no measured cause; the live head-mail suite was not run.
- p-6rkfzc5n6i: the live suite and the cross-machine case were not run; they need a supervisor-held quiet window.
- p-gjurdvd6a7: phase 8 withdrawn (precondition unmet).

## For the supervisor

- Ask the supervisor (coordination-help) to withdraw phase 14 of `261207-1719-speed-stability-umbrella`; this report
  is authoritative for p-eiwz6yypdg.
- Separate finding: `.fgos/runtime/mailbox/sync.log` repeats `Read-only file system` event-store errors (last
  2026-11-28); a row may be worth opening.
- Disk: three Cargo target directories of this plan filled the root disk to 99 %. Their lanes are closed; reap with
  `fgos worktree targets --reap`.

## Owner choices

- The owner chose option A for phase 1 (unchecked writes are infrastructure).
- The 12 s doctor target and any mailbox fix come back to the owner as measured figures, not as questions here.
