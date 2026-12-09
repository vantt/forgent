# Lead handoff, 2026-12-08 18:45 (head:lead-forgent-261208-1033-full-g-42050)

Local, untracked. Replaces lead-261208-1720-handoff.md for the "next" list.

## Done this wake
- Phase 5 (-p05, tip 1268dc7ec1): dispatch_subs probe test runs under a scratch HOME through the existing `hermetic`
  helper (widen c-1992, criterion 10, three unit_run_host paths); host proof with the real gemini-only global config:
  wiring::dispatch_subs 23 passed, wiring::unit_run_host 49 passed. Criterion 14 code: a red gate whose configured
  command has a `--check` token adds `repair: <command without --check>` (only when the gate ran and exited non-zero).
  land suite 148 passed, fmt clean. Reviewed; blocking finding (fmt still runs after the node gate) disposed: the
  cheap-first reorder of `.fgos/config.yaml` land.gates is phase 10 work (config.yaml is in the effective footprint).
- Phase 4 (-p04, tip 437d66f964): gate child and host verbs scrub agent config/HERDR_* (supervisor note), gate seat
  names holder via `<k>.holder.json` sidecar; review blocking finding (FGOS_SESSION_ID stripped on unbound verbs and
  apply/probe/rollback) fixed in 437d66f964. head_request 113 passed (build example internal_harness first), fmt clean.
  `packages/git/rust/tests/worktree.rs` does not exist; the stripped-checkout proof is in head_request.rs.
- Cheap units on deepseek flash settled "pass" with no edit (c-2640; known row p-atqxw6gly4). Use
  `--capability code:implement` (claude first, owner answer q-ndntnkx57f).

## Not landed
1. p05 land: c-575803 runner-gone (disk full 17:57; its gate log land-696396-...-11 had a red
   doctor identity test "machine id missing", same minute as ENOSPC); retry c-583996 git-timeout in prepare (16 min);
   retry c-585162 still running after 18+ waits with no gate log. Read c-585162 first.
2. p04 land: refused ENOSPC at submit (verb-failed); submit after p05.

## Next
- Phase 10 brief addition (not yet landed in phase-10 file): step 2b, reorder `.fgos/config.yaml` land.gates so
  `cargo fmt --all --check` and `node scripts/export-command-selectors.mjs --check` run before the node run-tests gate
  and `cargo test {crates}` (criterion 14), and fix config-doc-drift at land.gates (refresh-docs).
- Phases 3 and 6 still wait on q-7ecqswecdn (lead:SUPERVISOR seat).
- Disk: one build at a time; `df -h /` first. Own target debug/ was removed at 17:58 to recover from 0 B free.
