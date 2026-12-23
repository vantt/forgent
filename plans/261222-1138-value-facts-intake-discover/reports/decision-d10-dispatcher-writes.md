# D10: the dispatching session writes effort and risk

Owner answer, 2026-12-22, question q-lq3qxp5gkp: option C, "the dispatching session writes, the model is not asked".

- **Why it came up.** Phase 1 proved that a confined discover worker cannot write the event store (`fgos choose` and `fgos backlog set` both need it) and is not governed by the head permission table, so D9 could not work as planned.
- **Decision.** A dispatched discover returns effort and risk with evidence; the session that dispatched it writes them with `fgos backlog set`. Exploring writes in its own session. `fgos choose` is not used for effort and risk.
- **Replaces.** D9 (no grant is added) and D5 for effort and risk. D5 stays for mission and tier at intake.
- **Not chosen.** A: the same, with the model asked and `choose` granted to lead, shaper and planner. B: a write path for workers. D (recommended by the lead): the runner writes at settle.
- **Accepted cost.** A dispatcher that skips the write leaves the row without effort and risk, and the model's trust is not measured for these two facts.
- **Criterion 4** is read as: discover ends a clear verdict with effort and risk, which its dispatcher writes; an unclear verdict writes none.
- **Criterion 2 is unchanged**: `row-effort` and `row-risk` keep their options, although after phase 7 nothing in this plan asks them. The closing report names this.

`plan.md` carries the decision once phase 2 is committed: changing it earlier makes the validation of the open cases stale.
