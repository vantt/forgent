# Iron Law after removal: 80 commits

Recorded 2026-12-26. D1–D5 of `plans/discussions/ds-kzmehkk7ru-discover-p-cxqcfeuzog/DISCUSSION.md` govern this reading.

**The one class commit in the window, `326eaa4931`, was not refused, but its executing release is unknown. fg-server had no installed release without the refusal code until 2026-12-20T04:14:16Z, after the window. That land does not prove the removal.** The three later lands below show releases without the code letting class changes through. They are outside the 80 commits and change no count.

```text
window: 80 commits, 974ceacf93 to 9cffdbd51e, after activation 2026-12-19 03:44:56 +07; ends 2026-12-19 22:27:02 +07
class met: 1 of 80 (1.2 percent)
refused iron-law-unacknowledged: 0 of 80
machines checked: fg-server2, fg-server
merge consent: unchanged by this removal; class stays high with the same paths, risk ranking and merge_consent call retained
hand-back notes: 11 read, 1 with a failing and a passing line
```

The counts use the same first-parent diff and same-crate test rule as `reports/measure-261218-1217-iron-law-before.md` beside this report. The earlier class share was 19 of 204 (9.3 percent). This is a path share, not proof of test quality or a causal effect of removal.

## Start, records and release limits

The plan's Approach fixes the start from fg-server2's completed install record `~/.local/state/fgos/installs/act_000001a28ae5b80b.json`: release `sha256:90760d011475…`, activated 2026-12-18T20:44:56.636Z (03:44:56 +07 on 19 December). The recorded reflog places `main` at `36251d5623`. Its next 80 first-parent commits run from `974ceacf93` to `9cffdbd51e` (03:45–22:27 +07).

The chain is read from `ad6fed14d1^2`: that merge made the macOS branch its first parent on 20 December. Today's first-parent chain skips these lands; its separate 3-of-80 count does not replace this window. The script's `ACTIVATED` constant is the earlier staging instant (03:43:59 +07); the plan corrects that to activation. The fixed commit window is unchanged. I did not rerun the script or read machine state.

Sources: `plans/261226-1305-iron-law-after-measure/plan.md` (Approach and Facts), both raw outputs below, and `plans/261226-1305-iron-law-after-measure/reports/evidence-fg-server-lead.md`.

- **fg-server2**, run 2026-12-26T06:12:09Z: 29 attempts, 23 landed, 1 capacity-held, 5 merge-consent-missing; no Iron Law refusal. Its 16 successful land tickets used two releases without the code. The 62,150 readable transcripts yielded one inside-window file quoting the removal changelog and one undated file from 26 December quoting a spec; neither is a land answer (plan Facts).
- **fg-server**, run 2026-12-26T07:44:44Z: 12 attempts, 11 landed, 1 merge-consent-missing; no Iron Law refusal. Its 49,110 transcripts were readable. The two unplaced files quote a question/spec on 24 December and this plan on 26 December; neither is a land answer (lead evidence).

For `fix/p-7t2jdbzscj-trust-main-checkout`, fg-server records a merge-consent refusal at 11:29:48–11:36:00 UTC and a land at 11:39:46–11:45:54 UTC on 19 December. No ticket or transcript of those calls was found, so their release is unknown. The last installed activation before them was `sha256:a664b01babab`, 18 December 12:52:54Z, `ready-degraded`, with the refusal code. The script prints only complete activations and omits it. The first installed release without the code was `sha256:e27d4d642cb7` at 20 December 04:14:16Z. Dev-host builds also ran lands that day.

The likely explanation is that the old binary read config with no `ironLaw: true` class: the project removed that key and shipped defaults set it false. In the old code Iron Law ran before merge consent, which the first attempt reached. This is **likely, not recorded fact**: an acknowledgement flag or a dev-host build without the code would leave the same records.

The lead matched these later class lands to successful tickets and checked each release binary lacked the code:

| Commit | Branch | Attempt start (UTC) | Ticket | Release |
|---|---|---|---|---|
| `d846bde21f` | `261222-1138-value-facts-intake-discover/plan` | 2026-12-23T00:58:19Z | `c-600627-1797987493653.json` | `sha256:eb6435b106e8` |
| `f550e5d586` | `261222-1138-value-facts-intake-discover/plan` | 2026-12-23T06:53:22Z | `c-667496-1798008799211.json` | `sha256:fd30f3e1731a` |
| `b43b69343e` | `free-agent-slots-per-machine/p09c` | 2026-12-24T15:32:59Z | `c-60490-1798126374690.json` | `sha256:af1243eee745` |

Contrary to D5's premise and the before report, refusals are recorded as `fgos.land.attempt` outcomes. A later measure need not search transcripts to count them. Merge-consent refusals on both machines show that refusals reach these records. Neither machine's records contain an `iron-law-unacknowledged` outcome at any time searched.

## Merge consent (D3)

Both outputs report class `iron-law` as `risk high`, with patterns `as measured`, at `f3be42cb96` and `9cffdbd51e`. The script's fixed `CLASS` list is the same at both ends; the paths, also listed in `docs/platform/human-gate/spec.md` §6, are:

```text
packages/execution/rust/src/**
packages/execution/engine/src/**
apps/fgos/src/main.rs
apps/fgos/src/wiring/backlog_door.rs
packages/work-item/rust/src/model/transition.rs
packages/work-item/rust/src/model/stage.rs
packages/workflow/rust/src/propose/classify.rs
packages/workflow/rust/src/definition/catalog.rs
packages/distribution/rust/src/bin_cache.rs
```

I read `git diff f3be42cb96 bf94bbff0a -- packages/human-gate/rust/src apps/fgos/src/wiring/human_gate.rs`:

- `risk.rs` loses the `iron_law` fields of `PathClass`, `Match` and `Risk`, `IRON_LAW_WARN`, `IronLaw`, `iron_law`, and `iron_law_matches`. `risk_of` loses only the Iron Law flag accumulation and copies. Path matching and `risk.risk_class.max(class.risk)` remain.
- `human_gate.rs` loses the Iron Law imports, `iron_law_level`, the acknowledgement argument to `land_consent`, and its Iron Law verdict/warning/refusal block, including the extra risk calculation used only for that verdict. `project_policy(root)` and `with_door(root, true, |door| door.merge_consent(subject))`, with the existing policy fallback, remain.

Thus the removal leaves merge-consent behaviour as D3 defines it: these paths still have high risk, subject to the admitted-plan footprint grant. This makes no ask-rate comparison.

## Phase reading (D4)

I read the phase tables in all four `plan.md` files, then all 19 listed reports: 15 phases in total. Eleven reports are closing/progress hand-back notes (4 land-gate, 6 Rust-run, 1 rule-unit). The three other Rust reports carry phases 5, 6 and 9; the other five files are supporting measurements/planning. Only the addon hand-back itself records both sides. The mailbox phase has a pair across its stress report and closing note, so 2 phase rows have both sides across reports.

Dates below are the first added commit's author timestamp (`git log --all --diff-filter=A --format=%aI -- <path>`): evidence of when the text was recorded, not an inferred drafting time from its filename. “Before/after” compares that date with fg-server2's activation, 2026-12-19 03:44:56 +07. In particular, the `0201` closing filename was recorded at 04:44:54, after activation. Each quoted line belongs to the named note unless another source is given. `none` means no qualifying recorded line, not that the test never ran. Environment and load reds do not count.

| Plan / phase (from its table) | Hand-back note or phase report | Recorded (+07); activation relation | Changes behaviour? | Before-change failing line | After-change passing line |
|---|---|---|---|---|---|
| 261218-1525-land-gate-failure-causes / 1: App executables and mailbox isolation | `plans/261218-1525-land-gate-failure-causes/reports/implementer-261219-0059-phase-01-closing.md`<br>Before-line source: `plans/261218-1525-land-gate-failure-causes/reports/phase-01-stress.md` (same recorded date). The closing note itself has no before line. | 2026-12-19 01:06:04 +07; before | Yes; test fixtures and shared-state race | ``state_root="/var/tmp/lp1/fgos-doctor-identity-shared-world-205393/state" exists=false err=... git-driver-io: No such file or directory`` | ``\| stress \| `phase-01-stress.md` \| \| 3,958 test runs, 0 ETXTBSY, 0 `mailbox_body`; 2 failures classified there \|`` |
| 261218-1525-land-gate-failure-causes / 2: Package executables | `plans/261218-1525-land-gate-failure-causes/reports/implementer-261218-2310-phase-02-closing.md` | 2026-12-19 01:15:47 +07; before | Yes; test script installation | none | ``\| touched tests, once, after each rebase \| 0 \| 18 groups, all green; full `head_request` binary 123/123 \|`` |
| 261218-1525-land-gate-failure-causes / 3: Immutable staged addon | `plans/261218-1525-land-gate-failure-causes/reports/implementer-261218-1927-phase-03-progress.md` | 2026-12-18 22:16:08 +07; before | Yes; launcher publication | ``\| New proof, fail first (own case, unfixed launcher) \| 1 \| `fgos.node`, `manifest.json` and `native-addon.json` replaced \|`` | ``\| Reproduction with the fix, 5 runs \| 0 x5 \| 87/87 each, 0 `digest mismatch`, the launcher recompiled and staged mid-run each time \|`` |
| 261218-1525-land-gate-failure-causes / 4: Integrate and re-measure | `plans/261218-1525-land-gate-failure-causes/reports/lead-261219-0201-closing-report.md` | 2026-12-19 04:44:54 +07; after | Yes; two fgctl test fixtures | none | ``\| own tests \| `cargo test -p fgctl` \| 0 \| 1 + 18 + 4 passed \|`` |
| 261218-2353-rust-test-run-faster / 1: CPU-s and protocol | `plans/261218-2353-rust-test-run-faster/reports/implement-261219-0642-phase-01-closing.md` | 2026-12-19 06:42:47 +07; after | Yes; run-line field | none | ``\| `cargo test -p fgos-coding -p fgos-process` \| 0 \| 151 + 100 + 85 + 51 + 11 tests \|`` |
| 261218-2353-rust-test-run-faster / 2: Every red cargo binary | `plans/261218-2353-rust-test-run-faster/reports/implement-261219-0656-phase-02-closing.md` | 2026-12-19 07:14:55 +07; after | Yes; no-fail-fast and failed-target list | none | ``\| `cargo test -p fgos-coding` \| 0 \| 100 + 153 tests; fgos-coding has no Rust dependents \|`` |
| 261218-2353-rust-test-run-faster / 3: Merge test binaries | `plans/261218-2353-rust-test-run-faster/reports/implement-261219-0852-phase-03-closing.md` | 2026-12-19 08:53:01 +07; after | No; test layout only; assertions unchanged | none | ``\| `cargo test -p fgos-supervision --no-fail-fast` \| 0 \| 16 + 299 \|`` |
| 261218-2353-rust-test-run-faster / 4: Gate compile environment | `plans/261218-2353-rust-test-run-faster/reports/implement-261219-1345-phase-04-closing.md` | 2026-12-19 13:45:49 +07; after | Yes; cargo child environment | none | ``\| `cargo test -p fgos-coding --no-fail-fast` \| 0 \| 100 + 153; the owning test fails with the env removed \|`` |
| 261218-2353-rust-test-run-faster / 5: Critical-path report | `plans/261218-2353-rust-test-run-faster/reports/critical-path.md` (measurement report; no implement hand-back note) | 2026-12-19 11:20:18 +07; after | No; measurements only | none | none |
| 261218-2353-rust-test-run-faster / 6: Lib split spike | `plans/261218-2353-rust-test-run-faster/reports/spike-fgos-lib-split.md` (measurement report; no implement hand-back note) | 2026-12-19 10:36:08 +07; after | No; experimental edit reverted | none | none |
| 261218-2353-rust-test-run-faster / 7: Local compile cache and dev profile | `plans/261218-2353-rust-test-run-faster/reports/implement-261219-1643-phase-07-closing.md` | 2026-12-19 18:29:23 +07; after | Yes; opt-in cache and profile | none | ``\| `cargo test -p fgos-coding --no-fail-fast` \| green (lib 100, `all` 155) \|`` |
| 261218-2353-rust-test-run-faster / 8: Bound concurrent cargo builds | `plans/261218-2353-rust-test-run-faster/reports/implement-261219-1605-phase-08-closing.md` | 2026-12-19 16:06:45 +07; after | Yes; build seats, jobs and run line | none | ``- `cargo test -p fgos-coding --no-fail-fast`: green (lib 100, `all` 154).`` |
| 261218-2353-rust-test-run-faster / 9: Compile-loop ladder | `plans/261218-2353-rust-test-run-faster/reports/compile-loop.md` (measurement report; no implement hand-back note) | 2026-12-19 14:44:21 +07; after | Procedure only; no runtime code | none | none |
| 261219-1050-fast-p-zzljnwthbk / 1: Rule-unit gate already fixed | `plans/261219-1050-fast-p-zzljnwthbk/reports/lead-261219-1644-rule-unit-gate-already-fixed.md` | 2026-12-19 16:44:26 +07; after | No; evidence-only closure | none | none |
| 261219-1634-fast-p-7t2jdbzscj / 1: Trust main checkout | none | none; unknown | Yes; trust-path fix | none | none |

The Rust phase 1 note says its test “fails with the field write removed”; phase 4 gives `left: None, right: Some("line-tables-only")` with the env removed. Neither says that failure was run before the change, so neither is counted as a before line. Rust phase 3 preserves test lists and reports compile savings, not a failure. The rule-unit note closes already-fixed work and its live check is refused by confinement; that refusal is not a product red/green pair. The trust-path plan has no report, even though its table lists one phase.

No hand-back recorded after activation has a qualifying before/after pair. The table distinguishes behaviour changes, test moves and measurements for the lead's step 8 notification. Missing lines are a measured result, not failure of this report.

All listed supporting reports were read: land-gate `phase-01-stress.md`, `phase-02-stress.md`, `phase-03-cause.md`, `planner-261218-1525-land-gate-failed-causes.md`; Rust-run `measure-protocol.md` (paths under the corresponding plan's `reports/`). The other 14 reports are named in the table.

## Acceptance check

criterion 1: report written at the required path; window, class share and 0-of-80 refusal share use both machines; landing on main remains the lead's step.

criterion 2: met; same high-risk paths at both ends, with only Iron Law logic removed from risk.rs and human_gate.rs as read above.

criterion 3: met; all 15 phases covered, all 19 listed reports read, exact lines or none recorded with dates and behaviour scope.

criterion 4: no refusal by a release without the code and no missing record was found; the class land's attempt records exist, while its executing release remains unknown as stated above.

## Raw outputs, whole

`plans/261226-1305-iron-law-after-measure/reports/measure-fg-server2.txt`:

```text
machine: fg-server2, run at 2026-12-26T06:12:09Z
window: 80 commits, 974ceacf93 to 9cffdbd51e, last committed 2026-12-19T15:27:02Z
class met: 1 of 80 (1.2 percent)
  326eaa4931 merge, test of the same crate: yes
class met, today's first-parent chain: 3 of 80 (3.8 percent)
  ad6fed14d1 merge, test of the same crate: yes
  51da30c487 linear, test of the same crate: no
  2479c1eb12 linear, test of the same crate: no
activations on this machine, two days before the removal to the window's end:
  2026-12-18T08:17:20.313Z, sha256:ade860a65f6a, holds the code
  2026-12-18T10:22:10.266Z, sha256:a664b01babab, holds the code
  2026-12-18T20:44:56.636Z, sha256:90760d011475, without the code
land attempts recorded here in the window: 29, {'landed': 23, 'capacity-held': 1, 'merge-consent-missing': 5}
  of branches: fix/census-regen landed, fix/census-regen merge-consent-missing, fix/changelog-fragment landed, fix/fmt-forwarder landed, fix/propose-skip-agent-worktrees landed, fix/propose-test-scan-expansion capacity-held, fix/propose-test-scan-expansion landed, fix/propose-test-scan-expansion merge-consent-missing, fix/retired-portable landed
attempts refused iron-law-unacknowledged in the window: 0
attempts refused iron-law-unacknowledged at any time: []
land tickets in the window: 16, not exit 0: 0 []
  5 by release sha256:07eed8d7f41e: the refusal code is not in its binary
  11 by release sha256:90760d011475: the refusal code is not in its binary
transcript files searched: 62150, unreadable: 0
files holding the refusal code: written inside the window 1, after it 27, unplaced 1
  inside: .fgos/assignments/head-supervisor-forgent-2235/runs/01/protected/session/-home-vantt-projects-forgent/5a86b484-0de3-46f3-9f61-8d9a0d07f308.jsonl
  unplaced: .fgos/assignments/head-planner-ds-3l4p5jn5vf-1/runs/01/protected/session/-home-vantt-projects-forgent/cf16ce8f-258c-4008-99f5-43c8bca1d59b/subagents/agent-a7d6524bd804b9afd.jsonl
class iron-law at f3be42cb96: risk high, patterns as measured
class iron-law at 9cffdbd51e: risk high, patterns as measured
consent sources the removal changed: ['apps/fgos/src/wiring/human_gate.rs', 'packages/human-gate/rust/src/risk.rs']
plans that turned done in the window: 4
  plans/261218-1525-land-gate-failure-causes: 8 reports
    plans/261218-1525-land-gate-failure-causes/reports/implementer-261218-1927-phase-03-progress.md
    plans/261218-1525-land-gate-failure-causes/reports/implementer-261218-2310-phase-02-closing.md
    plans/261218-1525-land-gate-failure-causes/reports/implementer-261219-0059-phase-01-closing.md
    plans/261218-1525-land-gate-failure-causes/reports/lead-261219-0201-closing-report.md
    plans/261218-1525-land-gate-failure-causes/reports/phase-01-stress.md
    plans/261218-1525-land-gate-failure-causes/reports/phase-02-stress.md
    plans/261218-1525-land-gate-failure-causes/reports/phase-03-cause.md
    plans/261218-1525-land-gate-failure-causes/reports/planner-261218-1525-land-gate-failed-causes.md
  plans/261218-2353-rust-test-run-faster: 10 reports
    plans/261218-2353-rust-test-run-faster/reports/compile-loop.md
    plans/261218-2353-rust-test-run-faster/reports/critical-path.md
    plans/261218-2353-rust-test-run-faster/reports/implement-261219-0642-phase-01-closing.md
    plans/261218-2353-rust-test-run-faster/reports/implement-261219-0656-phase-02-closing.md
    plans/261218-2353-rust-test-run-faster/reports/implement-261219-0852-phase-03-closing.md
    plans/261218-2353-rust-test-run-faster/reports/implement-261219-1345-phase-04-closing.md
    plans/261218-2353-rust-test-run-faster/reports/implement-261219-1605-phase-08-closing.md
    plans/261218-2353-rust-test-run-faster/reports/implement-261219-1643-phase-07-closing.md
    plans/261218-2353-rust-test-run-faster/reports/measure-protocol.md
    plans/261218-2353-rust-test-run-faster/reports/spike-fgos-lib-split.md
  plans/261219-1050-fast-p-zzljnwthbk: 1 reports
    plans/261219-1050-fast-p-zzljnwthbk/reports/lead-261219-1644-rule-unit-gate-already-fixed.md
  plans/261219-1634-fast-p-7t2jdbzscj: 0 reports
```

`plans/261226-1305-iron-law-after-measure/reports/measure-fg-server.txt`:

```text
machine: fg-server, run at 2026-12-26T07:44:44Z
window: 80 commits, 974ceacf93 to 9cffdbd51e, last committed 2026-12-19T15:27:02Z
class met: 1 of 80 (1.2 percent)
  326eaa4931 merge, test of the same crate: yes
class met, today's first-parent chain: 3 of 80 (3.8 percent)
  ad6fed14d1 merge, test of the same crate: yes
  51da30c487 linear, test of the same crate: no
  2479c1eb12 linear, test of the same crate: no
activations on this machine, two days before the removal to the window's end:
  2026-12-16T18:39:19.262Z, sha256:fb4cdf992fe8, holds the code
  2026-12-16T21:40:34.631Z, sha256:c205f3e22fa6, holds the code
  2026-12-16T23:38:38.389Z, sha256:bcd3368a2f42, holds the code
  2026-12-17T01:36:48.216Z, sha256:9b4edd62b4f4, holds the code
  2026-12-17T03:06:22.795Z, sha256:e2931189ea95, holds the code
  2026-12-17T03:37:11.009Z, sha256:daa4925a3112, holds the code
  2026-12-17T17:51:54.668Z, sha256:357b908e33f8, holds the code
  2026-12-17T23:25:54.912Z, sha256:f91ff3ecbe13, holds the code
land attempts recorded here in the window: 12, {'landed': 11, 'merge-consent-missing': 1}
  of branches: discussion/ds-qwiw5qjsjf-coding-language-toolchain-port-rust-first landed, fix/p-7t2jdbzscj-trust-main-checkout landed, fix/p-7t2jdbzscj-trust-main-checkout merge-consent-missing
attempts refused iron-law-unacknowledged in the window: 0
attempts refused iron-law-unacknowledged at any time: []
land tickets in the window: 3, not exit 0: 0 []
  1 by release sha256:a664b01babab: the refusal code is IN its binary
  2 by release unknown: binary not readable (No such file or directory)
transcript files searched: 49110, unreadable: 0
files holding the refusal code: written inside the window 0, after it 28, unplaced 2
  unplaced: .fgos/assignments/head-shaper-ds-k5lg2ryalf-1/runs/01/protected/session/-home-vantt-projects-forgent-worktrees-ds-k5lg2ryalf-discover-p-grjglnhv4p/ab797734-9b3d-476c-8e46-fbaa2b10618b.jsonl
  unplaced: .fgos/assignments/head-supervisor-forgent-301/runs/01/protected/session/-home-vantt-projects-forgent/c9904010-b92d-489e-8b0e-765258581c1f.jsonl
class iron-law at f3be42cb96: risk high, patterns as measured
class iron-law at 9cffdbd51e: risk high, patterns as measured
consent sources the removal changed: ['apps/fgos/src/wiring/human_gate.rs', 'packages/human-gate/rust/src/risk.rs']
plans that turned done in the window: 4
  plans/261218-1525-land-gate-failure-causes: 8 reports
    plans/261218-1525-land-gate-failure-causes/reports/implementer-261218-1927-phase-03-progress.md
    plans/261218-1525-land-gate-failure-causes/reports/implementer-261218-2310-phase-02-closing.md
    plans/261218-1525-land-gate-failure-causes/reports/implementer-261219-0059-phase-01-closing.md
    plans/261218-1525-land-gate-failure-causes/reports/lead-261219-0201-closing-report.md
    plans/261218-1525-land-gate-failure-causes/reports/phase-01-stress.md
    plans/261218-1525-land-gate-failure-causes/reports/phase-02-stress.md
    plans/261218-1525-land-gate-failure-causes/reports/phase-03-cause.md
    plans/261218-1525-land-gate-failure-causes/reports/planner-261218-1525-land-gate-failed-causes.md
  plans/261218-2353-rust-test-run-faster: 10 reports
    plans/261218-2353-rust-test-run-faster/reports/compile-loop.md
    plans/261218-2353-rust-test-run-faster/reports/critical-path.md
    plans/261218-2353-rust-test-run-faster/reports/implement-261219-0642-phase-01-closing.md
    plans/261218-2353-rust-test-run-faster/reports/implement-261219-0656-phase-02-closing.md
    plans/261218-2353-rust-test-run-faster/reports/implement-261219-0852-phase-03-closing.md
    plans/261218-2353-rust-test-run-faster/reports/implement-261219-1345-phase-04-closing.md
    plans/261218-2353-rust-test-run-faster/reports/implement-261219-1605-phase-08-closing.md
    plans/261218-2353-rust-test-run-faster/reports/implement-261219-1643-phase-07-closing.md
    plans/261218-2353-rust-test-run-faster/reports/measure-protocol.md
    plans/261218-2353-rust-test-run-faster/reports/spike-fgos-lib-split.md
  plans/261219-1050-fast-p-zzljnwthbk: 1 reports
    plans/261219-1050-fast-p-zzljnwthbk/reports/lead-261219-1644-rule-unit-gate-already-fixed.md
  plans/261219-1634-fast-p-7t2jdbzscj: 0 reports
```
