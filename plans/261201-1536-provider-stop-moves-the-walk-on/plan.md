---
contract: plan-v1
title: "A provider stop moves the fallback walk on: a quota or credit stop is read even when the agent exits 0, never commits a partial result, quarantines the account, and dispatch explain shows the same next candidate the live walk takes"
description: "Step 3 of the order of all work (D4 of ds-mqxkeqf44j, ring cause 10, provider fallback and credentials): the run supervisor reads the provider's stop signal on an exit-0 run with no outbox result, the agent protocol finds a 402 or quota error that a trailing settle event hides, a provider stop beats an inferred pass so the runner commits nothing, dispatch explain binds through the live walk's own account view and lease overlay, and refresh-ahead treats an API-key login as a layout it does not renew instead of an unexpected shape."
status: running
priority: P1
blockedBy: []
base: 5744c96897033479c7ca146e2c3be4f3d4128e9f
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/scan-ring.md
  - p-2gucjbaqev
  - p-n7k252st2o
  - p-h4iivn52op
  - p-kxvb3kyj6s
created: 2026-12-01
footprint:
  - plans/261201-1536-provider-stop-moves-the-walk-on/**
  - packages/run-supervisor/rust/src/supervise.rs
  - packages/run-supervisor/rust/tests/supervise_lifecycle.rs
  - packages/agent-protocol/rust/src/direct/mod.rs
  - packages/agent-protocol/rust/tests/direct_vectors.rs
  - packages/agent-protocol/contracts/fixtures/direct/pi/vectors.json
  - packages/execution/engine/src/steps/settle_attempt.rs
  - packages/execution/engine/src/settlement/evidence.rs
  - packages/execution/engine/src/settlement/pipeline.rs
  - packages/execution/engine/tests/settlement.rs
  - packages/execution/engine/tests/unit_run.rs
  - packages/execution/rust/src/explain.rs
  - packages/execution/rust/src/accounts.rs
  - packages/execution/engine/src/planning/bind_facade.rs
  - packages/execution/engine/tests/planning.rs
  - apps/fgos/src/wiring/dispatch_decide.rs
  - apps/fgos/src/wiring/unit_run_host/accounts.rs
  - apps/fgos/tests/cli_tests.rs
  - packages/execution/engine/src/credentials/layout.rs
  - packages/execution/engine/src/credentials/renew.rs
  - packages/execution/engine/src/assignment_runner/lease.rs
  - packages/execution/engine/tests/credentials.rs
  - packages/execution/engine/src/transport/provider_adapter.rs
  - packages/execution/engine/tests/transport.rs
  - src/runner/dispatch/provider-credential-renewal.mjs
  - test/runner/provider-credential-renewal.test.mjs
  - docs/platform/agent-protocol/spec.md
  - docs/platform/runner/spec.md
  - docs/platform/runner/contracts/unit-run-result.md
  - docs/platform/agent-confinement/spec.md
  - changelog.d/261201-1536-provider-stop-moves-the-walk-on.md
  - packages/execution/contracts/credentials/expiry.v1.json
  - packages/seat-binding/rust/src/rank.rs
  - packages/execution/rust/tests/golden_bind.rs
lead: head:lead-forgent-261201-1536-provid-2b20f
host: fg-server2-jdp2bv
---

# A provider stop moves the fallback walk on

Mode: standard. Step 3 ("provider fallback and credentials") of the order of all work, D4 of
`plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md`; ring cause 10 of `scan-ring.md`
(28 help events; 0940 incident 509412def3e450ce; 0840 run notes; 0833 phase 11 smoke test), uncovered until now.
`plans/standing-orders.md` (2026-11-30 evening) keeps it in step 3 beside `261201-1240-land-judges-only-what-it-writes`.
The plan passes the contract check and stays `draft` only until step 3's lane comes (at most two lanes at once);
then it is set `ready` with no other change.

## Outcome

When a worker's provider stops it (quota, credits, login), the unit settles as a provider limit, the account is
quarantined, nothing it half-wrote is committed, and the walk tries the next candidate: the same one
`fgos dispatch explain` names. Today four defects in one chain stop that:

1. **An exit-0 stop is never read.** `packages/run-supervisor/rust/src/supervise.rs` `direct_reason` reads the
   provider's signal only when the agent's exit code is non-zero (`.filter(|code| *code != 0 && ...)`). A pi seat
   that gets OpenRouter `402` ends with `{"type":"agent_settled"}` and exit 0, so the receipt carries no
   `direct:blocked:*` reason (p-h4iivn52op: 4 of 5 keeper reviews). In addition
   `packages/agent-protocol/rust/src/direct/mod.rs` `last_error_message`/`last_event_stop` read only the last
   JSON event, which a trailing `agent_settled` hides, and a 402 seen there maps to `ProviderError` (cause
   `provider`, never quarantined by `accounts/fault.rs` `classify_fault`) while the same 402 on stderr maps to
   `UsageLimit` (`is_quota_limit`, `out_of_credits`).
2. **A stopped worker's partial writes are committed.** With no receipt reason, `settlement/evidence.rs` turns
   an exit-0, no-claim, files-changed attempt into `("completed","inferred","pass")`, and
   `unit_run/run.rs` commits a `pass` round's declared writes (p-kxvb3kyj6s). With no changed files it settles
   `infra-no-report` (exit 11), and `run.rs` `after_attempt` ends the walk on anything but `provider-limit`
   (p-h4iivn52op, p-n7k252st2o's exit 11).
3. **explain and the live walk disagree.** `packages/execution/rust/src/explain.rs` `explain_capability` binds
   with `walk: &NULL, account_state: None` (no lease or quarantine overlay) and judges accounts with its own
   `accounts_of` (disabled or no login store), while the live walk binds through `bind_facade` with the host's
   `LeaseOverlay` (`apps/fgos/src/wiring/unit_run_host/accounts.rs`) and the bind's own `account_view`
   (`packages/execution/rust/src/accounts.rs`). So explain listed claude next while the live walk took
   deepseek/thehive (p-2gucjbaqev, unit run `unit-run-1796002866479-9373ed91`).
4. **Refresh-ahead calls an API-key login an unexpected shape.** `credentials/layout.rs` `PiAuthJson` needs an
   `oauth` entry with `expires`; an OpenRouter/thehive pi login is an API key, so every launch prints
   `credential refresh-ahead ... skipped (unexpected-shape)` (`assignment_runner/lease.rs`) although nothing is
   wrong and the launch goes on. The line misled the 261122-1950 closing report into naming it the cause of the
   exit 11 (p-n7k252st2o); the run evidence shows exit 0 then `infra-no-report` (defect 2).

After this plan: (1) the run supervisor reads the provider's stop on any run with no outbox result, exit 0
included, and the agent protocol finds the last error event before a settle event and classifies a 402 or
out-of-credits as `usage-limit`; (2) a provider stop beats an inferred pass, so the round settles
`provider-limit`, commits nothing, quarantines the account (existing `classify_fault`, cause `quota`) and the
walk moves on; (3) explain binds through the same overlay and the same `account_view` as the live walk, and
`accounts_of` is deleted; (4) an API-key pi login answers `skipped (unsupported-layout)` and prints nothing.

p-n7k252st2o's Done-when has two branches ("falls back to a working executor without a hand `--provider`, or the
refresh-ahead shape fault is fixed"). This plan delivers the first through items 1-3 and removes the false
signal of the second through item 4. Decided here and reported, not asked (product-priority-order, priority 2).

## Acceptance criteria

1. [core] A pi run that ends with a 402 error event followed by `agent_settled`, exit 0 and no outbox result,
   gets the receipt reason `direct:blocked:usage-limit`; the same stream with an outbox result keeps the outbox
   result. Proof: `cargo test -p fgos-agent-protocol --test direct_vectors` (a recorded exit-0 402 pi vector
   with a trailing settle event, in `packages/agent-protocol/contracts/fixtures/direct/pi/vectors.json`) and
   `cargo test -p fgos-run-supervisor --test supervise_lifecycle` (receipt reason on an exit-0 run).
2. [core] A worker stopped by a quota limit with exit 0, no claim and changed files inside its `writes`
   settles `provider-limit` (exit 10) with cause `quota`; the runner makes no commit; the account is quarantined;
   the walk stops as `partial-writes` (existing rule: no seat runs on top of another seat's half-done work).
   With no changed files the next attempt binds the next candidate. (Reworded by owner answer q-to4ckshwnb,
   option A, 2026-12-02.) Proof: `cargo test -p fgos-execution-engine --test unit_run`
   (one test beside `a_round_commits_only_the_declared_writes_and_leaves_the_rest`) and
   `cargo test -p fgos-execution-engine --test settlement`.
3. [core] `fgos dispatch explain --for <capability>` and the live fallback walk take candidate order and account
   usability from one function: with one pool's only account quarantined in the lease overlay, explain marks it
   unusable and names the same next candidate the live walk binds. `explain.rs` `accounts_of` no longer exists
   (`rg -n "fn accounts_of" packages/execution` empty). Proof: `cargo test -p fgos-execution-engine --test planning`
   and `cargo test -p fgos --test cli_tests dispatch_explain`.
4. [core] Refresh-ahead on a pi login whose `auth.json` holds API-key entries and no `oauth` entry answers
   `skipped` with code `unsupported-layout` and prints no line; an `oauth` entry with no numeric `expires` still
   answers `unexpected-shape`. Proof: `cargo test -p fgos-execution-engine --test credentials`; the Node twin
   `src/runner/dispatch/provider-credential-renewal.mjs` follows the same rule if any live import still reaches
   it (`node --test test/runner/provider-credential-renewal.test.mjs`), else is left unchanged and named in the
   closing report.
5. [debt-ok] A pi seat's `max_tokens` request is bounded by the seat's output budget, not the model's context
   window (p-h4iivn52op second defect). fgOS sets no `max_tokens` today; pi takes it from `models.json`, which is
   copied from the account's own login store. Met only if pi has a launch flag for it that
   `transport/provider_adapter.rs` can pass; otherwise recorded as named debt in the closing report (the account
   file is the owner's, not the plan's).
6. [core] The specs say what changed and a changelog fragment exists; the full gate passes on the integrated
   tree: `fgos release check --worktree <path>` (`npm test` and `cargo test --workspace`).

## Non-goals

- Topping up the OpenRouter balance or editing any account's `models.json` or `auth.json` (owner's).
- Changing the ranking, lease or quarantine algorithm (RUL106); only what reaches it changes.
- A walk that continues after `infra-no-report`: an exit-0 run with no report and no provider stop is still a
  real failure of that seat, not a provider limit.
- A new outcome, exit code, receipt reason or `explain` flag: `usage-limit`, `provider-limit` (10) and the
  `direct:blocked:*` reasons exist.
- p-3jtwwzchjl (pi stream events counted as output), p-hzzcgzhrv6 (refresh-ahead spending a live seat's token),
  p-cufo443yoe (blank keeper wake): same paths, different causes, their own rows.
- The 10 MB `output-limit` named in ring cause 10: no row cites it as a fallback defect; if a phase meets it,
  the lead records it as a finding for a row, not a fix here.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| A provider stop is read on an exit-0 run with no outbox result | `run-supervisor` | Same `direct_reason`, one filter narrowed; the receipt contract is unchanged (`run-supervisor/receipt.v1`). |
| The last error event before a settle event is the provider's signal; a 402 is `usage-limit` | `agent-protocol` | Same `classify`; stdout and stderr give one answer for one 402. No new reason. |
| A provider stop beats an inferred pass | `execution-core` | Rule in settlement (`settle_attempt.rs`, `evidence.rs`); the commit gate in `run.rs` is unchanged and stays the one place that commits. |
| explain and the live walk share one account view and overlay | `executor-model` | survivor: `packages/execution/rust/src/accounts.rs` `account_view` with the host's `LeaseOverlay`; retired: `packages/execution/rust/src/explain.rs` `accounts_of`. |
| An API-key pi login is a layout refresh-ahead does not renew | `execution-core` | Same `credentials/layout.rs` read; `unsupported-layout` already exists and is already quiet in `lease.rs`. |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [A provider stop is read on an exit-0 run](phase-01-provider-stop-read-on-exit-zero.md) | - | packages/run-supervisor/rust/src/supervise.rs, packages/run-supervisor/rust/tests/supervise_lifecycle.rs, packages/agent-protocol/rust/src/direct/mod.rs, packages/agent-protocol/rust/tests/direct_vectors.rs, packages/agent-protocol/contracts/fixtures/direct/pi/vectors.json | 1 | done |
| 2 | [A provider stop commits nothing and moves the walk on](phase-02-provider-stop-commits-nothing.md) | - | packages/execution/engine/src/steps/settle_attempt.rs, packages/execution/engine/src/settlement/evidence.rs, packages/execution/engine/src/settlement/pipeline.rs, packages/execution/engine/tests/settlement.rs, packages/execution/engine/tests/unit_run.rs | 1 | done |
| 3 | [explain binds like the live walk](phase-03-explain-binds-like-the-live-walk.md) | - | packages/execution/rust/src/explain.rs, packages/execution/rust/src/accounts.rs, packages/execution/engine/src/planning/bind_facade.rs, packages/execution/engine/tests/planning.rs, apps/fgos/src/wiring/dispatch_decide.rs, apps/fgos/src/wiring/unit_run_host/accounts.rs, apps/fgos/tests/cli_tests.rs, `packages/seat-binding/rust/src/rank.rs`, `packages/execution/rust/tests/golden_bind.rs` | 1 | done |
| 4 | [Refresh-ahead leaves an API-key login alone](phase-04-refresh-ahead-api-key-login.md) | - | packages/execution/engine/src/credentials/layout.rs, packages/execution/engine/src/credentials/renew.rs, packages/execution/engine/src/assignment_runner/lease.rs, packages/execution/engine/tests/credentials.rs, packages/execution/engine/src/transport/provider_adapter.rs, packages/execution/engine/tests/transport.rs, src/runner/dispatch/provider-credential-renewal.mjs, test/runner/provider-credential-renewal.test.mjs, `packages/execution/contracts/credentials/expiry.v1.json` | 1 | done |
| 5 | [Specs, changelog and the full gate](phase-05-specs-changelog-and-gate.md) | 1, 2, 3, 4 | docs/platform/agent-protocol/spec.md, docs/platform/runner/spec.md, docs/platform/runner/contracts/unit-run-result.md, docs/platform/agent-confinement/spec.md, changelog.d/261201-1536-provider-stop-moves-the-walk-on.md, plans/261201-1536-provider-stop-moves-the-walk-on/reports/** | 2 | parked |

Checked with `node scripts/plan-contract-check.mjs --plan plans/261201-1536-provider-stop-moves-the-walk-on` and
`fgos resource-check --plan plans/261201-1536-provider-stop-moves-the-walk-on`. Phases 1-4 own disjoint files and
run at once. Phase 2 does not wait on phase 1: its tests feed the receipt reason (`direct:blocked:usage-limit`)
that phase 1 makes real, so each half is proved at its own layer and the integration phase proves them together.
Cross-plan overlap (warnings, met at land): `261124-1853-confinement-to-rust` and
`261201-1157-one-release-gate-per-machine-and-no-leftover-checkouts` also list paths under `packages/execution`
or `packages/run-supervisor`.

Capability of every phase: `code:implement` (phase 5's gate run is the lead's host step).

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None. No grant, trust boundary, config key, component or decision kind changes. Quarantining an account that
answered 402 uses the existing `classify_fault` path with cause `quota` (temporary, clears on its own); no
account file is written. Each phase is a narrowing or a merge of existing code with a one-commit revert.

### Split
Split by component (run supervisor and agent protocol; settlement; bind and explain; credentials) into four
parallel phases plus one integration phase that carries the specs and the full gate; one land per phase, no
staged releases, because each change is small, tested at its own layer and reverts with one commit.

## Owner questions

None. Every choice is settled by the backlog rows' Done-when lines and the run evidence: the 402 maps to
`usage-limit` because the row asks for quarantine and `provider-error` never quarantines; `max_tokens` is
`debt-ok` because the only place that sets it is the owner's account file.

## Risks and rollback

- **An exit-0 run that finished well is read as a provider stop.** Phase 1 reads the stop only when there is no
  outbox result (a result in the outbox always wins, unchanged), and only from an error event, never from a
  normal final event. Proof point at validating: the existing exit-0 success vectors in
  `direct_vectors` and `supervise_lifecycle` stay green with no reason.
- **A worker that finished its work and then hit the quota loses a good commit.** A `done` claim still wins
  (`provider_stop_of(receipt, claimed)` returns `None` when claimed, unchanged); only an unclaimed, inferred pass
  yields to the stop. Medium risk: proof point at validating is the claimed-and-stopped case in phase 2's test.
- **explain output changes for leads and goldens.** Explain now shows live quarantine; `cli_tests`
  `dispatch_explain_lays_out_the_binding_of_a_capability_and_starts_no_node` is updated in phase 3, and explain
  still starts no Node.
- **Rollback.** Each phase is one squash commit on main; `git revert <sha>` restores the old behaviour of that
  layer alone. No state, config or account file is migrated.

## Outstanding questions

None
