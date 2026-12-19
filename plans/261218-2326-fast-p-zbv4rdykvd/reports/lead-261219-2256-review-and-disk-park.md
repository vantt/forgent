# Phase 1: change committed and reviewed, parked on disk before land

Lead report, 2026-12-19 22:56 (Asia/Saigon).

## What ran

- The owner logged xai in again (q-52wy2ibe2l answered B). The old case `wf-run-1797645832473-c2177364` had spent its
  last dispatch on a run refused `held-low-disk`. The lead cannot close it: its advance lock is outside the lead's
  sandbox (`lock-unavailable`). A new case `wf-run-1797695023619-a4c24974` was opened in the same approved frame
  (7 dispatches, 2 writing, rigor standard).
- In the new case, `judge-ambiguity` passed and `validate-plan` (reviewed) passed. `plan-validated` was reached with the
  owner's `validateApprove` grant.
- `implement-item` (reviewed, gemini) committed `dd8c2eb892` "test: retire three Node tests whose behaviour a Rust
  test owns" on `261218-2326-fast-p-zbv4rdykvd/plan`. The commit has 5 files and 68 deletions, exactly the slice.
  The unit then failed `held-low-disk` (19 GiB free, floor 20 GiB), so `child-verified` is unreached.
- The phase worktree had been removed twice while the plan was idle; the lead recreated it each time.

## Which Rust test owns each behaviour

- `test/cli/dispatch-operability.test.mjs` is owned by `apps/fgos/src/help.rs`:
  `the_whole_list_names_every_live_verb_with_its_effect_label` asserts that the dispatch line ends in
  `[write+external]`, and `effect_labels_cover_the_four_cases` shows that this label comes only from
  `touchesState: true, externalEffect: true`.
- `test/event-store/canonical-vectors.test.mjs` is owned by `packages/canonical-json/rust/src/lib.rs`
  `tests::shared_vectors`: it reads the same vector file with the same `rawInput` rule and also checks
  `canonical_line`. The reviewer ran it: 1 passed. The lost JavaScript `rawInput` normalisation path is addon wiring
  and out of scope; `test/git/native-load.test.mjs:106-128` still exercises the addon.
- `test/rust-host/verb-parity.test.mjs` registered no test, because `test/rust-host/parity-cases/` does not exist.

## Review dispositions (independent general-purpose reviewer on `dd8c2eb892`)

| id | severity | finding | disposition |
|---|---|---|---|
| F1 | P1 | The row's Done when asks the commit to name the owning Rust test of each behaviour; the commit has only a subject. | accepted. No door the lead holds can write a commit body: the runner writes the subject only (RUL85) and `fgos land <branch>` takes no message. The section above names the owners and lands with the plan. Whether that satisfies the row is the owner's call. |
| F2 | P3 | The parity helpers in `test/rust-host/harness.mjs` now have no consumer. | deferred: outside the 6-file footprint; opened as row `p-vie6so2ytc` (discovered from `p-zbv4rdykvd`). |
| F3 | P3 | The `files` and `tests` totals of `test/suite-baseline.json` still count the removed files. | rejected: the next baseline regeneration rewrites them, and a stale weight is harmless. |

The reviewer could not run the `help.rs` tests, because the `fgos` test binary fails to link on `ort_sys`, which is
unrelated to this change. That coverage rests on reading the code.

## What is left

The pre-land verification of `domains/coding/AGENTS.md`: rebase onto main (the branch is behind main, with no overlap
on the five paths), regenerate, run `fgos coding verify --base main`, then `fgos land`. The lead cannot write git refs,
so the rebase runs as a `fix-verify-red` unit with `--sync main`, and every unit is refused while disk is under
20 GiB. `fgos worktree targets --reap` (q-rvprcj4w7h, A) freed nothing: all 33 head targets were built within
`cleanup.ttlDays` = 5 days and are kept as `head-recent`.

Frictions recorded: `credential-provisioning-no-account-failover` and `held-low-disk-spends-frame-dispatch`.
