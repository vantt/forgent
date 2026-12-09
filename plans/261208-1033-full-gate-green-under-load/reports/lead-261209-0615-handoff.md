# Lead handoff, 2026-12-09 06:15 (head:lead-forgent-261208-1033-full-g-42050)

Local, untracked. Replaces lead-261209-0330-handoff.md.

## State
- p10 worktree tip bcb01fb22c: main ef193ba972 merged; p03; phase 2 fix (process ESRCH = absent); review fixes
  671344a489; changelog; release check holds the release target open while a step runs (9aec0575f7, test
  passes, 118/118); spec line corrected (bcb01fb22c).
- Phases 1, 2, 3 done on host runs H1-H7 (supervisor-261209-0415-host-runs-h1-h7.md). Local, NOT landed (refused
  held-low-disk): plan.md marks 1-3 done and 10 parked; phase-10 Parked line. Land these with the host-runs report
  at the next checkpoint.
- Criterion 2 (git-spawn-failed): not reproduced in two load runs (H2); cause not proven; row p-lkankv25yz stays open.

## Release checks so far (all on p10)
- c-40654 (tip 635e9558cd, 37.5 min): npm 6665 pass 0 fail (1354 s); cargo red: fgos_graph test binary deleted
  mid-run by the shared-target trim (row p-zxccxoyqpj; cargo 1.99 holds no .cargo-lock while tests run, proven).
- c-45043 (same tip, 32.4 min): npm green (1373 s); cargo red the same way (fgos_agent_protocol).
- c-54813 (tip bcb01fb22c, 39.2 min), run with the lead holding the release target open (the fix is not in the
  active host): no binary deletion, but disk ran out: npm 5 fail (ENOSPC), cargo head_request
  a_door_that_refuses_a_shaper... raised twice (left 2, right 1): a real race in report_refusal.

## Next
1. Supervisor frees disk to >= 45 GiB.
2. Rerun the unit (refused held-low-disk c-56746): in report_refusal claim the reason under the lock before running
   the raise child (if !raised.insert(reason) return), remove it on a failed raise; keep mail_refused_question as is;
   cargo test -p fgos-run-supervisor --test head_request.
3. Review, then two release checks on p10 (hold the release target open from the lead seat while each runs, until a
   release carries 9aec0575f7), closing report, land p10, set plan done.
