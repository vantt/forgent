# Closing report: the bind cases are on main and the 41 reviewed branches are gone

Date: 2026-12-26. Plan: `plans/261225-2105-pick-up-bind-cases-delete-reviewed-branches/plan.md`. Row: `p-ze62ygxmgw`.

## Acceptance criteria

1. **Met.** The three named documents are on main: `git merge-base --is-ancestor 7127547187 origin/main` exits 0.
2. **Met.** The verdicts of all 88 branches are in `plans/reports/review-261121-1011-unmerged-branch-verdicts.md`; the
   comparison of 2026-12-24 is below.
3. **Met.** `bind-case-results.tsv` has one result for each of the 41 names: the 39 cases that never were on main (37
   added, 2 proven) and the 2 that main removed on purpose in `9702daec00` (retired). No case showed a fault. The
   phase's Verify script passed on the branch, `golden_bind` was seen red on a wrong expectation and then green, and the
   reviewer repeated it green in an empty build directory. Landed as `3fcd275b84`.
4. **Met.** `delete-branches.sh` without `--delete` answers `41 gone, 0 ready, 0 skipped`. The owner ran it with
   `--delete` twice on fg-server2: 09:51 (`41 deleted, 0 already gone, 0 skipped`) and 10:29 (`0 deleted, 41 already
   gone, 0 skipped`). The 41 `deleted` lines are exactly the 41 reviewed names.

## Other differences between the two branch lists

The list before is from 09:51, the list after from 10:29, so they also show 38 minutes of other sessions' work.

- `fix/wake-confirm` (`fe6cd4030c`) is missing from the later list. The script never names it. Its one commit is on main as
  `eeca2e0967`, with the same patch id. Who removed the branch was not looked up.
- `main`, `fix/ci-red`, `land/batch-three`, `project/worker-project-tools` and
  `discussion/ds-ss7bbd5ati-discovery-start-review` only moved forward.
- `asc/rules-after-release` was rewritten onto the newer `land/batch-three`, with its commit made again.
- No branch was added.

## Comparison of 2026-12-24 and verdicts

Copied from section 6 of the discussion. It compares added lines, not behaviour; the owner accepted that gap in
q-g6maz37yky.

| Branches | What main never had | Verdict |
|---|---|---|
| A, 28 branches | 23: only checksum lines of the generated file `mutation-census.v1.json`. 4: nothing. `shape/work-data-model`: one heading, reworded on main | Delete |
| `backup/main-checkout-20261118` | One line, an earlier wording of row `p-mnymjukvqd`; main has the row's work as plan `261118-1847` | Delete |
| `cook/zombie-land`, `mail/live-confined-zombie` | The zombie fix, its test and its report; the script they fix was deleted from main on 2026-12-15 (S6) | Delete |
| `execution-read-door/parity-runner` | A second version of a phase main took from another branch (`227eedcfe0`, `211ba24c13`). Its code, report and Node tests are replaced. **39 cases in `bind.v1.json` have no case of that name in any version on main** | **Pick up the 39 cases**, then delete |
| `opc/scan-lows` | Mostly generated data of the documentation unification. Not read line by line; its exact tip is already on origin as `archive/review-opc-scan-lows` | Delete |
| `work/es-ab-head` | 25 lines from joining two drafts for a speed measurement; its one commit held nowhere else joins them and regenerates the census | Delete |
| `mail/frame-reword-remeasure-plan`, `research/rust-verb-migration`, `research/three-layer-vision-gap` | Nothing | Delete |
| `harden/t2-p08-census-slices` | Removal of an old journal reader. It must not merge until every machine is shown to hold no old journal, and that was never shown. Its exact tip is already on origin as a tag | Do not merge; delete |
| `s6/p19c-win` | Nothing | Delete |
| `s6/p19c-run` | 6 lines, an earlier form of the head-socket check that main now has in `routing.rs`, plus checksums | Delete |
| `work-data-model/p03b` | One test: two sessions claim a plan by landing it. Claims now go through the backlog door, proven by `two_machine_claims_end_with_one_holder` | Delete |

## Deleted branches

| Group | Branch | Tip |
|---|---|---|
| A | `fix/codex-hook-trust` | `b88ef47767ce33cdabc211379eb0f2e9ab61475e` |
| A | `harden/ci-gc-control` | `89230ebac720e48133cc689695fe25ab9f56b3db` |
| A | `harden/t8-p05-source-doctrine` | `d0d5a42a167152ed34481f2a42b32c82a23e42c7` |
| A | `harden/t8-p09-distill` | `bf2ba97cce08852cc0cbb06ff5d9d328e4253896` |
| A | `mail/v9-accept-row` | `8fd4bc3ae62a94af2bc00ab73e70fcd911b7e8d6` |
| A | `s6/fix-refresh-live-token` | `8d43087f49f5610c40a6c268179aa332edfebca4` |
| A | `s6/p06b` | `3f21f1624a45698110f8736964da0bb586436fee` |
| A | `s6/p11b` | `0363a11fc9191c9a8d81c3921552ab31cbd321df` |
| A | `shape/secretary-supervisor-powers` | `7d526691979058bd237be04534f0b7b6bed68736` |
| A | `shape/supervisor-review-2` | `0eeba41e52e57639b44bdbbb96a717a0084392e7` |
| A | `shape/work-data-model` | `67e6e32397deca0d0a665f3346943cf2dcbc1597` |
| A | `sv/fix-dead-writer-recover` | `179643919cc643e9009bdcc3156112838d6601f2` |
| A | `sv/fix-land-dirty` | `74922c0e7af8cb06d6bdd570df1fab6cf367008a` |
| A | `sv/fix-lead-worktree` | `19a938e5016d12368525d9436c97dc05c30d4fd0` |
| A | `sv/fix-retained-chains` | `2d98c4b0843e242ad40d9f913831947b7f0b832c` |
| A | `sv/fix-ticket-detail` | `93fbb506a71b4b441d90ea00d048bcfc7eab6d89` |
| A | `sv/p03` | `48daba0e9a72a8b2841bcbfa69dfcfe6e513a4bf` |
| A | `sv/p04` | `848622d33643ce77490609fc7080a780e884da7a` |
| A | `sv/p05` | `fdcd844bc108f681c9c9549f9a8e4689f8e6339a` |
| A | `sv/p06` | `7c1635dc0bb8cf45e7ce2a27d5cfb62ed3352e45` |
| A | `sv/p06b` | `0b037983847c1d8c37c3ca28bf70a0ff9cc56e7d` |
| A | `sv/p07a` | `c09846f366c76bd3278cd87d0f1f56adf04c5878` |
| A | `sv/p07a2` | `9b2473accd31d64423d90e5b0c8037357b997052` |
| A | `sv/p10` | `26f1f1b3620b4f92103566fd663dcc685cfaf8d4` |
| A | `sv/p14a` | `48d3ed4c8068d89a4445c02d52afe965764d2abc` |
| A | `sv/p15` | `0f6275ec9d395aadb3db6e76e11186ad4350c552` |
| A | `trial/shaper-workfree` | `2792f524fb09b83ebe37f36ae02e76e0005590a9` |
| A | `v7-invocation-names-fix` | `72bde6597f52ba4fee0b9633e38039e542538808` |
| B | `backup/main-checkout-20261118` | `1ba5ecbd3ce59ad64bebdd34d380bd1aee0f8297` |
| B | `cook/zombie-land` | `3dcebbccc4b63a79635ae21f1bf6926c7e857088` |
| B | `execution-read-door/parity-runner` | `ea9b79ea77faf931557da84651b94af3fbd9d184` |
| B | `opc/scan-lows` | `d184840f7f5c876786b539c353e0791018a89e92` |
| B | `work/es-ab-head` | `9c376bffc24881b5585a7f492268aa41acf61f7f` |
| C | `mail/frame-reword-remeasure-plan` | `7b335fc67f2f1023d8cdd6cbaa445f2c9a7bfe91` |
| C | `mail/live-confined-zombie` | `063ec3059b1300adc17fa7841c5f65d516826e56` |
| C | `research/rust-verb-migration` | `442388dc9a5bf7e1b82dd1f64a4f9e11a43a8b58` |
| C | `research/three-layer-vision-gap` | `68551ddc19f2d88eb79e12861e9750b7fb3f0f76` |
| D | `harden/t2-p08-census-slices` | `984847d5c24718e3e3f12a5bfbbd7bb5210d8f9a` |
| E | `s6/p19c-run` | `93798db0607d8c178a4fba13296b15a8f3aca2ad` |
| E | `s6/p19c-win` | `c0314e1e7523d570368a66e2ef6b64dd88825f47` |
| E | `work-data-model/p03b` | `2123353c1e4de8f8bcb3e2ee76db4d4db6a636f6` |

A branch wanted back: `git branch <name> <tip>`, while Git still holds the commit.

## Checks, and what they did not cover

- Closing gate `fgos release check` at `ffc67c7469`: green, no new red.
- `fgos coding verify` on the host failed before that: 8 `mailbox_routes` tests, all "path must be shorter than
  SUN_LEN" (known row `p-hhhbys4pzz`). In the units' sandbox two `pack_release` tests failed (known row `p-zplw3k6ip3`).
  The closing gate did not show either.
- **No red team reviewed the test cases.** That seat hit its account's usage limit in both runs. One independent
  reviewer read the change; its finding (two "proven" rows that proved only the layer below) was fixed.
- The plan branch was not rebased before the land: the lead's sandbox cannot write Git's directory. Main and the
  branch shared no changed path. The branch was never pushed.

## Follow-up

- Row `p-s2x6ejt575` asks to land `mail/live-confined-zombie`. That branch no longer exists, and the script it fixes left
  main in `657a0d8d2a`. The secretary decides the row.
- Case `wf-run-1798213031711-65c49b42` is still open, because the lead cannot take its lock. The supervisor answered that
  the keeper closes it once the plan is done.
- `q-bj62rcx5fq` passed its deadline unanswered and `q-szqupe6sy4` replaced it. The owner ran the script without
  answering either, so the second was withdrawn.
