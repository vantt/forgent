---
id: ds-o2ol3xlgjw
title: "Discovery: Agents' own cargo calls outside the fgOS commands are not capped on the machine"
status: open
source:
  - p-2otxfl4rm2
created: 2026-12-24
case: wf-run-1798112755962-c12d2020
---

# Discovery: Agents' own cargo calls outside the fgOS commands are not capped on the machine

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The mechanism to reuse and the contention numbers are known, but the row requires an owner choice among options that each change shared shell or global config, and no recorded choice was found.

**Open: the missing point**

> Which option the owner picks: (A) a cargo wrapper on PATH that takes a build seat and sets CARGO_BUILD_JOBS, (B) a sandbox or shell rule doing the same, (C) a global CARGO_BUILD_JOBS only, which bounds jobs but takes no seat, or (D) no cap, with the reason and numbers recorded in the row. The choice should be taken together with p-ffyk4lcxxl (warn or block heavy cargo in agent shells), which touches the same agent-shell configuration.

**Evidence**

> plans/backlog/p-ffyk4lcxxl-a-shell-hook-warns-or-blocks-cargo-build-test-workspace-and-cargo-build-release-in-agent-shells.md:16 - the related row is also waiting for an owner question on changing agent-shell configuration (block, warn only, or doctrine only)
> plans/261218-2353-rust-test-run-faster/reports/implement-261219-1605-phase-08-closing.md:19 - an agent's own cargo goes through no fgOS command and gets no seat or job bound
> plans/261218-2353-rust-test-run-faster/reports/implement-261219-1605-phase-08-closing.md:61 - a narrow build beside a workspace build took 93.2 s and 233.8 s uncapped, 16.4 s and 18.7 s capped, about 15 s quiet (2 pairs)
> plans/261218-2353-rust-test-run-faster/reports/implement-261219-1605-phase-08-closing.md:57 - a workspace build alone went from 209.5 s at 24 jobs to 200.8 s at 8 jobs (median of 3, inside the spread)
> domains/coding/rust/src/test/run.rs:39 - CARGO_SLOTS is 3: one suite seat plus two build seats
> domains/coding/rust/src/test/run.rs:89 - cargo_build_jobs is available cores divided by 3 (8 on this 24-core machine)
> domains/coding/rust/src/test/run.rs:462 - full_suite_queue hands out the kernel-lock seats; FGOS_FULL_SUITE_QUEUE=off or FGOS_FULL_SUITE_QUEUE_HELD=1 skips it
> domains/coding/rust/src/cli.rs:243 - the only production caller of the queue found is coding test run, so a wrapper or shell rule would need a way to take a seat from a shell
> .claude/settings.json:141 - the project already runs PreToolUse hooks on Bash; this covers Claude Code only, not the other agent CLIs
> packages/distribution/contracts/agent-hooks.v1.json:7 - per-CLI shell settings are declared here (shellPin), a candidate place for option B
> .cargo/config.toml:1 - the repository cargo config sets only [net]; it has no jobs bound

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Agents' own cargo calls outside the fgOS commands are not capped on the machine
> 
> 
> # Why
> 
> Plan 261218-2353 phase 8 (0a9b55a09d) caps only cargo that fgOS starts (full-suite queue seats, CARGO_BUILD_JOBS = cores/3). It measured that an uncapped build next to a workspace build makes a 15 s build take 93-234 s. Agents' own cargo in their shells still runs with all cores and no seat. Options: a cargo wrapper on PATH that takes a build seat and sets CARGO_BUILD_JOBS; a sandbox or shell rule doing the same; or a global CARGO_BUILD_JOBS. Each changes shared shell or global config, so it needs its own owner question.
> 
> # Done when
> 
> The owner has chosen an option, and a raw cargo test typed in an agent shell either takes a seat of the full-suite queue with a bounded job count, or the row records why not, with measured numbers.
> 
> # Notes
> 
> Debt-ok criterion 3 of phase 8. Related: p-ffyk4lcxxl (hook on workspace and release builds in agent shells). Source: plans/261218-2353-rust-test-run-faster/reports/implement-261219-1605-phase-08-closing.md.

**Open point**

> Which option the owner picks: (A) a cargo wrapper on PATH that takes a build seat and sets CARGO_BUILD_JOBS, (B) a sandbox or shell rule doing the same, (C) a global CARGO_BUILD_JOBS only, which bounds jobs but takes no seat, or (D) no cap, with the reason and numbers recorded in the row. The choice should be taken together with p-ffyk4lcxxl (warn or block heavy cargo in agent shells), which touches the same agent-shell configuration.

Source: p-2otxfl4rm2
