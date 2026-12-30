# Round 3 of phase 16: what rehearsal stage 1 found

Read first: `rehearsal-261230-1128-stage-1-result.md` (measured) and `rehearsal-261230-1150-stage-1-verdict.md` (verdict), both in
this directory of the main checkout. Code: the plan branch at `a4cc901b24`.

## A. The pin of a plan file binds (code)

Today `Pins::of` (`apps/fgos/src/wiring/backlog_host.rs`) answers the record's pin of an address, else the pin of a row it names or
cites. `plan_on_record` (`packages/supervision/rust/src/portfolio.rs`) also keeps the plan file's own `host` when neither exists,
and the old start path obeyed it. Plan `261229-1144` carries such a line and the allocator started it on another machine.

- One function answers the pin in force; it ends with the plan file's `host`. The claim door, take-over, hand-off, the sweep, the
  allocator and the words of a pin all get it from there, with no second reader. `citing_of` already reads each plan's frontmatter.
- `host` in the file is also the render of a claim. Show, from the code that renders and the code that releases, whether a claim that
  ended can leave its host in the file. If it can, that line must not pin: say which fact tells the two apart, and test it.
- A claimed or running plan keeps behaving as now; `--no-host` must still free a plan, also one whose file still holds the line
  until the next checkpoint renders it. If the record cannot tell "cleared" from "never set", report it before building around it.
- Order: record, then row, then file, as `plan_on_record` has it. A `host` that is not a machine id is refused there already.
- Tests: extend the owning proof of the pin in force, and one allocator proof that a ready plan pinned only in its file is listed on
  its machine alone and is refused to a claim from another. Show that they fail without the change.
- `domains/coding/skills/fgos-coding-planning/SKILL.md` step 3 tells planners to write the line: name
  `fgos backlog set plan:<dir> --host <machine>` instead, as `core/skills/_shared/plan-contract.md` says, and render the copies.

## B. Two causes to prove (read-only)

1. A listed planner that is never started. Board rows in `/var/tmp/allocator-rehearsal/out/vm/r2-as-is/new-board.json` and
   `r2-higher/new-board.json`, item `p-e3arjew7jh`: `next` on the machine, then `failed: cancelled`, with no start recorded.
   `old-records.json` beside them shows one start and then the round cap; `new-records.json` still shows `at-cap` of 2026-12-26.
2. The allocator step took 16.5, 19.3 and 17.9 s in 3 of 12 runs (`*-keeper-*.json`, field `steps`). Name what the step reads or
   asks more than once, and what grows with the store, from the code; say what the machine's load can and cannot explain.
