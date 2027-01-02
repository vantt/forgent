# Rehearsal stage 1: the lead's verdict (2026-12-30)

**Not passed.** Stage 2 does not start. The branch is fixed first, then the rehearsal starts again at stage 0, as
`release-rehearsal.md` says for a stop condition. Measured result: `rehearsal-261230-1128-stage-1-result.md`.

## 1. A pin that only the plan file holds is lost (confirmed, a defect of the branch)

- Checked on the real store: `fgos backlog show plan:261229-1144-on-demand-observer` holds no `host`; its `plan.md` says
  `host: fg-server-sqs7es`. It is the only open `ready` plan with this gap today; four running plans and one draft have it too.
- The old path folds the record over the file (`plan_on_record`, `packages/supervision/rust/src/portfolio.rs`): the file's `host`
  stays when neither the record nor a cited row pins. `Pins::of` (`apps/fgos/src/wiring/backlog_host.rs`) reads only the record and
  the cited rows. The claim door, take-over, the sweep and the allocator all ask `Pins`, so all of them miss such a pin.
- Source of such lines: step 3 of `fgos-coding-planning` tells the planner to write `host` in the file, while
  `plan-contract.md` says it is a fact written with `fgos backlog set plan:<dir> --host`.
- Answer to question 1 of the result: fix the code, not only this one record. The pin in force ends with the plan file's own
  `host`, in the one function every door asks, for a plan no claim holds. The fix must check that a `host` rendered from an
  ended claim does not become a pin. The planning skill then names the command instead of the line.

## 2. Allocator step over 15 s (pass condition not met, cause open)

3 of 12 runs without a hold took 16.5, 19.3 and 17.9 s; the other nine took 6.0 to 11.9 s. Answer to question 2: the limit is not
relaxed for the virtual machine. The host was loaded (21 to 34 on 24 CPUs at 11:17), which may explain it but does not prove it.
The next round records the load beside each run and measures the parts of the step.

## 3. A listed planner that is never started (cause open)

`discussion:ds-so2h4lo3zf-discover-p-e3arjew7jh` was listed for the machine (`most-room`, status `next`) after the as-is runs and
ended `failed: cancelled` in the higher-limit runs; `new` recorded no start for it, while `old` tried once and stopped at its
round cap. `cancelled` is what the seat writes when an entry listed ahead is no longer chosen
(`packages/supervision/rust/src/allocator/assign.rs`). Why the keeper did not start it before that is not known, so the answer to
question 3 is: not shown to be expected. It needs its cause before the next round.

## 4. What passed

Store complete after the upgrade, way back and forward twice, no allocation event under `refs/fgos/events`, no item listed twice,
a `no-new` hold stopping new claims.

## 5. Corrections of the recipe for the next round

- Each copy gets its own origin, made from the same untouched mirror.
- The run needs a machine with no other fgOS process: the virtual machine replaces `box`.
- `p-xtoff5w3za` (running entry, no board row) and the three `unknown-item` plans are checked against a fresh clone.
