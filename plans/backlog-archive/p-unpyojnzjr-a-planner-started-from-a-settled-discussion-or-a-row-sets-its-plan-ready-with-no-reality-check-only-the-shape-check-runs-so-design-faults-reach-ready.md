---
id: p-unpyojnzjr
title: "A planner started from a settled discussion or a row sets its plan ready with no reality check: only the shape check runs, so design faults reach ready"
status: done
statusC: done
area: coding-pack
workType: task
source:
  - discussion:ds-wp7ibx6xtx
ceiling: execute
created: 2026-12-22
createdBy: planner:fgos-qngr@fg-server
---

# Why

The no-claimed-item path of fgos-coding-planning ends at: write the plan, run `fgos coding plan check`, land, set ready. That check reads shape only, and the path never runs fgos-coding-validating or any independent reading, although the item path of the same skill hands off to it. On 2026-12-22 plan 261222-1321-free-agent-slots-per-machine was set ready this way with every check green. Four faults surfaced only when the owner asked whether the plan still had problems: (1) the worst case of a locked formula was never replayed on data the machine already had, although a one-minute replay showed one lead seat for about a third of the time; (2) the planner added an exception to a core criterion and still wrote None under Beyond the rule; (3) a phase wrote to a machine directory that is read-only inside a sandbox, with the failure ignored in silence; (4) one phase held about 30 files and passed. The supervisor could have admitted the plan in between.

# Done when

1. The no-claimed-item path has a named step between the landed draft and ready: a reality check by a reader who did not write the plan, whose findings each get a disposition, and ready is not written before it. 2. That step's checklist covers at least the four faults: replay a formula or threshold on existing measurements and state its worst case; compare each core criterion with the source text word by word, so an exception or narrowing goes to Beyond the rule and the owner; name where every new write runs (host, head, worker sandbox) and prove that it can write there; judge phase size, not only overlap. 3. The report to the owner states the worst case and what was not checked. 4. The step is sized to the plan, so a fast-lane plan does not pay for it. 5. One owning test or skill check fails when the path loses the step.

# Notes

Asked for by the owner on 2026-12-22. Reuse fgos-coding-validating; do not add a second validator. Look at two neighbours first: p-tnzd2tweod (a confined head cannot read a question's state, so a plan with a Beyond the rule question cannot pass as ready, which pushes a planner toward writing None) and p-uo7fhtt4lg (the planner head cannot record plan defects). Files likely touched: domains/coding/skills/fgos-coding-planning/SKILL.md, domains/coding/skills/fgos-coding-validating/SKILL.md, core/skills/_shared/plan-contract.md.
