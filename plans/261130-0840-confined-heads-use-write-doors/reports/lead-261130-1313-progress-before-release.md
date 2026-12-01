# Progress before the release: confined heads use write doors

Lead `head:lead-forgent-261130-0840-confin-501d8`, 2026-11-30 13:13 (Asia/Saigon).

All code and docs of the plan are on main and the full gate is green. Criterion 8 (live check on an activated
release) waits on the supervisor's release, which is the reason phase 8 is parked. Phase 7 (criterion 9, `[debt-ok]`)
is parked on plan 261124-1853, which is still `draft`.

## Criteria and evidence

| # | State | Evidence |
|---|---|---|
| 1 | done | Phase 1, landed `192603ab1e` (commits 22d256bf51, efd03f84f8, 93bf711645 and a format commit). Owning proof: `every_row_of_every_persona_of_the_table_reaches_the_request_socket_in_its_policy_frame` in `apps/fgos/src/routing.rs`; it owns the retired per-verb route tests. `answer` keeps its socket route as the one named no-row exception (`NEVER_LOCAL_VERBS`); a flag among the verb words keeps the local route, as `permissions::decide` does. |
| 2 | done | Phase 2 landed `78dba5ea40` (repeated `--path`, one commit); phase 1 made the supervisor's widen row `node` and `widenVerb` accepts the supervisor on any plan. |
| 3 | done | Phase 3 landed `9576d9431d`: forwarded verbs run from the main checkout (`shared_project_root`), `questions` keeps the head's own root; `case:head-window-*` refs accepted by refcheck; host refusal passed through. |
| 4 | done in code | Phase 5 landed `b27137deca`. Cause first: `reports/f6-reproduction.md`. A confined head binds its cli profile through the socket even without a writable record; the host registers its mailbox name for every CLI; the hook drains through the socket within its budget and a bounded claim. Round trip: `a_lead_without_a_writable_record_binds_through_the_socket_and_reads_the_mail_its_supervisor_sends_to_its_role`. |
| 5 | done | Phase 4 landed `7323774c27` and `864efcfceb`: branch-tip lookup plus the land route passing the branch, with ownership still checked in branch mode (`land-branch-not-own`). |
| 6 | done | Phase 3: a Busy publish restores only a file still holding this request's bytes; the owning test drives a Busy publish then a second write. |
| 7 | done | Phase 6 landed `6d72f37963` (session-host spec 8.1, agent-confinement spec, changelog fragment). |
| 8 | parked | Needs an activated release carrying `9699e6b759` or later. |
| 9 | parked, debt-ok | Phase 7, gated on plan 261124-1853. |

Full gate: `fgos release check` ticket `c-382855-1796016511751` on tip `1064d98285`: `npm test` exit 0,
`cargo test --workspace` exit 0. The first run (`c-380482-1796014761324`) stopped at a flake
(`git_recover_confirm_dead`, "Text file busy"), recorded in `reports/gate-cargo-failures.md`.

## Named debt and deferred findings

- The host claim of a confined head's mail is not cancelled when the hook gives up (lock contention, late accept);
  closing it needs a deadline carried in the request. Recorded in `reports/f6-reproduction.md`.
- `case:head-window-` prefix exists in two crates (refcheck owns it, run-supervisor mints it) with no cross-crate test:
  run-supervisor does not depend on fgos-questions.
- The Busy-write test in `apps/fgos/tests/session_write_publish.rs` narrows, but does not remove, a race between its
  slot holder and the publish (the write's catch-up needs the slot before content is installed).
- A bare `--path` beside a valued one is ignored by `supervisor widen` (the Node route never sends it).
- Two `head_request` timing tests (`a_busy_write_that_never_frees...`, `a_ticket_verb_answers_at_once...`) and
  `git_recover_confirm_dead` fail now and then under load; not touched by this plan.

## Run notes

- `code:implement` fell over from a quarantined gemini to deepseek-v4.1-flash, which ended in `output-limit` on three
  of four phases; units then ran with a soft preference for claude (stronger model).
- A runner unit cannot commit work it finds already dirty (`verdict-inconclusive`); after a killed attempt the work
  was moved to a fresh worktree based on the branch tip.
- Superseded worktrees `-p03`, `-p05` and `-p05-r2` handed to the supervisor (event 790452cf589728bc).
