# Phase 2: Delete the branches and close

Capability: `code:review`. Implements D1, D2 and D3 of
`plans/discussions/ds-q6kga54hr6-discover-p-ze62ygxmgw/DISCUSSION.md`; acceptance criteria 2 and 4. Starts when phase 1
is on `origin/main`.

## Inputs

- `delete-branches.sh` in this directory. Without `--delete` it changes nothing and reports the state of each branch.
- The discussion's section 6: the verdict and tip of each branch.

## Files it may write

- `plans/261225-2105-pick-up-bind-cases-delete-reviewed-branches/reports/**`

## Steps

1. In the main checkout on fg-server2 run `bash plans/261225-2105-pick-up-bind-cases-delete-reviewed-branches/delete-branches.sh`. Expect 41 `ready`. A
   branch reported `skip` is named in the question of step 2; the script is not changed to force it.
2. Ask the owner once (`fgos questions ask`, stage `operations`, `--ref plan:261225-2105-pick-up-bind-cases-delete-reviewed-branches`) to
   run, in their own terminal on fg-server2:
   `cd /home/vantt/projects/forgent && bash plans/261225-2105-pick-up-bind-cases-delete-reviewed-branches/delete-branches.sh --delete`.
   Say that it deletes 41 local branches, that this cannot be reliably undone, and that a second run is harmless. Put
   `Parked: the owner runs the delete script; lifts: <q-id>` under this file's H1, and set the phase `parked`.
3. When the owner has answered, run the script again without `--delete`. Every branch must be `gone`. A branch that was
   skipped is reported to the owner with the reason the log gives; it is not deleted by other means.
4. Read the log the script names (`.fgos/runtime/tmp/delete-reviewed-branches.log`). Every `deleted` line must be one
   of the 41.
5. Write the closing report in `reports/` (name from `fgos convention name`): criteria 1 to 4 with their evidence, the
   comparison of 2026-12-24 with the verdict of each branch, the counts of `added`, `proven` and `retired` cases, and
   the `deleted` lines of the log. Land it, tell the secretary that the branch row `p-s2x6ejt575` asks to land no
   longer exists, and set the plan `done`.

## Verify

```bash
bash plans/261225-2105-pick-up-bind-cases-delete-reviewed-branches/delete-branches.sh
```

Pass: the last line is `41 gone, 0 ready, 0 skipped` and the exit code is 0.

## Rollback

`git branch <name> <tip>` for a branch wanted back, while Git still holds the commit.
