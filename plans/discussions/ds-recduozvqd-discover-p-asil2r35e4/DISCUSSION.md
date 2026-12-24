---
id: ds-recduozvqd
title: "Discovery: Trunk red: test/setup/agent-wiring.test.mjs:106 confinement probes write ~/.cache/fgos-confinement in HOME"
status: settled
source:
  - p-asil2r35e4
created: 2026-12-24
case: wf-run-1798095319327-3d82a100
---

# Discovery: Trunk red: test/setup/agent-wiring.test.mjs:106 confinement probes write ~/.cache/fgos-confinement in HOME

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Already fixed on main. Doctor's confinement probes prepared launches without settling them and left private /tmp directories under $HOME/.cache/fgos-confinement. The probes now use a scratch tempRoot and call settle_prepared, and a confinement test owns a proof of it. What is left is to run the verify command and close the row; this worker did not run it.

## 4. Quyết định đã chốt

**D1**

> No new code change: the probes clean up, and confinement_cleanup.rs proves the peer probe writes nothing into HOME.

**D2**

> Keep test/setup/agent-wiring.test.mjs as it is; it is the wiring proof that init and doctor --fix leave HOME untouched.

**D3**

> The other trunk reds named in the row's notes are outside this item.

## Hand-off

**Outcome (the item as written)**

> Trunk red: test/setup/agent-wiring.test.mjs:106 confinement probes write ~/.cache/fgos-confinement in HOME
> 
> 
> # Why
> 
> The closing gate of plan 261125-2137 phase 18 failed this Node check on a Rust-only change; it also fails at the branch point, so it is trunk red with no owner (supervisor event b4d623c25f3951e5).
> 
> # Done when
> 
> The test passes on main without writing outside its own temp directory, or its probe is moved to the test that owns confinement.
> 
> # Notes
> 
> Related trunk reds from the same event: convention-conformance.test.mjs (plans/backlog-archive STR* names, 121 post-cutoff violations) and mailbox_body.rs (event b28b7dfa72469b32); each needs its own owner row if none exists.

**Verify command**

> node scripts/run-tests.mjs test/setup/agent-wiring.test.mjs

**Evidence**

> plans/261213-0816-stop-self-congestion/reports/closing-report.md - section 'The closing gate found a red that this plan caused': the cause is the unsettled doctor probes, fixed by 7641d491f2, aff4a5c560 and 4e6c5373c6; the HOME test was green at tip 7641d491f2 and the gate on 4e6c5373c6 showed no new red
> git log - 2f4c389e75 (2026-12-14, land stop-self-congestion/p08: probe tmp leak fix); merge-base confirms 4e6c5373c6 and aff4a5c560 are ancestors of HEAD
> packages/execution/engine/src/confinement/cleanup/probes/sandbox.rs:87 - settle_prepared removes what a probe's preparation allocated
> packages/execution/engine/src/confinement/cleanup/probes/peer.rs:35 - the probe's tempRoot is in its own scratch; peer.rs:114 settles it
> packages/execution/engine/src/confinement/cleanup/probes/machine_private.rs:338 - same scratch tempRoot; machine_private.rs:440 settles it
> packages/execution/engine/tests/confinement_cleanup.rs:940 - a_doctor_probe_leaves_no_private_tmp_behind_and_allocates_none_under_home
> plans/backlog/p-4k7nx6y7yu-trunk-red-20-node-tests-fail-in-the-release-check-on-main-fgctl-init-upgrade-repair-dev-door-crash-idempotency-e2e-stage-decompose-e2e.md - the Node step passed in two release checks on 2026-12-16 (c-694087-1797390298466, c-6588-1797396995396)

Source: p-asil2r35e4

discussion: settled
