# Scope of p-hecwym7yp7: why it left the fast lane, and what a full plan can reuse

The row is not a fast-lane change. `fgos supervisor widen` (ticket c-4604-1797923109128) refused
`fast-lane-not-small`: `packages/questions/contracts/questions-input.v1.json` matches a guarded path
(`**/contracts/**`). The list also held 11 code paths against a limit of 6. No worktree, case or code change exists.

## What the code does today (read at 6c0ac6e85f)

- The machine is already recorded: `Asker.machine` in `packages/questions/rust/src/record.rs`, filled by the door from
  the caller. It is an Identity machine id such as `fg-server2-jdp2bv`.
- `apps/fgos/src/wiring/questions.rs` drops it from the owner's view: `question_row` emits only the asker's handle and
  roles, `question_line` prints no asker at all, and `show_text` prints the handle (which ends in `@fg-server2`) but not
  the machine. `show --json` carries the full record.
- The gateway dashboard reads the list row (`apps/fgos-gateway/web/src/api/types.ts`) and shows no asker
  (`screens/NeedsAnswer.tsx`).
- No rule in `packages/questions/rust/src/shape.rs` looks at commands inside an option.

## Files the change needs

| Path | Why |
|---|---|
| `packages/questions/contracts/questions-input.v1.json` (guarded) | the rule authority of `ask`: the command rule is stated here |
| `packages/questions/rust/src/shape.rs`, `usecase.rs` | extend the existing shape check; `ask` holds the caller's machine |
| `packages/questions/rust/tests/store_usecases.rs` | owning tests of the shape check |
| `apps/fgos/src/wiring/questions.rs` | list row, list line and show, with its in-file tests |
| `apps/fgos-gateway/web/src/api/types.ts`, `screens/NeedsAnswer.tsx`, `NeedsAnswer.test.tsx` | the dashboard is also a surface that shows questions |
| `core/skills/_shared/owner-communication.md` | the same rule for chat messages; skill renders follow by regeneration |
| `docs/platform/questions/spec.md`, one `changelog.d/` file | the settled fact and the user-visible change |

## Points the planner must settle

1. **Fill or refuse.** The row allows both. Programs also write questions with commands in their options
   (`packages/run-supervisor/rust/src/head_request.rs`, `ask_owner`: "The owner has `<argv>` run"), so a refusal would
   break them unless they change in the same plan. Filling would keep them working, but a command meant for another
   machine must not be filled with the asker's.
2. **How a command and a machine are recognised.** Options are free text. `q-d27ivr34tp` says "In a terminal on
   fg-server2 run: ..."; `q-udi7prtqbc` says only "in your terminal, at the repo root". A name match needs word
   boundaries, because `fg-server` is a prefix of `fg-server2`. `fgos_identity::presence::known_machines` lists this
   machine and the pinned ones; the questions crate reaches it only through its `Facts` port. A separate structured
   field for the command is the alternative; it would also change the event payload contract, and older releases skip
   events with unknown fields (spec section 5.1).
