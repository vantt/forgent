# Closing report: a provider stop moves the fallback walk on

Lead: `head:lead-forgent-261201-1536-provid-2b20f`. Date: 2026-12-02.

## Outcome

All five phases are done; the full gate is green on main at `a3ef77809b`. A worker stopped by its provider (quota, credits) on an exit-0 run now settles
`provider-limit`, commits nothing, quarantines the account with cause `quota`, and walks on to the next candidate
when it changed no files. `fgos dispatch explain` binds through the live lease overlay and the one account
readiness rule, so it names the candidate the live walk takes. An API-key pi login no longer prints the
misleading refresh-ahead `unexpected-shape` line.

The live run of this plan reproduced the defect chain before the fix reached the installed release: two fix
units on 2026-12-02 (`unit-run-1796169453395-da945ed5`, `unit-run-1796169650457-e0fed076`) lost both gemini
accounts to `provider-limit`, then fell to deepseek/thehive, which ended exit 11 with
`credential refresh-ahead ... skipped (unexpected-shape)`, while explain named claude as the next candidate.

## Landed commits (main)

| Phase | Commit | What |
|---|---|---|
| 1 | `a312eb7561` | Exit-0 run with no outbox result is read for a provider stop, from the agent's own stdout error event only; trailing settle events are skipped; a 402 or out-of-credits is `usage-limit`. |
| 2 | `2a6cc391ce` | An unclaimed provider stop beats an inferred pass in settlement evidence. |
| 3 | `2ab271c7a4` | Explain binds over the shared `with_lease_overlay` builder; one readiness rule `account_unready` in `packages/seat-binding/rust/src/rank.rs`; `accounts_of` and the config-only explain wrapper deleted. |
| 4 | `e25b9d5f8d` | Pi `auth.json` with no `oauth` entry is `unsupported-layout` in Rust and in the Node twin; `expiry.v1.json` re-recorded by `test/golden-recorders/credentials.recorder.mjs`. |
| 5 | `becd6ce688` | Specs (agent-protocol, runner, unit-run-result, agent-confinement) and changelog fragment. |

Footprint widened twice through `fgos supervisor widen`: phase 4 by `packages/execution/contracts/credentials/expiry.v1.json`
(criterion 4, `c336573cf1`), phase 3 by `packages/seat-binding/rust/src/rank.rs` and
`packages/execution/rust/tests/golden_bind.rs` (criterion 3, `a582213083`).

## Acceptance criteria

1. **Met.** Proof: `direct_vectors` (pi vector `blocked-usage-limit-openrouter-402-before-agent-settled`), the
   in-module test `exit_zero_direct_run_reads_provider_stop_unless_outbox_has_result` in
   `packages/run-supervisor/rust/src/supervise.rs` (runs without bwrap; also proves an exit-0 stderr quota wording
   yields no reason) and the wiring case in `supervise_lifecycle.rs` (needs bwrap; the original `dclean` case is
   kept unchanged).
2. **Met as reworded by the owner** (q-to4ckshwnb, option A). With changed files the walk stops as
   `partial-writes` (no commit, account quarantined); with no changed files the next attempt binds `1-fb1`. Proof:
   the new cases in `packages/execution/engine/tests/unit_run.rs` and
   `an_unclaimed_provider_stop_beats_an_inferred_pass_on_exit_zero` in `tests/settlement.rs`.
3. **Met.** Proof: `explain_capability_and_live_walk_skip_a_quarantined_pool_alike` in `tests/planning.rs`
   (asserts the live bind's second binding equals explain's `walk[1]`), the wiring check in
   `cli_tests dispatch_explain_lays_out_the_binding_of_a_capability_and_starts_no_node` (no Node started);
   `rg -n "fn accounts_of" packages/execution` is empty. Posture measured: `writes: []` and a written path give
   the same walk order for `code:implement`, so explain keeps its posture.
4. **Met.** Proof: `tests/credentials.rs` (vector `pi-no-oauth-entry` now `unsupported-layout`,
   `refresh_ahead_leaves_an_api_key_pi_login_alone_and_still_flags_a_broken_oauth_entry`,
   `pi_auth_json_without_any_oauth_entry_is_unsupported_layout`). Node twin: reached only by tests and the golden
   recorder (no live `src`/`bin` entry); it now follows the same rule, and
   `test/runner/provider-credential-renewal.test.mjs` passed in the phase 4 land gate.
5. **Named debt (debt-ok).** pi exposes no launch flag that caps `max_tokens` (checked in `pi --help` and its CLI
   argument parser, pi v1.3.0), so `transport/provider_adapter.rs` is unchanged. The bound lives in the account's
   own `models.json`, which is the owner's file. The remainder stays on p-h4iivn52op (the backlog door refused a
   new row as its near-duplicate): bound a pi seat's `max_tokens` by the seat's output budget once pi offers a
   launch flag, or document the `models.json` setting per account.
6. **Met.** Specs and changelog landed (`becd6ce688`); full gate green at `a3ef77809b` (run 4 below).

## Gate

`fgos release check --worktree <phase 5 worktree>` at tip `1dfe4fcd4a`:

- Run 1 (`c-22486-1796172077034`): `cargo test --workspace` green; `npm test` 6623 of 6651 tests passed, 1
  failed: `test/scripts/test-select-mutate.test.mjs:364` ("a real mutant (m-edit-1) ..."), `cargo build -p fgos`
  exit 101 inside the test's own detached worktree. The same test failed in 5 of 15 full gates across other plans
  between 2026-12-01 21:51 and 2026-12-02 08:07, including a supervisor gate before this plan landed code. Opened
  as backlog row p-3rynn6ad5a.
- Run 2 (`c-26691-1796173678212`): same tip. `npm test` red on the same mutation test, this time with its cause
  visible: `Disk quota exceeded (os error 122)` while compiling its mutation checkout under `TMPDIR=/tmp/r`
  (likely cause for p-3rynn6ad5a too). `cargo test --workspace` red on one test,
  `packages/run-supervisor/rust/tests/head_request.rs`
  `a_busy_write_that_never_frees_settles_failed_with_the_last_holder_after_the_backed_off_schedule` (merge-slot
  backoff timing; a file this plan did not touch; green in run 1 on the same tip and in the 14 earlier gates
  checked).
- Run 3 (`c-29868-1796175208494`): same tip. `cargo test --workspace` green. `npm test` 6622 of 6651 passed, 2
  failed, both on `Disk quota exceeded` under `TMPDIR=/tmp/r` (the mutation test, and
  `test/runner/loop.test.mjs:2394`, which failed writing worktree provisioning state).

Verdict: every red across the three runs is the gate's temp quota or one timing test in a file this plan did not
touch; `cargo test --workspace` is green on the integrated tip twice. Criterion 6 is not yet proved by one fully
green run, so phase 5 is parked on that proof only: the docs and changelog landed (`becd6ce688`), and the plan
closes when one `fgos release check` on main at or after `becd6ce688` is green after the `/tmp/r` quota is
cleared (supervisor).

- Run 4 (`c-34447-1796178699273`), after the supervisor cleared `/tmp` (12G free, two stale test-run dirs
  removed): tip `a3ef77809b` (main), `npm test` exit 0 and `cargo test --workspace` exit 0, `green: true`.

## Review findings and dispositions

Reviews by independent subagents on each branch diff against its phase file.

- Phase 1: stderr wordings were read on exit 0 (accepted, fixed: exit 0 reads only the stdout error event);
  `dclean` input had been changed to dodge that (accepted, restored); duplicate outbox vector (accepted, dropped);
  hand-built `direct:blocked:` string duplicating `Outcome::receipt_reason` (accepted, fixed).
- Phase 2: rule widened to `paused-limit` and `blocked` (accepted, narrowed to `provider-limit`); duplicate
  settlement test (accepted, removed); repeated bind closure (accepted, shared); the commit, quarantine and walk
  assertions already held before the evidence change because `derive_outcome` checks the provider failure first
  (rejected as a defect: the change makes recorded facts consistent, and phase 1 supplies the receipt reason).
- Phase 3: per-account usability was a second copy of the `rank.rs` rule (accepted, one function now); config-only
  explain wrapper (accepted, deleted); test halves not tied together (accepted, tied); format and cli_tests trim
  (accepted). Remaining, non-blocking: explain treats an account view that fails to parse into `AccountFacts` as
  usable (fail-open); the planning test covers the real shape.
- Phase 4: test special-cased a frozen vector with a phase-naming comment (accepted, vector re-recorded through
  the recorder); Node twin left unchanged although the recorder reads it (accepted, updated).

## Backlog rows to close (for the secretary)

Close p-kxvb3kyj6s, p-2gucjbaqev and p-n7k252st2o: each Done-when is met by the criteria above. Keep
p-h4iivn52op open, narrowed to its second defect (`max_tokens`, criterion 5's named debt); its first defect (the
402 ends the walk) is fixed.

## Cleanup

The land door removed all five phase worktrees. The gate-only worktree
`/home/vantt/projects/forgent-worktrees/261201-1536-provider-stop-moves-the-walk-on-p05` (branch
`provider-stop-moves-the-walk-on/p05-gate`, no commits beyond main `a3ef77809b`) is handed to the supervisor for
`fgos worktree remove --delivered-to main`.

## Unresolved

None.
