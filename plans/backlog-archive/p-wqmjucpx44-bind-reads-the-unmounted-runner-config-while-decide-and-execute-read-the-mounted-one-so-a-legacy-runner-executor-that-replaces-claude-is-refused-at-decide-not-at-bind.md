---
id: p-wqmjucpx44
title: Bind reads the unmounted runner config while decide and execute read the mounted one, so a legacy runner.executor that replaces claude is refused at decide, not at bind
status: done
priority: P2
area: execution-core
created: 2026-12-03
createdBy: lead:fgos-4u7n@fg-server2
---

# Why

packages/execution/engine/src/unit_run/run.rs:1280 binds over configSnapshot.runner (bind.rs:584 family_keyed, :558 launch_view_of), while execute.rs:414, decide.rs:734 and session_attempt.rs:405 read with_default_executor, which replaces the claude entry's invocations with the mounted <program>-cli when the default command is not claude (executor_model.rs:234-241). Bind can therefore pin an invocation (claude-cli-bwrap) that resolve never sees. The mounted-only fallback removed by 946c4542f3 (row p-zxtqzvrpy3) used to hide this; found by plan 261204-0028 tier 5 phase 9 when three Node fixtures failed.

# Done when

Bind and resolve read one mounted view of the runner config, so a seat whose only candidate is a legacy runner.executor that replaced claude is refused by name at bind (or binds the mounted invocation), with one owning proof at the bind layer.

# Notes

Diagnosis trace kept in plans/261204-0028-tier-5-execution-seat-binding-executor-model/reports/ (lead notes). Fixture side fixed in phase 9 (loop-worker-fixture.helper.mjs keys coding:discover).

Plan 261205-1653 (2026-12-07): landed in a6b200fdab; bind reads the runner config through with_default_executor, as decide does.
