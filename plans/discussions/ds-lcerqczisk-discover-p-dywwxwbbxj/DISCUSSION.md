---
id: ds-lcerqczisk
title: "Discovery: A machine pin that stands only in a plan's own file is not shown by backlog show, and the silent-pin notice names a command that does not remove it"
status: settled
source:
  - p-dywwxwbbxj
created: 2027-01-02
case: wf-run-1798877970033-c6488acf
---

# Discovery: A machine pin that stands only in a plan's own file is not shown by backlog show, and the silent-pin notice names a command that does not remove it

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Two faults remain. (1) The allocator's silent-pin notice always says `fgos backlog set <id> --no-host`, even when the pin stands only in plan.md. (2) `backlog show` of a bare row adds no placement when the only pin is in its plan's file. The third, a render removing a hand-written host line, no longer happens on main.

## 4. Quyết định đã chốt

**D1**

> Notice: for a pin written in a plan's file, say to remove the `host:` line of plans/<dir>/plan.md, as the placement words already do. The planner picks whether the fact goes into the allocation snapshot item (with its contract JSON) or the app layer words the notice.

**D2**

> Bare-row show: fix the display check (`concerns`) so it finds the row's live plan, reusing `answered` as the board survey does. Do not widen `Pins::in_force` for bare rows, which would also change what claims are refused.

**D3**

> Third criterion: no behaviour change. At most extend the owning render test with a plan file that carries a hand-written host line.

**D4**

> Correct the stale sentence in docs/platform/supervision/spec.md (Placement) that says a claim renders lead, host and base into the file and a later render removes them, and the matching doc comment on `written_in_file`.

## Hand-off

**Outcome (the item as written)**

> A machine pin that stands only in a plan's own file is not shown by backlog show, and the silent-pin notice names a command that does not remove it
> 
> 
> # Why
> 
> A reviewer of the allocator plan left three small faults open. A person who follows the notice runs --no-host, and the pin stays because it stands in plan.md.
> 
> # Done when
> 
> The silent-pin notice names the line in plan.md for a pin that stands there; backlog show of a bare row shows a pin that stands only in its plan's file; a render without a claim keeps a hand-written host line.
> 
> # Notes
> 
> From the review of 018c830254 (unit-run-1798714799683-d5eeeb8c), findings marked defer.

**Verify command**

> cargo test -p fgos --test backlog_door && cargo test -p fgos-supervision --test allocator && cargo test -p fgos-work-item --test render

**Evidence**

> packages/supervision/rust/src/allocator/assign.rs:220-230 - silent_pin always names `fgos backlog set {pinned} --no-host`
> apps/fgos/src/wiring/allocator/items.rs:144 - a pin written only in plan.md reaches Item.pin through pin_of, with no mark of where it is written
> apps/fgos/src/wiring/allocator/words.rs:248-254 - the placement words already name the plan.md line for such a pin
> apps/fgos/src/wiring/allocator/words.rs:48-55 - concerns asks Pins::of for the address as given, then only the allocation ledger
> apps/fgos/src/wiring/backlog_host.rs:2447-2453 - written_in_file returns None for any address without the `plan:` prefix, so a bare row id finds no file pin
> apps/fgos/src/wiring/backlog_host.rs:2835-2839 - show adds placement only when concerns answers true
> apps/fgos/src/wiring/allocator/board.rs:149-158 - the survey already maps each item to its live plan's written pin
> packages/work-item/rust/src/render/artifact.rs:227-249 - render_artifact writes only an end status and leaves a host line as it is (changed by 4def3f9ba1; at 018c830254 it removed claim lines the record did not hold)
> packages/work-item/rust/tests/render/artifact.rs:43-53 - a test asserts a claimed discussion with a hand-written host line renders unchanged
> apps/fgos/tests/backlog_door.rs:5073-5093 - existing proof of the placement words for a file-only pin, the place to extend for bare-row show

Source: p-dywwxwbbxj

discussion: settled
