# Live check (phase 7, step 4)

All four checks pass. One refusal seen during the check belongs to an existing backlog row (p-lerdf5mjjp), not to
this plan; see "The `case:head-window-*` refusal" below.

Release under test: `sha256:02d807bb`, activated by lead:SUPERVISOR from main `d41f2d74fc` (event
`044d490af9339b61`). It holds phases 1-7. Probes ran on 2026-11-29 between 16:09 and 16:17 (+07). The raw notes
are in [live-check-supervisor-evidence.md](live-check-supervisor-evidence.md), read through `fgos session read`.

Probe lead: `head:lead-forgent-261129-0800-confined-hea` (handle worker-6eu4). The name `probe-confined-locks`
was refused because a lead name must be a prefix of a plan directory that is not done, so the probe ran under the
plan's 32-character prefix. Probe secretary: `head:secretary-probe-confined-locks` (handle claude-6wbw). The
supervisor stopped both with `fgos session stop` at about 16:17.

## Results

| Check | Command | Ticket or id | Result |
|---|---|---|---|
| (a) a write against a held merge slot waits and lands | two `fgos land --paths ...` at 09:13:05Z while the supervisor landed the slot holder (`a3b78ca698`, `b8d359fd8b`, `6608fa1989`; ticket `c-3142751-1795943434741`) | lands A and B | **Pass.** Both answered with a ticket and settled `done`: A at 09:13:20Z, B at 09:13:31Z after A's merge, so B queued behind the held slot. |
| (b) read verbs under read-only `.fgos` write nothing | `fgos questions`, `fgos questions show <id>` | - | **Pass.** Nothing on stderr; nothing written. |
| (c) own verbs of a fresh head | `fgos supervisor raise`, `fgos friction record`, plain `fgos slots` | event `ffc28c98bc304e36` | **Pass.** `raise` and `friction record` accepted (p-dbh2oykqk5). `fgos slots` with no `--dir` reached the argv window, which answered `ask` for a lead (p-5a6z5fuoq2: no `--dir` was injected; the window decided). Filing that ask failed, see below. |
| (d) owner answer from a confined secretary records; `fgos answer` writes nothing in the cage | `fgos questions ask`, `fgos questions answer --option A`, `fgos questions cancel` on `q-ioxovzwqu4`; `fgos answer probe-nonexistent --text probe` | `q-ioxovzwqu4` | **Pass.** All three question verbs recorded. `fgos answer` exited 1 and `git status --short .fgos` was the same before and after. |

E13 (a head whose worktree carries an untracked `.fgos/installation` runs `supervisor raise`) is proven by the
phase 4 test and by (c): the probe's `raise` ran from its own worktree.

## The `case:head-window-*` refusal

`fgos slots` from the lead and `fgos answer` from the secretary both hit the argv window's `ask` decision. The
window then files an owner question with ref `case:head-window-<request id>`
(`packages/run-supervisor/rust/src/head_request.rs`, `ask_owner`). The question store's ref check
(`packages/questions/rust/src/refcheck.rs`, `check`) accepts that form but requires
`.fgos/workflow-runs/head-window-<request id>` to exist, which nothing creates. So every `ask` from a confined head
is refused `ref-invalid` instead of `asked <id>`.

This is backlog row p-lerdf5mjjp (seen 2026-11-27 on `supervisor wake` and `supervisor queue`, before this plan).
It does not fail a criterion here: the window was reached with no `--dir` (AC8), and `fgos answer` wrote nothing
inside the cage (AC6). It is not a lock or read-only state path (the plan's outcome), and fixing it means choosing
which ref kind the window's own questions carry, which belongs to that row. The probe's evidence is added to it
through the secretary.

## Full gate

The probe lead's `fgos release check` on the main tip (ticket `c-6700-1795943635363`, started 09:13:55Z) is the
integration gate; its result is in the closing report.
