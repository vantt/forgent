# Closing report: long discussion head names resolve back

The fix is on main as `15e8553ed0`. A planner or shaper head whose name was shortened and tagged now resolves to its discussion.

## Acceptance criteria

1. [core] Met. `tagged_dirs` in `apps/fgos/src/wiring/head_relay.rs` is the single tag rule; `resolve_plan` and both lookups of `resolve_discussion` use it. The test `a_long_discussion_resolves_from_its_tagged_head_name_for_a_planner_and_a_shaper` covers both personas, the discussion branch, another discussion's branch, and a tag that fits no directory. With the fallback switched off it fails with `discussion-not-found`.
2. [core] Met. `fgos coding verify` answered `passed` on tree `a7e54b9d7b` (ticket `c-1181-1798424107744`), the same tree as the plan branch tip `93f06f9b25`. Its `tests` check has one red, inherited from trunk (below).

Review: run `unit-run-1798418358013-054ecaa1`, OpenAI model, verdict pass, no findings, still a fast job. It read `72b13f4706`; afterwards only a config commit from main was merged in, without conflict.

## Trunk red, not caused here

`real_stream::a_confined_heads_click_is_recorded_through_its_request_socket_and_checked_against_its_transcript` fails at `apps/fgos/tests/questions_hook.rs:628` with `path must be shorter than SUN_LEN`. It fails the same way at the merge base `5095216e7a`. An owner was asked for through the supervisor queue. It is not the load-dependent failure of row `p-lkankv25yz`.

## Deviations

- The fast lane opens no case. One was opened (`wf-run-1798418582601-43481f34`) because `coding verify` refuses the plan worktree over the link `.fgos/installation` (row `p-kbt7sccrmj`), and a fresh worktree has no `.fgos` until a writing unit has run in it. The verification ran in the worktree `261226-1648-fast-p-elpp5kv3nx-p01`, branch `fast-p-elpp5kv3nx/verify`.
- The regenerate unit `unit-run-1798418746046-e9b49762` reported every command at exit 0 and no tracked change, but settled `execution-failure` (`verdict-inconclusive`). It is not used as evidence.
- The first full verification (`c-55158-1798418893420`) lost its runner after 8m43s and was run again in full.

## Still open

- Row `p-zaqnc42oyy` reports the same bug. Its first condition is delivered here. Its second, that a start refused before a session is placed does not use up the automatic round, is not; the row stays open.
- No real keeper start on an activated release has been observed. The proof is by test.
