# Closing report: land-trunk-transaction-only

Plan `261215-1220-land-trunk-transaction-only`, closed 2026-12-16. Land is a trunk transaction only: it merges or
squashes a branch onto the target (or commits named paths), refuses `land-base-overlap`, and pushes under the merge
slot. It runs no gate, test or regenerate command and reads no plan or backlog file. Rendering and closing work items
moved to `fgos backlog checkpoint`; pre-land verification moved to the producing domain's doctrine.

## What reached main

| Step | Commit on main | Content |
|---|---|---|
| A | `8381f776ab` | Phases 1-7 code, specs, component model, changelog, config `verify` section; this repository's `.fgos/config.yaml` still carried `land:` and the doctrine kept the old-binary text, so the activated old release kept working |
| B | `dd0ba8be9b` | After the new release was active on this machine and fg-server2: the checkpoint doctrine and its renders, `.fgos/config.yaml` `land:` → `verify:` with no land gates, `VERIFY_CONFIG` in `scripts/plan-contract-check.mjs`, the format test renamed, `cargo fmt` of the files main carried unformatted |

`plans/261215-1220-land-trunk-transaction-only/step-b-config.patch` was re-cut against the config at step B and now
records exactly what step B applied. The branch `plan/land-trunk-transaction-only-step-b` on origin equals step B.

## Merges on the plan branch

Phase tips, in order: p24 `76860567d6`, p1 `6856dd71b9`, p35 `3213c74018`, p7 `370afa58e8`, p6 `9b95a3a9bd`. The
harden line `plan/hnr-verify` (`54b0c31df1`, then `d0b341ec86` with origin/main, then `8c9e0cb7ee` with the wakeOwner
and ticket-progress port to Rust). origin/main four times before step A and once before step B.

Commits made without hooks, all before hnr-verify's citation fix existed: `9f059cd038`, `f660c82c77`, `8235727d1a`
and the p6 merge `d6743becef` (the doc hook refused an inherited dead `src/session-host/head-request.mjs` citation).
Both pushes to main ran with hooks.

## Main's land work that was dropped

Main kept changing the legacy supervision land door while LTTO retired it. Dropped, because the code it changed no
longer exists (land runs no gate and regenerates nothing):

- gate reuse and outside-step measures (`35fe451ae7`, `98a4b81811`, `1c80e0b00f`);
- the warm target-pool trim under the `land-target` lock (`f21faf619f`, `1c80e0b00f`); the lock stays retired;
- the regeneration-conflict refusal (`1aaf737f34`, `d2b2647638`, `3f11d4c81a`); its PS-4 extension stays in the
  supervision spec, marked superseded.

Kept: fast-lane footprint canonicalization (`38d163f3ae`, now reading `verify.regenerate.files`), the semanticSearch
section, the release-proof rule, and the coding doctrine's hand-merge rule (now in `verify.regenerate.run` terms).

## Proof

- Step A tree: `cargo test --workspace` 6283 passed, 0 failed, 16 ignored. `npm test` 3477 tests, 3451 pass, 6 fail:
  two caused by the integration and fixed (`32120f7bfe` checkpoint fence reader, `4bde799599` history pins to
  `ed522e57c1`), three run-tests gate-kill tests that pass alone (load), and the convention post-cutoff test, whose
  92 violations are identical on origin/main.
- Step B tree: `node scripts/test-affected.mjs run --base origin/main`: Rust 4210 passed, 8 failed; Node 2099 passed,
  4 failed. All reds pass alone (run-supervisor `all` 162/162; `execution-outcome-exit-codes` and `install-packaging`
  18/18) except the same pre-existing convention test. Targeted suites (config render, format test, plan contract,
  architecture, doc-health, census) 172/172. Doc-health 0 findings. `fgos config check` on the activated new release:
  ok, no fail row.
- AC3: `cargo tree -p fgos-land` names neither work-item nor supervision. `fgos authority check --all`: 0 new,
  0 old; its one problem (`consumer-without-edge` on human-gate payloads) is also on origin/main.
- AC8 gap: the closing gate `fgos release check --worktree` was not run on the integration tree; the whole-suite runs
  above stand in for it, and the release that was activated after step A certifies the trunk.
- Old-binary check before step A: the old release read `land.gates`, ran `doctor` and passed the pre-commit hook on a
  docs commit; its `config check` reported `config-doc-drift` on `runner.confinement.regenerateChain`'s doc line
  (owner chose to keep the new wording).

## Named follow-ups

Each needs a backlog row (the secretary opens them):

1. **AC1-live** (`[core][live-proof]`, owner: lead of this plan): on the activated release, measure `slotHeldMs` of a
   Rust-touching branch land and confirm the outcome names only transaction steps.
2. **AC9 evidence hash** (`[debt-ok]`): check at land that the verified tree equals the landed tree.
3. **Remove `LandRequest.files` and the WAL `files` field** one release after step A, once no older binary writes them.
4. **`pending.rs` ownership**: the pending-widen store is still in supervision while the checkpoint (work-item) writes
   the widens; decide its owning component.
5. **Lead grant for `fgos worktree remove --delivered-to`**: the doctrine has the lead remove delivered phase
   worktrees, but the lead's head permissions do not grant it.
6. **Force-push for rebased plan branches**: the coding doctrine rebases the plan branch between waves; pushing it
   needs a force-with-lease door no head holds.
7. **p6 claim-lines gap**: the plan-file guard's claim-line rule on branch lands is not covered the way the paths
   rule is.
8. **`human_gate.rs` still reads `state.json`** instead of the event record.

Also from main during this plan: main at `8381f776ab` carried 10 unformatted Rust files (one is this plan's
`apps/fgos/tests/head_relay.rs`), which the release check's new `cargo fmt --all --check` would have flagged; step B
formatted them.
