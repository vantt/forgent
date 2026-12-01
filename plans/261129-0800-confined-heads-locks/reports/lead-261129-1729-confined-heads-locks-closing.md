# Closing report: confined heads never need the owner because of a lock or a read-only state path

Date: 2026-11-29. Lead: `head:lead-forgent-261129-0800-confin-c6b5f`. Plan status: `done`.

## Outcome

All seven phases are closed. Six landed code; phase 6 closed as named debt under its own gate (AC4 is `[debt-ok]`).
The full gate is green on the integrated tree.

## Full gate (definition of done, L5)

`fgos release check --worktree /home/vantt/projects/forgent-worktrees/261129-0800-confined-heads-locks-p07gate`,
ticket `c-1757-1795946611520`, tip `5e317646fd` (main after every phase land and the live-check report),
10:03:31Z to 10:29:09Z: **green**. `npm test -- --test-concurrency=6` exit 0; `cargo test --workspace` exit 0.

The probe lead's own gate ticket `c-6700-1795943635363` could not be read after the probe head was stopped
(`ticket-unknown` for this role), so the gate was run again here.

## Acceptance criteria

| # | Mark | Result | Evidence |
|---|---|---|---|
| 1 | core | Met | `rg -n "lock-acquire-unavailable" --glob '!plans/**'` returns nothing; holder-lock and merge tests are inside the green gate. |
| 2 | core | Met | Phase 5 (land `293a28a86b`), [busy-waits.md](busy-waits.md); live check (a) in [live-check.md](live-check.md). |
| 3 | core | Met | Phase 2, [read-verbs-read-only.md](read-verbs-read-only.md); live check (b). |
| 4 | debt-ok | Debt | [mailbox-socket-debt.md](mailbox-socket-debt.md): plan 261124-1853 is not `done`. |
| 5 | core | Met | Phase 3, [write-git-unavailable-diagnosis.md](write-git-unavailable-diagnosis.md). |
| 6 | core | Met | [live-check.md](live-check.md) checks (a), (b) and (d), each with its ticket or question id. |
| 7 | core | Met | `rg -n "lock-busy\|lock-unavailable"` shows the handling line in all four skill sources. `test/setup/skill-wrappers.test.mjs` (the `.agents/skills` drift guard) passed inside the gate, and the four `plugins/fgOS/skills` copies match `.agents/skills` apart from the generated header. `npm run build:skills` could not run from this lead's cage (read-only worktree for the addon build); the drift guard is the owning proof of the same claim. |
| 8 | core | Met | Phase 4, [own-verbs.md](own-verbs.md); live check (c). |

## Named debt (for the secretary to open as backlog rows)

1. **Mailbox behind the socket (AC4).** Remainder and gate in [mailbox-socket-debt.md](mailbox-socket-debt.md);
   runs once plan 261124-1853-confinement-to-rust is `done`.
2. **`questions answer` meets the event-store lock as `event-store-lock-timeout` after 5 s**, neither ticketed nor
   named `lock-busy`. Owner: `packages/event-store`, outside this footprint. Source: [busy-waits.md](busy-waits.md).
3. **A `session write` whose publish-time merge-slot wait (30 s) expires leaves its file written**, and the next
   write is refused `write-path-dirty`. Predates this plan. Source: [busy-waits.md](busy-waits.md).

Already tracked, not new debt: the argv window's `ask` from a confined head is refused `ref-invalid` on its own
`case:head-window-*` ref. That is backlog row p-lerdf5mjjp; the live-check evidence is in
[live-check.md](live-check.md).

## Backlog rows to close (secretary)

p-btxvtb34u3, p-mqflawmhp6, p-5a6z5fuoq2, p-dbh2oykqk5, with this report and [live-check.md](live-check.md) as
evidence.

## Cleanup (supervisor)

- Worktree `/home/vantt/projects/forgent-worktrees/261129-0800-confined-heads-locks-p07gate`, branch
  `confined-heads-locks/p07gate`: gate-only, no commits beyond main `5e317646fd`. Remove with
  `fgos worktree remove --delivered-to main`.
- No unmerged branches or dirty worktrees remain from this lead.
