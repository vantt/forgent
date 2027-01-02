pass

# Allocator rehearsal stage 3, run 2: result

The run passes under the owner's narrowed time limit: the 60 s stop applied to `park-lifted`, `claims-release` and
`allocator` only (answer to `q-an22o72l6q`). `wake` and `disk` did exceed 60 s and are recorded below.

Machine A `fg-server2-jdp2bv`, commit `2c1d073764`, artifact
`sha256:4fa3f37a0e702dd283e701b869ec0c3aa5a852b45bd508e0a10f019bfcdd0c47`, activated 2027-01-01 22:28 to 22:29
(+07:00). Raw outputs and backups: `/var/tmp/allocator-rehearsal-6/`.

## Pass conditions

| Condition | Result |
|---|---|
| One lead per tiny plan, on A | Met: one lead assignment each for `270101-1732` and `270101-1909`; both `done`, changes on main. |
| One entry each, closed at the end | Partly shown: both rows are `done` and neither plan claim ref remains. The ledger entry history was not read. |
| No start under a hold | Met: a lead slot was free from 00:40:32 to 00:56:13 under the all-project hold and nothing started. |
| No second head for a role | Met: no two live heads for one role were seen. |
| No work lost | No loss seen. This was not checked claim by claim against the part 1 copy. |
| Idle head of A restarted at most once per activation | Met as far as seen: the allocator lead was replaced once after activation (22:34, with handoff). It was replaced again at 07:51 on the owner's order (session logged out). |
| Nothing restarted on B | Not shown: nothing was changed on B by this run, and B was not observed (its ledger was about 7.8 hours old at 07:52). |
| Held plans start nowhere | Met: the three held plans are still `ready`. |

## Times

- First tiny plan: extra slot in force 23:02:35, lead live 23:06:03 (about 3.5 minutes). Plan done 00:01.
- Second tiny plan: hold released 00:56:31, lead live by 00:58:18 (about 2 minutes). Done 07:50, after waiting for the
  owner's answer to `q-wofdrc5x56` (01:06 to 07:47). **It was not timed from `ready`:** it was approved before part 4,
  so an extra item hold kept it until the hold test.

## Keeper steps since activation (`keep.log`, about 470 passes, milliseconds)

| Step | Max | Passes over 15 s | Passes over 60 s |
|---|---|---|---|
| park-lifted | 2825 | 0 | 0 |
| claims-release | 14620 | 0 | 0 |
| allocator | 49033 | 90 | 0 |
| snapshot | 47668 | 29 | 0 |
| wake | 113872 | 65 | 8 |
| disk | 102457 | 33 | 7 |

- The allocator step is often above its 15 s target (90 passes).
- The old release also had slow `wake` and `disk` passes: `wake` over 60 s in 199 of 1947 runs (max 361 s), `disk`
  over 60 s in 224 of 7489 (max 177 s).
- One allocator failure: `claim-git-unavailable detail="resource-busy"` at 23:58 (queue item `b97d3949d9878f4e`). No
  second failing run was seen, and `keep.log` holds no `allocator failed` line since activation.
- The allocator seat stayed at epoch 1 on A.

## State left behind

- The release stays active. `release.apply` stays unset: the lead puts it back after the land.
- `supervisor.maxLeads` is 1 again, original comment lines included (`df3f8134a8`).
- Old pins are back: `261127-1003` and `261226-1819` on `fg-server-sqs7es`; `261229-1246` and both tiny plans none.
- The rehearsal holds: see the last section.
- `270101-2325` was held (`h-reh6-doccat`) until the second tiny plan was done, on the owner's choice, and started at
  07:54 while the lead limit was still 4. It runs now.

## Differences from the brief, and what the lead should know

- The old way back was not needed: release `sha256:d68831b49b39a5f13e5e2206e146efb6eaf791bc1c152a8f23d26836c7830a92`.
- Both tiny rows had no ceiling, so neither plan was admissible. `p-lfac2clw5z` and `p-y4b2b4ghha` were set to
  `execute` with the owner's permission. The rule predates this release. Follow-up row: `p-dlvkqdcqab`.
- An agent cannot place a hold (`hold-not-allowed`). The owner and Miu placed them; the brief should say who does.
- The all-project hold is `h-reh6-all-2`: the first name was already used. `h-reh6-second` was released early.
- A finished lead keeps its slot until someone stops it: `270101-1732` held it from 00:01 to 00:40, `270101-1909` from
  07:50 to about 07:53. Both were stopped by Miu.
- Running plans with no live lead count against `maxLeads` (`261229-1210`, `261229-2303`). The old release counts them
  the same way.
- The planner head of `p-y4b2b4ghha` was retired right after activation, probably because its plan had just been
  approved (not verified).
- The git-directory backup was run by the owner, because a hook keeps this session out of `.git`.
- The build worktree is named `allocator-rehearsal-6-wt`.

## Holds at the end

Released by Miu after the lead limit and the pins were back: `h-reh6-h2`, `h-reh6-landgate`, `h-reh6-waiting`. At
08:02 no hold stood. The three plans they kept back were still `ready` and had not started: the lead limit of 1 is
below the count of running plans (4).
