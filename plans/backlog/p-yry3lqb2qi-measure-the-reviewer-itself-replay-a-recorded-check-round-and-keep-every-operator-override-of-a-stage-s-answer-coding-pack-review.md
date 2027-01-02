---
id: p-yry3lqb2qi
title: "Measure the reviewer itself: replay a recorded check round and keep every operator override of a stage's answer (coding pack, review)"
status: proposed
area: coding
workType: task
created: 2026-12-24
createdBy: agent:claude-noyb@fg-server
---

# Why

fgOS has no number for how right its review is, so a change to review-item, its seats or the evidence shape (rows p-dwkqrwng6e and p-fitrhijwu5 closed) cannot be judged except by feel. Archon's evals folder (archon-software-factory evals/README.md, eval-round.yaml, eval-review.yaml, eval-review-case.yaml, read 2026-12-24) measures its own stages: eval-review runs the pack's review on stored builds keyed return or approve and scores the verdict, including that a finding names the keyed defect; eval-round replays any recorded check round and gives two verdicts, one on a fresh review and one on the review as recorded, so a change to the verdict alone is visible while the other reports stay the recorded ones; models/ replays past rounds on other models; rounds/ counts what the judging agents cost per round and how often their output was refused; overrules/ records every time an operator did something other than what a stage returned; drain/ backtests the backlog ordering against what maintainers then ordered. Scripts run in a scratch clone whose origin is a local mirror so a run can never push to a real repository, and a results folder keeps baselines (date, models, pack commit, score).

# Done when

1) Decide first, with evidence, whether the measurement is worth it now: count how often a review verdict in the last 60 days was overturned (a later review, a revert, an owner override) from the ledger and from plans/*/reports; if the overturn rate is under a stated threshold, close the row with the number. 2) If it is worth it, the smallest door: a recorded review round (its inputs and claim) can be replayed with the current review-item task-spec and seat, in a scratch clone that cannot push, producing the fresh verdict next to the recorded one; one owning proof; results kept as dated baselines. 3) A single append-only record of every time the owner or a head did something other than the verdict returned (reuse the event store and the friction door, no new store). 4) Cost per review round and the share of review output the admission shape check refused (already counted by evidence_gaps) are read from existing records, not a new counter.

# Notes

Order position 7 of 7: not urgent, do it only when review reliability becomes a real problem or after p-dwkqrwng6e changes the review shape, so there is a before and an after to compare. Research: plans/reports/research-261224-1305-six-structural-differences-archon-vs-fgos.md and plans/reports/research-261224-1208-archon-refresh-vs-fgos.md section 4 (learning 11). RUL104 (better, not bigger): this adds nothing unless the overturn count shows a real problem, hence doneWhen 1 is a gate. Unverified: where the data for an overturn count lives (ledger, run results, supervisor events) and whether recorded review rounds keep their full inputs.

## Distillery evidence (added 2026-12-25)

Pinned at archon-software-factory@97958297ad02; the lessons are in `docs/distillery/lessons/` (source `archon-software-factory`, status candidate, none decided).

- `operator-overrule-log-measures-the-reviewer`: evals/overrules/README.md#L1-L14 (what the stage returned, what was done instead, why, run id, model, round, prompt hash; kinds scope, wrong, better fix, policy, taste), evals/README.md#L67-L73 (overrules are the source of new cases).
- `measure-a-stage-by-replaying-the-real-stage-on-recorded-cases`: eval-review-case/eval-review-case.yaml#L20-L48 and #L62-L101 (the real stage runs per case in its own worktree; a hash of prompt and policy marks a new baseline), eval-round/eval-round.yaml#L3-L7 and #L37-L81 (replay twice: fresh review and review as recorded, to isolate a change to the verdict), evals/review/README.md#L9-L11 (score both directions: return the flawed, approve the sound), evals/review/archon/README.md#L3-L12 (cases our own checks passed and a later check found faulty; each verdict marked ran or read).
- `backtest-an-admission-or-drain-against-what-maintainers-did`: evals/drain/README.md#L3-L14 and evals/admit/README.md#L11-L13 (labels come from what happened, not from opinion; read-only by default).
- `review-finding-carries-evidence-kind-cost-to-leave-and-if-wrong` and `verdict-sorts-each-finding-inside-caused-or-beside-the-item`: review/review.yaml#L50-L77, verdict/commands/verdict.md#L25-L39. Relates to the review-contract row `p-dwkqrwng6e`, not to this row's scope.

Measured numbers in the source: models were chosen from a bench of 20 replayed check rounds (one model returned 18 of 20, the other 6), see .pack/models/recommended.yaml#L12-L20. The agents that inventoried these areas reported the behaviour; this row's own gate (count the overturn rate first) is unchanged.
