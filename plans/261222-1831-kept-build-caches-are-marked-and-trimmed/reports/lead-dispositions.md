# Dispositions of review and validation findings

Decisions here refine the phase briefs; an implementer follows them.

## Run frame

The owner chose option A of `q-enb4imwo32` in the lead's chat on 2026-12-22 22:51 (+07): one case, at most 14 runs, 6 of
them writing. Case `wf-run-1797954749872-e5debf7b`. The owner granted
`validateApprove` the same evening (`fgos gate require` answers `granted`).

## Ambiguity pass (unit-run-1797954758178-538b0a17)

| Finding | Disposition |
|---|---|
| The run frame is still open | rejected: approved, see above |
| Below the disk floor a symlink to a tagged cache loses entries through the link | accepted. Confirmed by reading `trim_to_budget_and_floor` and `size_of`. Phase 1 step 2 and its test now say that a symlinked cache is never trimmed |
| Phase 2 does not say what follows when the wiring test skips itself everywhere | accepted. It must run outside a sandbox before the land |

## Validation pass 1 (unit-run-1797954824202-0e827a0a, settled `findings`; producer READY WITH CONSTRAINTS, reviewer pass, red team findings)

| Finding | Disposition |
|---|---|
| The producer's claim has no `assessment.verdict` | accepted: a defect of the claim, not of the plan; the rerun must carry it |
| The claim says GitNexus is unavailable | accepted. `fgos dispatch decide --for impact-analysis` answers `in-process` and present, but `gitnexus status` says stale (index of 2026-11-30, commit e877495, far behind HEAD). The posture is Degraded, and the callers below come from `rg` on the current code |
| Head caches already get the tag when they are mounted (`resolver.rs:720`) | accepted as a fact plan.md leaves out. It changes nothing: seat and release caches are still created without it, and the shared trim marks every kind |
| The authority map is not evidenced | rejected. `fgos coding authority locate` searches words, it does not judge a map; `fgos coding authority check --all` gives 0 violations and every changed function already lives in the component the map names |
| The wiring test skips itself under confinement | already settled above: it must run outside a sandbox before the land |

Callers, by `rg` on the current code:

- `trim_shared_to_budget_and_floor`: only `trim_land_target`.
- `trim_land_target`: `worktree.rs` (targets answer, worktree remove) and `sweep_targets`.
- `sweep_targets`: only `tend_disk`. `trim_json`: only `trim_land_target`. `mark_head_dir`: only `reap`.
- `in_use_by_process`: `trim_land_target` and the target listing that `reap` uses, so the wider in-use rule also keeps a
  lane or head target from being reaped while cargo runs its tests. That is the wanted direction.

Every caller is inside the plan's footprint.

## Validation pass 2 (unit-run-1797955458266-de217986, settled `findings`; producer pass, reviewer and red team findings)

Each finding was checked against the code before it was decided.

| Finding | Disposition |
|---|---|
| A relative `CARGO_TARGET_DIR` is compared without the cargo process's own working directory | accepted. `ProcView.cwd` exists for it. Phase 1 steps 4 and 6; a needed but unreadable `cwd` counts as in use |
| A cargo started by hand in a unit worktree uses the seat cache through `.cargo/config.toml`, without the variable, and is unseen between test binaries and in the doc-test step | accepted. `point_cargo_at_seat_target` writes that file. Phase 1 steps 4 and 6 now cover it, and the risk in plan.md is restated |
| A symlinked cache over budget is measured as the link, so no event names it | accepted. Phase 1 step 3 measures the directory it points to |
| The phase 1 slice check does not compile `apps/fgos` | accepted. `cargo check -p fgos --all-targets` added to the phase and to `slices.json` |
| No cache is trimmed on a non-Unix host, so criterion 1 does not hold there | rejected as a change to make. `in_use_by_process` answers in use there on purpose, because nothing can be judged idle; criterion 1 speaks of an idle cache. The outcome's third part covers it: the cache is marked, kept and named. plan.md now states the limit |

The owner's grant covers the write paths, which are unchanged; `fgos gate require` still answers `granted`.

## Validation pass 3 (unit-run-1797956571634-4cf25fc9, never settled: its runner died during round 2; ticket `runner-gone`)

Not usable as a verdict. Five of its six seats wrote a result: producer pass twice, first reviewer pass, red team and second
reviewer findings, both the same one.

| Finding | Disposition |
|---|---|
| The unreadable-`cwd` proof calls a private function from `tests/targets.rs`, which is a separate crate | accepted, confirmed by reading `tests/all.rs` and `tests/targets.rs`. That one test moves to a `#[cfg(test)]` module in `src/targets.rs`, the pattern other files of the crate use; phase 1 step 6 and criterion 2's test line say so. No behaviour or write path changes |

## Validation pass 4 (unit-run-1797958343553-6e58e459, never settled: the host rebooted at 2026-12-22 23:57 (+07); ticket `runner-gone`)

Producer, reviewer and red team each wrote `pass` in round 1 with no finding, but the run has no settled verdict, so it is not
used as one. The same validation is run again.

## Validation pass 5 (unit-run-1797959218475-e07ae4c5, settled `pass`)

Producer, reviewer and red team each passed the corrected plan with no finding. This is the independent recheck of the accepted
findings of passes 1 to 3. Phase 1 started after it, on ticket `c-6027-1797959483955`.

## Phase 1 (commits da29ccd7ca and c08425503c on the plan branch)

The first run (unit-run-1797959486921-b160f3a7) settled `blocked`. Its reviewer passed the code; the only finding was that a
commit exists. Rejected: the runner makes that commit by design, and the lead's brief wrongly said not to commit.

A separate review of the diff gave five findings, all confirmed by reading the code:

| Finding | Disposition |
|---|---|
| Measuring a cache fails when a build removes a file during the walk, so a busy cache answers `failed` without a size | accepted, fixed in c08425503c |
| A `cargo` replaced while it runs is not recognised | accepted, fixed in c08425503c |
| A `target-dir` value that is not a JSON string makes a cache in use read as idle | accepted, fixed in c08425503c: it counts as in use |
| No test proves that the nearest cargo config wins | accepted, fixed in c08425503c |
| A marker written on a full disk stays empty for good (`write_cachedir_tag`) | deferred: older flaw in `packages/git`, row `p-vt3mvsap3e` |

Recheck: unit-run-1797960692022-81c6d4a6 settled `pass`, reviewer and red team without a finding. The test for the first
finding covers the rule for one missing entry, not a removal in the middle of a real walk.

Affected tests, c08425503c against the commit before the phase (945d674b3a), each in its own scratch clone in the lead's sandbox:

| Suite | Before | After | New failures |
|---|---|---|---|
| Node, 103 files (24 heavy ones deferred by the selection) | 830 pass, 9 fail | 830 pass, 9 fail | none, same names |
| Rust, `fgctl`, `fgos`, `fgos-distribution`, `fgos-event-store` | same 27 failures | 1942 pass, 27 fail | none, same names |

The runs used `FGOS_FULL_SUITE_QUEUE=off` and `ORT_LIB_PATH`, because a head's sandbox can neither take the queue lock nor link
the `fgos` test binary without them.

## Phase 2 (commits c19bd247fa and 63ddc7d3cf)

| Finding | Disposition |
|---|---|
| Built-in reviewer: the wiring test skipped, so criterion 3 is not evidenced (unit-run-1797961506784-25c5003a, settled `blocked`) | accepted as expected; proven outside the sandbox by the closing gate |
| Separate review: the wiring test fails when midnight UTC falls between its two keeper runs | accepted, fixed in 63ddc7d3cf; unit-run-1797962679086-9160505a settled `pass`, reviewer and red team without a finding |
