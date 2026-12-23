# Reality gate and feasibility matrix — full mechanics

Read `plan.md`, its phase files and the discussion it names as `source` first. A plan that was never written out is not
validated: return it to `fgos-coding-planning`.

## The reality gate

Score each PASS or FAIL, each with a concrete citation (a file path, a command's real output, an existing test):

- **Mode fit** — does the plan's chosen size (its `Mode:` line, from `fgos-routing`'s flag count) match what the work
  needs, neither over- nor under-built?
- **Repo fit** — does every file, function and pattern the plan leans on exist, at the path and shape it claims?
- **Assumptions** — is every assumption the plan depends on proven by reading the real code, or flagged unproven below?
- **Smaller path** — is there an honestly smaller way to the same exit state that the plan overlooked?
- **Proof surface** — does every phase carry a real, runnable verify command, never a placeholder or a description?
- **Impact-analysis posture** — where the plan leans on blast-radius evidence, does its recorded
  `impact-analysis: inactive|degraded|full` posture match what the gate (Rule: impact-analysis-capability-gate, in
  AGENTS.md; set in .fgos/instructions/effective/rules.json) reports now
  (`fgos dispatch decide --for impact-analysis --json`)? A stale or missing posture is a FAIL, not a skip.

A FAIL on any dimension returns the plan with the dimension and reason named plainly. Never continue past a FAIL by
treating it as a minor note.

## The feasibility matrix

For every assumption the plan's risk map flagged medium or higher:
assumption | risk | proof required | evidence found | result.
Accepted evidence is a file actually read, a command actually run with its real output, an existing test result, or an
official version or doc confirmation — never "should work" or model knowledge alone. A row with no accepted evidence is
an automatic **NOT READY**. A row needing blast-radius evidence is the one exception: an `inactive` posture satisfies it
by itself (no provider means nothing to run), while `degraded` requires the gap named plainly in the result.

`READY` is a feasibility verdict, not a stage move.
