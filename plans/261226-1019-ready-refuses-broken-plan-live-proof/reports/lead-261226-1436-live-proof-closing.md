# Closing report: ready refuses a plan that breaks the plan contract, on the activated release

Proven on 2026-12-26 on fg-server2. The secretary ran `proof/run-live-proof.sh`; the lead read the whole output,
[live-proof.txt](live-proof.txt), and ran the verify of the phase file, which printed `PASS`.

Release: `sha256:77447add2c23d84376715f2e38c75a88f8ea941a83d1e98d440610619bb10269`, source revision `912cb2c710`, which
contains `28d303d2ed`.

| Criterion | Result | Evidence |
|---|---|---|
| 1. The broken plan is refused | met | `plan-contract-failed`, "blockedBy must be a list of plan directory names", exit 1 |
| 2. The valid plan goes ready, same run | met | exit 0, no `planCheck` key in the answer; last line `RESULT: proven` |
| 3. The evidence is on the row | met | the `Live proof` line on `p-wqbu2peb7d`, commit `63c2e173ea` |
| 4. Nothing is left | met | `withdrawn:` line; no scratch directory on disk or on `origin/main`; the record shows the valid plan `withdrawn` and does not know the broken one |

## Differences from the default workflow

No case, plan branch, worktree or `check-plan` run: the plan changes no code and starts no worker. For the same reason
`fgos coding verify` was not run, as the plan states; `fgos coding plan check` passed instead.

## Not checked

One machine and one release. Other plan contract rules were not tried on the release; one broken rule was.

## Debt

None. The two status events of `scratch-live-proof-valid` stay in the append-only record, as the plan says.
