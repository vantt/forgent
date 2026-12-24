---
id: p-juwcwjf7gz
title: "Approved frame: do not spend fix rounds on infrastructure returns, one narrowed round before asking, show the rounds left (workflow frame)"
status: proposed
area: workflow
workType: task
created: 2026-12-24
createdBy: agent:claude-noyb@fg-server
---

# Why

The frame budgets fix dispatches per slice by rigor (propose/frame.rs fix_per_slice) and asks the owner when deviationsBeforeAsk is exceeded, but a fix caused by the landing branch moving or a stale generated file costs the same as a real defect, an exhausted frame always asks instead of taking one small named round, and the lead cannot read how many rounds are left. Archon splits these: returns from behind/regenerate start the builder with no limit, a returned change gets 2 starts then an exhausted judge may take one narrowed round itself, and runs show startLimits (starts, granted, used, left). Evidence: plans/reports/research-261224-1305-six-structural-differences-archon-vs-fgos.md point 5.

# Done when

1) Prove first what land/catch-up and generatedFiles do today to the frame count (unverified), and where fix_per_slice is counted. 2) A fix whose cause is the moved landing branch or a stale generated file is not counted as a fix round. 3) The guide frame can state one narrowed round to take once before asking the owner (a count in frameDefaults, narrowing only, never widening, RUL-WF-30). 4) The propose/status answer shows the fix rounds used and left. 5) One owning proof per behaviour in packages/workflow/rust; spec RUL-WF-12/30 updated.

# Notes

Owner choice of 2026-12-24: group (b) of three. A real fix still asks after the narrowed round; boundary questions never default. Risk: touches approved-frame semantics, a locked-law neighbour (RUL-WF-12), so the narrowed round needs an owner answer at approval, not a silent default.

Research evidence (2026-12-24; full text: plans/reports/research-261224-1305-six-structural-differences-archon-vs-fgos.md, point 5; also point 2):

Archon side (archon-software-factory .pack/pack.yaml, stage-check.yaml, stage-build.yaml; docs workflow-language.md, workflow-triggers.md):
- Three layers: loop {max_iterations required, on_exhausted fail|complete, until_bash|until_field}; binding.limit {name, starts, reset_on} counted per item at admission and refused at the limit with the limit name and the count used; run budget {max_work_units, max_spend_usd} checked before each attempt.
- stage-build-after-check has limit starts 2 reset_on plan. stage-build-after-host-behind (landing branch moved) and stage-build-after-host-regenerate (only a generator must rerun) have no limit, because their cost "is not a round".
- When the returned-change limit is used up, an exhausted agent (@judge, medium) reads what remains and may take ONE narrowed round itself (only what was already named) before the stage ends in an ask; grants adds exactly one start per answer to an option; runs --item --json shows startLimits {starts, granted, used, left}.
fgOS side today:
- packages/workflow/rust/src/propose/frame.rs precomputes dispatches and mutatingDispatches from the plan slices, with fix_per_slice by rigor (high and critical 1, low and standard 0), approved once by the owner; workflow start --frame k=v can only narrow (RUL-WF-12/30).
- Admission refuses frame-exhausted, seat-launch-ceiling-exceeded, frame-remaining-unknown (a write dispatch is never admitted while a count is unset), rigor-below-floor, deviation-limit-reached; runner.loops.reviewed.maxRounds 2.
- Gap: a fix caused by the landing branch moving or a stale generated file costs a fix round like a real defect; an exhausted frame always asks; the lead cannot read rounds left.
Where fgOS is already ahead: the approval-time budget per plan and frame-remaining-unknown are safer than a limit that is unbounded when forgotten.
Unverified (must be proved first, doneWhen 1): what land/catch-up and domain generatedFiles do to the frame count today, and what fix_per_slice counts when a lead fixes several times; read the land code and the proposer.
Risk: touches approved-frame semantics (RUL-WF-12), so the narrowed round needs an owner answer at approval, not a silent default.
