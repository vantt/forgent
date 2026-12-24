---
id: ds-ngqjcbjz6k
title: "Discovery: Trunk red: supervision_verbs question-deadline test fails under load"
status: settled
source:
  - p-jsmjpfypeq
created: 2026-12-24
case: wf-run-1798103248562-fc579693
---

# Discovery: Trunk red: supervision_verbs question-deadline test fails under load

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Make both named supervision_verbs tests stable under load, changing only the test file. (1) The deadline test, now named a_keeper_run_defaults_a_due_question_once_and_a_key_of_zero_defaults_none, sets due_at = now()+5 before two `questions ask` child processes, and ask refuses a deadline that is not later than its own now. (2) plans_hold_a_ready_plan_of_another_machine_and_show_its_running_one_as_elsewhere is recorded only as failing under load and passing alone; no error text was found, so its cause must be reproduced during implementation before it is fixed.

## 4. Quyết định đã chốt

**D1**

> The deadline can follow the ask's own clock with no production change: ask without `deadline` and set watcher.questionDefaultAfterMinutes: 1 for the 'on' scene, so the deadline is askedAt + 1 minute. This is the recommended approach; it costs about 60 s of test time. The 'off' scene keeps 0.

**D2**

> A question's own `deadline` being honoured is already asserted in packages/questions/rust/tests/store_usecases.rs, so the wiring test does not need an explicit deadline.

**D3**

> No env switch or test-only branch in production code (definition of done, question 5).

**D4**

> Do not fix plans_hold by guessing: capture its failing assertion under load first.

**D5**

> The verify runs must be on the host, unconfined: under the fgOS gate plans_hold returns early (skip), so a pass there proves nothing for it. Load average above 20 is a precondition the command does not create.

## Hand-off

**Outcome (the item as written)**

> Trunk red: supervision_verbs question-deadline test fails under load
> 
> 
> # Why
> 
> apps/fgos/tests/supervision_verbs.rs a_full_tick_defaults_a_due_question_once fails even alone at load average 25: it sets a question deadline a few seconds ahead and the ask runs after it. plans_hold_a_ready_plan_of_another_machine fails under load and passes alone. Seen on branch plan/mcpf, not caused by it.
> 
> # Done when
> 
> Both tests pass in five consecutive whole-file runs of supervision_verbs at load average above 20, with the deadline expressed relative to the ask's own clock rather than wall time at setup.
> 
> # Notes
> 
> Found while landing 261218-1049-merge-consent-plan-footprint. Related flake rows: p-754tnyv3e3. Plan 261218-1525-land-gate-failure-causes may absorb it.

**Verify command**

> for i in 1 2 3 4 5; do cargo test -p fgos --test supervision_verbs || exit 1; done

**Evidence**

> apps/fgos/tests/supervision_verbs.rs:531 - due_at = now() + 5, taken before both asks
> apps/fgos/tests/supervision_verbs.rs:533 - two sequential ask_with_deadline calls, each a child fgos process
> packages/questions/rust/src/shape.rs:496 - ask refuses `deadline: must be later than now`
> packages/questions/rust/src/usecase.rs:740 - without an own deadline, the deadline is asked_at + default_after_minutes
> core/config-schema/watcher.schema.yaml:109 - questionDefaultAfterMinutes is an integer with minimum 0, so 1 is valid
> apps/fgos/tests/supervision_verbs.rs:1745 - plans_hold test; line 1746 returns early under the fgOS gate
> plans/261218-1525-land-gate-failure-causes/reports/lead-261219-0201-closing-report.md:83 - deadline test failed 5 of 20 runs under load with that refusal
> plans/261218-1049-merge-consent-plan-footprint/reports/lead-261218-1641-merge-consent-plan-footprint-closing.md:47 - plans_hold passes alone (1/1); no error text recorded

Source: p-jsmjpfypeq

discussion: settled
