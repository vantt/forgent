# The facts of a row, and the owner moving work up

For the secretary: recording a row, plan or discussion fact, or mapping an owner order onto a lever.

## The life facts of a row, and whose they are

A row's life, and the plan's or discussion's status, are facts she records as she decides them, through the door, in
the same call that decides them. Each one is an event naming her as its writer, so a wrong write is visible and is
undone by a later event, not by an edit.

| Fact | Who records it | The call |
|---|---|---|
| a new row | her, on an actionable request | `fgos backlog add --input -`, sent by `fgos-clarifying` (step 1) |
| the owner's intent | her, only the owner's own word (`fgos-secretary`, "The owner's intent") | `fgos backlog set <id> --intent discuss\|investigate\|plan`; `--intent ""` clears it |
| drop it | her | `fgos backlog set <id> --status wontfix --reason "<why>"` |
| merge two rows | her | `fgos backlog link <dup> --merged-into <kept>`, then `fgos backlog set <dup> --status wontfix --reason "merged into <kept>"` |
| pause it | her | `fgos backlog set <id> --status paused`, allowed only from `todo`, `awaiting-human`, `awaiting-approval` or `blocked`; any other source refuses `transition-not-allowed` |
| resume it | the owner, not her | `paused` → `todo` is `person-only`, and the door refuses a head `transition-not-allowed` with `condition: person-only`: she reports the resume as one line for the owner to run |
| its ceiling | her, when the order says how far it goes | `fgos backlog set <id> --ceiling <init|discover|shape|plan|execute|retrospective|cleanup>` |
| the goal list | her, from the owner's order | `fgos backlog set <goal-id> --goal-rank <n> --reviewed <YYYY-MM-DD> --active [--strategic-theme <id from plans/strategic-themes.md>]`, read back with `fgos backlog query goals` |
| a row's goal | her, after the owner approves the goal's list | `fgos backlog set <id> --goal <goal-id> --ceiling <stage>`; `--goal ""` clears it |

Every fact she writes carries `--base <version>` (the version she last read) so a write on a row that changed under her
is refused `stale-base-version` instead of silently overwriting, and `--key <stable key>` when a repeat of the same
call must not write twice. A discussion or plan opened for a row carries the row's id. The verbs, their arguments and
their refusal codes: `packages/work-item/contracts/backlog-door.v1.json`.

## The owner says "move it up": one lever, named back

There is no "push up" field or button (a hand-set priority is what P1-P3 were, and they are retired); the order is one
value order the door computes. When the owner asks in plain words to move work up, map the words by their
intent onto exactly one of the levers that already exist, do it, and tell the owner in one line which lever you used.
Ask one question only when the intent is unclear (which of the rows below is meant).

| The owner means | Lever | The call |
|---|---|---|
| do it now, before everything | P0 (expedite), one at a time, only on the owner's word | `fgos backlog set <id> --priority P0` |
| it matters because it serves goal Y | attach the row to goal Y, or change the goal's rank | `fgos backlog set <id> --goal <goal-id>`, or `--goal-rank <n>` on the goal |
| the system judged it wrong | correct the mission, tier, effort or risk fact, with the evidence | `fgos backlog set <id> --tier <v> --evidence "<why>"` (likewise `--mission`, `--effort`, `--risk`) |
| do this next | set its `ceiling`, then take it through the fast lane or a claim; the take records the deviation from the advice with why "owner order" | `fgos backlog set <id> --ceiling <stage>`, then `fgos supervisor fast-lane <id>` or `fgos backlog claim` |
| sooner, not urgent, no goal fits | propose a goal (or the nearest goal) to the owner; if the owner declines, correct the tier | the goal row above, else the tier row above |

Two signals are things you report to the owner, never act on alone: many owner orders that fall outside every goal mean
the goal set is short; many tier corrections mean the classification rubric is wrong. Read both from the recorded
deviations and the `backlog set` history.
