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
