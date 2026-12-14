# Closing report: stop fgOS congesting its own machine

Lead `head:lead-forgent-261213-0816-stop-s-ba776`, 2026-12-14. The plan lands once, as the integration branch
`stop-self-congestion/p08`, by the owner's order of 2026-12-14 12:30.

## What landed and where

| Phase | Where it reached main |
|---|---|
| 1 one opportunistic sync at a time | 54adcb928c (land stop-self-congestion/p01) |
| 2 provenance from retained chains | 133cb9e681, in 1ae4f7bce8 (land stop-self-congestion/p02) |
| 3 short retention for remote receipts | afdd9d1081, in 1ae4f7bce8 |
| 4 read verbs do not resolve the payload | 64bd8556b2 |
| 5 verify the release once at activation | 4dc1ad9381 |
| 6 heavy test runs queue on the full-suite lock | 99b1530094 |
| 9 a confined launch's /tmp on disk | dee0cfb63d |
| 7 the release gate seat queues | this land (c7f8320c6a, 3577e21fa0, carried in p08) |
| 8 integration, close | this land |

## The closing gate found a red that this plan caused

Phase 9 gives each launch a private `/tmp` under `$HOME/.cache/fgos-confinement/<dispatchId>/tmp`. Doctor's
confinement probes (`peer-run-hidden`, `machine-private-*`) prepared launches and never settled them, so
`test/setup/agent-wiring.test.mjs` ("init and doctor --fix write nothing in HOME outside ~/.fgos") went red on trunk
after phase 9 landed. Phase 8 fixes it on p08, with the probe files added to the footprint (widen ticket
c-6860-1797223555589, criterion 12):

- 7641d491f2, aff4a5c560: each probe puts its private `/tmp` root in its own scratch, and `settle_prepared`
  (`probes/sandbox.rs`) removes what the preparation allocated through the existing `cleanup_prepared`, pass or fail.
  The probes' `run(...)` calls are unchanged, so the Git mutation census still resolves them.
- 4e6c5373c6: the new proof `a_doctor_probe_leaves_no_private_tmp_behind_and_allocates_none_under_home`
  (`packages/execution/engine/tests/confinement_cleanup.rs`) checks the probe's own dispatch directory, not the peer
  fixture the probe plants on purpose.

## Acceptance criteria

| # | Mark | Evidence |
|---|---|---|
| 1 | core | phase 1 tests (lifecycle `sync_due: false` under a held seal; the 20-trigger burst in `test/event-store/triggers.test.mjs`), landed in 54adcb928c through the land gate |
| 2 | core | `wiring::events` test: busy seal returns `{busy: true}` before the facts, landed in 54adcb928c |
| 3 | core | `publication` and `repository_config` tests with 20 000 synthetic `remote-*` entries and a corrupt entry, 133cb9e681 |
| 4 | core | `incidents` tests: 6 h `remote-*` archive, 10-day non-remote entry kept, restore returns both, afdd9d1081 |
| 5 | core | `backlog_door` test: `backlog query ready` answers while the payload fails verification, 64bd8556b2 |
| 6 | debt-ok | met: phase 5 went ahead on q-pn42rofiwd A; `cli_tests` and `native_addon` stat-only proofs, 4dc1ad9381 |
| 7 | core | `full-suite-queue` and `run-tests` tests, 99b1530094; wording aligned to `HEAVY_CRATES` = 6 in plan.md |
| 8 | core | `head_request` tests: unset `waitSec` waits and names the holder; set `waitSec` keeps `gate-lane-busy`; marker freshness; on p08 (phase 7) |
| 9 | core, live-proof: supervisor | named follow-up below |
| 10 | core | dated 2026-12-13 entries in the event-store, git, host-invocation-routing and run-supervisor specs (the last with phase 7, in this land); `fgos authority check --all --record` passed in the closing gate with 0 new violations |
| 11 | core | closing gate c-16430-1797228345535 on tip 4e6c5373c6: rust checks green, authority check green (0 new), node red only on the trunk convention test below; no new red against trunk |
| 12 | core | phase 9 tests in `confinement_driver` and `confinement_cleanup`, dee0cfb63d; the probe leak fix above |

## Closing gate history

- c-1902-1797221629393 (tip 9cf9ab6716): the disk filled to 3 MB during the run; rust and authority results are void.
  It found the HOME red above.
- c-8611-1797223991929 (tip 7641d491f2): measured nothing; the recipe's `TMPDIR=/var/tmp/r` did not exist.
- c-11032-1797225387160 (tip 7641d491f2): HOME test green; two new reds from the fix itself (census
  `unresolved-binary` at the probe run sites, and the new test's environment), fixed in aff4a5c560.
- c-14591-1797227021396 (tip aff4a5c560): census green; the new test's last assertion counted the probe's planted peer
  fixture, fixed in 4e6c5373c6.
- c-16430-1797228345535 (tip 4e6c5373c6): no new red. Rust and authority green; node red only on the trunk convention test. This is the gate of record.

## Trunk red, not this plan's

`test/scripts/convention-conformance.test.mjs` "this repository has no blocking convention violation and no
post-cutoff naming violation" (examples `plans/backlog-archive/STR*`). This plan changes no such path. Raised for an
owner row: event 130e30a0403c18f5.

## Named follow-ups

- **Criterion 9, live proof (owner: supervisor).** After the next release activation that carries this plan: a burst
  of 20 cold read verbs leaves at most 1 `events sync --opportunistic` 3 s after; a cold `fgos backlog query ready`
  under 1 s and a cold `fgos questions list` under 2 s with no heavy job running; 24 h after activation
  `find .git/fgos/git/compacted -name 'remote-*' -mmin +1440 | wc -l` reads 0; a head's `/tmp` is on the disk
  filesystem and `Shmem` stays flat. Record the results in `reports/live-measure.md`.
- **Hardware (owner action from 2A).** Raise this machine's RAM to 64 GB or more, or add a separate machine for
  release gates.

The lead asked the secretary for one backlog row for each.

## Frictions recorded

- `release-check-runs-into-full-disk` (environment): the gate starts and runs into a full disk instead of refusing
  under the disk floor.
- `release-check-tmpdir-missing` (environment): a missing recipe `TMPDIR` reads as an ordinary red.
