# Red before the fix (phase 1, steps 1 and 2)

Command, run with `apps/fgos/src/wiring/backlog_checkpoint.rs` unchanged (base `dca283cde6`):

```bash
cargo test -p fgos --test backlog_checkpoint _index
```

Result: `10 passed; 14 failed`. The 14 failures are all the new tests; the full output is in [red-run.log](red-run.log).

## Reproduction (criterion 1)

Generator index, both triggers (plan `running` in the older render; only phase 1 changed to `parked`):

```text
CheckpointRefusal { code: "checkpoint-row-invalid", detail: "item-invalid: drift-done-item-plan-running: backlog item 'p-fghijklmno' is 'done' but citing plan 'demo' is 'running'; rows: p-fghijklmno (drift-done-item-plan-running)" }
```

## What the store's index lands today

No refusal. The checkpoint lands a `done` row under a plan whose file still reads `running`.

| scene | landed | skipped, not named in warnings |
|---|---|---|
| plan `running` in the older render | the row closed and archived, the index, the third file | `plans/demo/plan.md`: `status: claim-not-held holder=null` |
| phase 1 `parked` | the same | `plans/demo/plan.md`: `phase:1: transition-not-allowed condition="reason-required" from="done" to="parked"` |
| two plans with a refused `lead` edit | both rows closed and archived | both `plan.md`: `lead: claim-not-held` |

A skipped row file (both index paths, no refusal): the plan lands `done` and its other row closes, while the skipped row's file is not landed.

## D1: the withheld and held paths

- **Held by the judge: red.** A plan the judge holds (a row that cannot close) and a second `done` plan citing one of its rows. With the generator
  the checkpoint is refused `drift-done-item-plan-running` for the shared row. With the store's index it lands the shared row `done` while the held
  plan reads `running`. Test: `a_done_plan_sharing_a_row_with_a_plan_the_judge_holds_is_held_with_it_{generator,store}_index`.
- **Withheld by the render** (a plan the store calls `done` that this checkpoint did not judge): a withheld plan closes no row of its own, so it can
  reach the refusal only when another plan closes a row it cites. That is the shared-row case above; no separate scene was built.

## Differences from the plan's scene

- A judge hold by a missing row cannot be built with the generator: it refuses `unknown-source` at every checkpoint of such a checkout. The
  generator variant holds the first plan with a `blocked` row instead; the store variant uses the missing row.
