# Phase 12: integration report

Plan `261221-1511-one-pulse-scheduler-watcher-keeper-boundary`. Phases 01-11 were on main (phase 11 = `c4d1a5f100`);
there is no plan branch. Run 2026-12-21 from a worktree off `origin/main`.

## Method (owner's standing rules, which override the phase text)

- No `fgos release check`, no `fgos land`. "No new red of the plan's own change" is shown by running the plan's own
  tests plus the affected tests directly and comparing any red with trunk.
- The scratch work used a temporary HOME and project directory and `npm run fgos:dev` from the worktree. The real
  machine was not touched: no `doctor --fix` against the real HOME, no live systemd or launchd unit, the watcher was
  not enabled in the real project (it was enabled only in the scratch HOME's global config).

## 1. Own and affected tests

| command | result |
|---|---|
| `cargo test -p fgos-scheduler -p fgos-supervision -p fgos-distribution -p fgos-questions -p fgos-checkout` | green, 822 passed, 0 failed |
| `cargo test -p fgos --test scheduler_verbs --test supervision_verbs` | green, 2 + 58 passed |
| `cargo test -p fgos --bin fgos` | **1 red found, fixed here** (see below); 777 passed after the fix |
| `cargo test -p fgos-host-runtime` | green after the fix, 48 passed |
| `cargo fmt --all --check` | clean |
| `node --test test/setup/git-mutation-census.test.mjs` (census check) | green |
| `npm run fgos:dev -- coding authority check --all` | green |
| `npm run fgos:dev -- coding authority render --check` | no drift |
| `test/architecture.test.mjs` through a dev host | 81 pass, 1 environmental fail |

**Red found and fixed (the plan's own).** `routing::tests::every_native_flag_list_is_the_manifest_parameters_...`
failed with `keeper digest is not a manifest sub-verb`: phase 09 added the `keeper digest` verb (the `cleanup-digest`
job runs it, `KEEPER_SUBCOMMANDS = ["run", "digest"]`) but `packages/host-runtime/contracts/command-manifest.json`
listed only `run`. Fixed in this phase's commit `6fe3a7a63b` (the manifest now lists the `digest` sub-verb, with its
description and examples). This is a trunk red caused by the plan; with the fix the test is green.

**Not the plan's.** `test/architecture.test.mjs` "A4 boundary guard ..." fails with `git-addon-unavailable: addon not
shipped on this channel` because the dev host here has no activated git addon; the same test needs `fgctl init`. It
fails the same way for any change on this machine and does not touch scheduler code. The known trunk reds from the
brief (`fgos-work-item` render_roundtrip, the invocation-fault-log concurrency test, citations on other sessions'
rows) did not appear in the crates run above.

## 2. Scratch project evidence

### One unit, three old ones removed

Scratch project under a temporary HOME (project inside HOME, so it counts as a real project, not a scratch folder; the
three old units of the project were planted in `$HOME/.config/systemd/user`, the activated release was a stub):

- `fgos doctor` before the fix: `scheduler-timer` fails with "no working systemd timer (missing) for
  fgos-scheduler-1d353275 ... `fgos doctor --fix` writes it".
- `fgos doctor --fix` rendered exactly one new unit pair, `fgos-scheduler-1d353275.service` and `.timer`:
  `ExecStart=".../bin/fgos" scheduler pulse --dir "<project>"`, `KillMode=process` (a head a job started outlives the
  pulse), `OnBootSec=60`, `OnUnitActiveSec=60`, `AccuracySec=1s`.
- The scratch is cut off from the user service manager on purpose (no bus variables), so `systemctl --user
  daemon-reload` failed and the fix reported "wrote ... but enabling failed". The doctor fix removes the three old
  units only after the new one is enabled, so the planted old units stayed in this run. That step is proved by the
  owning unit test
  `timer::tests::the_fix_of_the_pulse_removes_this_projects_three_retired_units_and_doctor_fails_until_it_does`
  (ran green, injected scheduler call), and the live enable is carried as `p-st7nyijuwp` (below).
- The rows `mailbox-sync-timer`, `account-probe-timer`, `watcher-timer` no longer exist: the scratch `doctor --json`
  lists `scheduler-timer` and `stranded-timer-units` only.

### Jobs and runs

`fgos scheduler jobs` lists, in order: `presence` (60 s), `mailbox-sync` (300 s, off by default), `account-probe`
(off at interval 0), `detect` (60 s), `keep` (60 s), `cleanup-digest` (86400 s). `fgos scheduler pulse` started
`presence, detect, keep, cleanup-digest` and a second pulse seconds later started nothing (not due), so the run
record per job exists (`started` present for all four).

Two pulses record runs and one skipped run while a job holds its lock: owned and green in
`apps/fgos/tests/scheduler_verbs.rs`
`a_pulse_starts_each_due_job_once_skips_a_held_one_and_jobs_lists_the_runs`, which holds `cc-held`'s own lock, shows
the first pulse start the other two and skip `cc-held`, the second pulse start nothing new and skip `cc-held` again,
and `scheduler jobs` show `cc-held` with no last run. I did not repeat it by hand on the scratch project: that test
is the one owning proof (design principle 8).

**Seen on the scratch run, tracked:** the `presence` job fails every pulse with `unknown verb "presence"`; the verb is
row `p-yp2g5xvejt`. Until it lands nothing publishes machine presence (the watcher tick and mailbox sync no longer do),
so this is the most important leftover of the plan for any machine that runs the pulse.

## 3. Detection-to-action lag (D2 accepted lag)

30 pulses at the production cadence of 60 s (30 min wall clock) on a scratch project with the watcher on in the
scratch HOME, `watcher.defaultAction: notify`, `notifyTo: head:secretary`. One probe event
(`supervisor raise --kind coordination-help`) was raised per pulse at offsets 5-55 s after the pulse; the action time
is when the keeper's rule state records the event as notified (polled once a second); the raise time is the event's own
`ts`. The keeper's action was a refused notify (no such head in the scratch); a refused notify counts as the one
attempt, which is what the lag measures.

- Probes raised: 30; acted on: 29 (the last one was raised after the final pulse); lag measurable for 23 (the other
  six events were no longer in the queue when I read their timestamps).
- Lag from raise to keeper action, seconds: min 25.4, median 44.9, mean 60.7, p90 102.2, max 113.5.
- That is one pulse for most events and up to two for the rest. The plan accepted "up to one pulse (60 s)"; the
  measure shows 9 of 23 events beyond it. Reference: 16.8 min mean supervisor wake (phase 03 report), so the keeper
  path is an order of magnitude faster in any case.
- Cause found: the `keep` job (interval 60 s = the pulse period) started only 21 times in 30 pulses; gaps between
  starts ranged from 60 to 159 s (nine of twenty were over 100 s). The pulse reads `now` once and a job is due when `now >=
  last start + interval`, so a pulse that lands even a second before 60 s after the previous start finds the job not
  due and waits a whole pulse. My driver added a start-up jitter of about 15 s per call (the dev host copies its
  binaries every call), so the skip rate here overstates production, but the OS timer
  (`OnUnitActiveSec=60`, `AccuracySec=1s`) jitters too and the rule is a coin flip at equal intervals. Row
  `p-fatpnnyg6h`.
- Detect and keep are started by the same pulse, concurrently, so an event raised by `detect` in pulse k is first seen
  by `keep` in pulse k+1 (60 s) or k+2 (120 s when the skip above hits).

## 4. Acceptance criteria

| # | mark | evidence | status |
|---|---|---|---|
| 1 | core | `Schedule::ALL` has one member; scratch `doctor` shows one `scheduler-timer` row and a rendered unit pair (section 2); removal of three old units: the timer unit test above; golden and `mailbox.rs` doctor tests in the crates/bin runs (green) | met (live enable carried, below) |
| 2 | core | `packages/scheduler/rust/tests` and `scheduler_verbs.rs` green (sections 1, 2) | met |
| 3 | core | `packages/supervision/rust/tests/watcher.rs` green (822 crate tests) | met |
| 4 | core | `keeper.rs` tests and `supervision_verbs.rs` green; `run_tick` tending removed in phases 06-07 | met |
| 5 | core | `keeper.rs`, `sources.rs`, scheduler tests green; the scratch run shows `due` raising through the pulse (verbs test for `notBefore`) | met |
| 6 | core | `checkout.rs` and `keeper.rs` tests green | met |
| 7 | core | `keeper.rs` tests green; `keeper digest` ran on the scratch pulse ("0 finding(s) sent"); manifest gap fixed here | met |
| 8 | core | `keeper.rs` release re-check test green | met |
| 9 | debt-ok | job table contract and spec exist; project rows read from `.fgos/config.yaml` (scratch jobs read them) | met, no remainder |
| 10 | core | `authority render --check` no drift; `authority check --all` green; spec and changelog fragment (`changelog.d/261221-2000-one-pulse-scheduler-keeper.md`) present | met |

No criterion carries `[live-proof]`. The live enable of the unit on an activated release is carried anyway as one
named follow-up row, `p-st7nyijuwp`, so it is not lost.

## Named debt

No `debt-ok` remainder (criterion 9 is met).

## Follow-ups (rows)

- `p-yp2g5xvejt`: the `presence` verb the job runs (exists, now the plan's most important leftover; nothing publishes
  presence without it).
- `p-ec3huxnfpq`: `cleanup.ttlDays` doc (exists).
- `p-yqxyjvap2v`: watcher description lines (exists).
- `p-fatpnnyg6h` (new): a job whose interval equals the pulse period runs every second pulse when a pulse lands early.
- `p-st7nyijuwp` (new): live check of the one pulse unit on an activated release.
- Fixed in this phase, no row: the missing `keeper digest` manifest entry.
