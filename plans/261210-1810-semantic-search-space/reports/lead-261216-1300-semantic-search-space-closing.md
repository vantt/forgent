# Closing report: semantic-search space

The plan is on main: land commit `9746bceb2c`, 2026-12-16 12:56, from branch `semantic-search-space/land`. All nine
phases were built on fg-server; fg-server2 merged main into the branch, ran the closing gate and landed it. No phase
was redone here.

## Acceptance

- Criteria 1 to 10 (`core`): met. Evidence per criterion is in `integration.md`. The searches of criteria 2, 4, 6, 8
  and 10 and the manifest search of criterion 1 were run again on main after the land, with the expected results.
- Criterion 3 (recall) was measured on fg-server only and was not repeated here.
- Criteria 11 to 13 (`debt-ok`): see Named debt.

## Closing gate

`fgos release check` c-6588-1797396995396 on tip `edbeb9d640`: Node tests and authority check pass; the Rust step is red
on one test, `two_adds_of_one_idea_at_once_record_one_row_and_refuse_the_other_as_a_near_duplicate`.

- It is trunk red: alone on main `6f2d20d93d` it failed 1 of 3 runs with the same `lock-busy` after 10 s. It passed 3 of
  3 on the branch. Row `p-ln6kvsltgm`.
- The gate stops at the first failing test binary (row `p-jiyel5iw52`), so the later ones were run by hand on the
  branch. `fgos-semantic-search`, `fgos-documentation`, `fgos-agent-context-engine` and `fgos-component-authority`
  pass. `fgos` has failures inside the head sandbox; main has the same ones there, except one hook test that fails in
  every linked worktree (row `p-hajxjxbhzu`). That test and the `all` binary passed in the unconfined gate.
- The land's own gates, `cargo test` on the changed crates included, passed on the merged tree.
- `cargo deny check advisories bans sources`: all ok (owner answer A to q-5cby4rvfov, run by lead:SUPERVISOR; repeated
  offline by this lead).

## Named debt

| Criterion | What is left | Row |
|---|---|---|
| 11 | The rows threshold stays `provisional` 0.93; no single value separates duplicates from related rows | `p-ruv3qjcgpj` |
| 12 | `fgos authority locate` ranks components by meaning, but component top 3 is 50.0% against the bar of 62.9% | `p-peokivdmox` (stays open) |
| 13 | `rules` first-query time and the `fgos` binary size are not measured | `p-nsvu76fsx7` |

`integration.md`, Named debt 4 to 6, lists three smaller known limits. They have no row.

## Until the next release is activated

The installed `fgos` reads a rule profile that no longer carries `audit:`. `fgos backlog add` in this repository
therefore records a row without the near-duplicate check and warns `dup-check-skipped` (seen on both debt rows).

## The land itself

Ticket c-282271-1797398886498 passed its gates and was discarded after 18 minutes. Main moved during attempt 1. Main did
not move during attempts 2 and 3; the likely cause is door files that changed under the land (three pending widens, and
a row this lead added at 12:34), which was not proven. After a paths land had written them, the next full attempt landed
in 8 minutes.

## Left in place

- Worktree `261210-1810-semantic-search-space-land` (branch `plan/semantic-search-space`, on main) holds an unfinished
  merge. Its staged content comes from main.
- Worktrees and branches `semantic-search-space/p08` and `/p09` each hold one commit that is not on main: an earlier
  draft of the model rows and of the spec, replaced by what landed. Nobody deletes them without the owner.
