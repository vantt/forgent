# Closing report (DRAFT, written on fg-server before any land)

Status: the code of every phase except the land-machine steps is on branch `land-gate-blockers-group1`. The plan is NOT done: the integration gate run twice, the rc, the live proofs and the closing land are for the land machine. Nothing in this file is a landed fact.

## Row dispositions to set in the closing land

| Row | Disposition | Fixing commits | What is left |
|---|---|---|---|
| p-inh62ci72t (disk fills) | done for the plan's scope | 147c27c697 (start gate), ad42b4e146 (head budget), 904af12e78 (tick sweep) | staged-release prune stays an idea; growth of a build already running past the floor is not stopped (debt-ok, criterion 14) |
| p-sted27obso (head cargo budget) | done | ad42b4e146, 904af12e78 | owner floor (Q1) is 20 GiB: the supervisor writes `supervisor.diskFreeFloorGb: 20` with `fgos config patch` on the landing machine; head budget 15 is the standard default |
| p-r6xet7742u (runner path) | done | b576ecab52 | a generic refusal earlier than the `{tests}` gate needs a protected `land.gates` key: an idea |
| p-zeudjtunww (land formats Rust) | done | fa6cd47522 (owner answered Q2 option A) | live proof only when a branch with an unformatted Rust file lands |
| p-uasaspfcmd (gate environment) | done | 5b95c13cc0 (fixture), e646189ee4 (land gate environment) | none |
| p-llul5d2tzw (flaky tests) | partly done | 9c15e02508 (named), 94a003b766, 223d16c60c, 998f9ea643 (fixed, none reproduced) | npm 1513, 2497, 3893, the ssh-keygen ENOENT under load and the holder-lock wait are unproven and untouched; `fgos release check --worktree` green twice is not run |
| p-oltzcvhioi (seat holder) | partly done | 0b27413b57 | a release run yielding to a waiting lead check is not built (debt-ok, criterion 13): needs a waiting marker and a per-caller rule in the shared seat code; open a backlog row |
| p-uknpx5rgp5 (idle head) | done in code | c5d7ae17ba (diagnosis), 4b0ef67fa4 | live proof on a real idle lead (`reports/idle-lead-live-proof.md`) not made |
| p-yold5al67r (plan on two machines) | done | b576ecab52 | refusing an origin branch of the same plan is not done (branch name not derivable); the check reads the last known origin tip, so a claim not yet fetched is not seen |

## Evidence not made on this machine (left to the land machine)

- `fgos release check --worktree <path>` twice in a row on an idle machine (criteria 8 and 15), `npm test`, `cargo test --workspace`.
- `reports/disk-sweep-measure.md`, `reports/head-target-budget.md` live sizes, `reports/idle-lead-live-proof.md`.
- The one-time `fgos git recover` and the rc activation of phases 1, 2, 8, 14.

## Known test state on this machine (stripped worktree, no supervisor)

See `land-machine-handoff.md` for the steps. Final runs on the branch tip: `cargo test --workspace` 5523 passed, 9 failed (8 pass with the target directory set through `CARGO_TARGET_DIR`; `session_rotation_hook` also fails on an untouched worktree at the main tip). `npm test` 91 failed of 6689: four were this branch's (census and a Git declaration, fixed in b1655811a1; two rule-set start tests, pass after), about 75 were the `test/rust-host` group, which passes alone (90 of 91, 1 skip). A run-tests case about a stray process in its temp dir failed with and without the watchdog fix and was not investigated. The full `npm test` was not rerun end to end after the fixes.

## Debt to open as backlog rows (the secretary opens them)

Floor growth guard for a running build; seat priority (criterion 13); origin-branch refusal of the same plan; staged-release prune (idea); `fgos land --check` (idea); the unproven flaky-test rows above.
