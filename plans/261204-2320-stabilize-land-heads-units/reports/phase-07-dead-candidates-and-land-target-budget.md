land: trim the land target after each land and harden candidate reclaim

# Phase 7 report

## What changed per step

1. **Refused candidates** (`packages/git/rust/src/incidents.rs`, `worktree.rs`). `free_retained_land` still tries the normal release. When the refusal names `worktree-dirty-preserved`, `worktree-delivery-unproven` or `resource-recovery-required`, it calls `GitDriver::reclaim_refused_land_candidate`. `land.rs` in supervision already prints the kept notes, so it needed no edit.
2. **Land target budget** (`packages/distribution/rust/src/targets.rs`, `apps/fgos/src/wiring/worktree.rs`, `apps/fgos/src/wiring/supervision.rs`). `trim_to_budget` is the one trim function. `trim_land_target` (now `pub(crate)`, not copied) runs from `fgos worktree remove`, `fgos worktree targets` and, new in this round, from the land verb's result after the land settles. The result is reported as `landTarget`. A trim failure is carried in that value and never fails the land.
3. **Tests.** `packages/git/rust/tests/incidents.rs`, `packages/distribution/rust/tests/targets.rs`.

## Fix round, per item

1. Doc line for `cleanup.landTargetBudgetGb` in `core/config-standard/cleanup.yaml` is now the exact render of its schema node (description, `Minimum: 0.`, `Default: 60.`); wording lives in the schema description only (`core/config-schema/cleanup.schema.yaml`).
2. `landTargetBudgetGb: 60` added to `defaults.cleanup` in `packages/config/contracts/fixtures/registry-defaults.v1.json`.
3. Default is **60 GiB**. Basis, measured by the lead on 2026-12-05: the shared land target holds about one full build, 266 distinct test binaries (257 in one copy) totalling 31.7 GB in `debug/deps`, 37 GB of `debug/deps` overall, 16 GB of `debug/incremental`, 1.7 GB release, 55 GB in all; its peak was 70 GB. A budget below one build would make every land trim and rebuild everything. The changelog fragment carries the number.
4. The trim runs after each land (`run_land`), reusing `trim_land_target`.
5. `reclaim_refused_land_candidate` takes the destination's merge slot (`acquire_merge_slot(.., 0)`) and passes its lent handle to `remove_land_candidate`, as a land's own release does. A busy slot keeps the candidate with a note.
6. `worktree_not_live` and the custody check now run before any file is rewritten, and the settling runs under the worktree-admin scope (adopted from the merge slot). The scope is dropped before the removal door takes its own.
7. The removal id now hashes `(land id, "delivered", destination oid, writer)`, the same inputs as the evidence digest and `delivered_to`, so a retry after the destination moved opens a new removal instead of an `operation-id-conflict`.
8. `trim_to_budget`: (a) each profile output directory is checked with `symlink_metadata(..).is_dir()` before `read_dir`, so a symlinked directory is never followed (test: `a_symlinked_output_directory_is_never_followed_by_a_trim`); (b) resolved by the merge slot, not a lock of the trim's own. A raw `libc::flock` on `.cargo-lock` was refused by the kernel-lock-primitive door (a kernel lock is taken only inside the holder-lock drivers), so `lock_profile` and its held-lock test are removed. Every land gate builds into the land target while the destination branch's merge slot is held (`LandSession`, prepare through publish), so `trim_land_target` (apps/fgos/src/wiring/worktree.rs, shared by `fgos worktree remove`, `fgos worktree targets` and the land verb) takes that slot through `acquire_merge_slot` with wait 0 for the duration of the trim; the branch is the project trunk, as a land with no explicit target resolves it. A busy slot reports `kept: land in progress`; an unknown trunk reports `kept: land target unknown`. `trim_to_budget` stays a pure function of `(dir, budget, in_use)`. The removed held-lock test has no replacement in the trim: the slot's exclusion is owned by the merge-slot tests in packages/git/rust/tests/land.rs.
9. Every Kept note names the candidate path and `git -C <path> status`, including the early returns (path cannot be resolved, destination cannot be read).
10. Dirt judging is now `dirt_against_destination`: a change of the executable bit that the destination does not hold is not delivered; a staged file equal to the destination gets its own label ("staged file(s) equal to the destination but still staged", with the `git -C <path> restore --staged` verb) instead of "the destination does not hold".
11. Tests: the vacuous freed half is gone. `a_delivered_dead_writers_candidate_holding_an_untracked_file_the_destination_lacks_is_kept` covers the kept note. `a_candidate_delivered_by_tree_equality_with_dirt_the_destination_holds_is_reclaimed` makes the tip a non-ancestor whose tree equals a destination commit, with a dirty tracked `b` whose bytes equal the destination's blob; only the reclaim can free it, and the test asserts it is freed and removed.

## Trim rules

- Only `deps`, `build`, `incremental` and `.fingerprint` entries are removed, oldest first, until the target is under budget.
- The directory must carry `CACHEDIR.TAG`; symlinks are never followed; a target in use, or one whose branch's merge slot a land holds, is not trimmed.

## Results

All commands ran with `--jobs 2`, one crate at a time, with `--target-dir .fgos/runtime/tmp/cargo-target` (the default target is read-only here).

- `cargo test -p fgos-git --test incidents`: 30 passed.
- `cargo test -p fgos-distribution --test targets`: 10 passed.
- `cargo test -p fgos-supervision --test land`: 125 passed.
- `cargo test -p fgos-config --test registry_defaults`: 3 passed.
- `cargo build -p fgos`: ok.
- `cargo fmt --all --check` from the worktree root: clean.
- `cargo clippy -p <crate> --all-targets --no-deps -- -D warnings`: clean for `fgos-git`, `fgos-distribution`, `fgos-supervision`.

## Notes

- A land's worktree removal through the land verb already trims inside `worktree::run`, and the land now trims once more after it settles; the second pass finds the target within budget and only measures it.
- The scratch target directory `.fgos/runtime/tmp/cargo-target` in this worktree is ignored and goes with the worktree's removal.

## Step 4: land candidates on this machine (lead, 2026-12-05 16:25, main at f5471314fb)

22 candidates remain under `.fgos/runtime/git-candidates` (19 GB). Since the brief's count of 19, three were added and none freed, except
`land-3090224-…` (today's 261204-1306 phase 3 land), which the old release freed. Each state below is computed from the real
repository: `delivered` means the tip is on main or its tree equals a main commit; `not proven` means a land with the same
subject reached main, but its own change has a different patch (the successful retry carried later fixes, or main moved
under it), so delivery cannot be shown from the commits. Every dirty file is a generated file the land gates rewrite
(`mutation-census.v1.json`, `rules.json`, `AGENTS.md`, a rendered skill).

| candidate | size | tip | land subject | state | dirty files |
|---|---|---|---|---|---|
| `land-100818-1795805293147751311-1-TjS4U5` | 867M | `accae590d7` | land ready-plan-runs-unattended/p03 | delivered: tree equals 2d6ff61e1d | packages/git/contracts/mutation-census.v1.json |
| `land-119193-1796153448259007623-1-Wa7sli` | 883M | `0a96b28d1c` | land 261201-1240-land-judges-only-what-it-writes/p03b | delivered: tree equals 285ed4bc0b | AGENTS.md |
| `land-1242781-1795719479380462290-1-8vJ4Jr` | 856M | `039296c8c4` | land head-run-own-failure-domain/p01 | not proven: same-subject land 809ec35c05 differs | packages/git/contracts/mutation-census.v1.json |
| `land-1710160-1796404530584191115-1-30AKP6` | 899M | `2b995e2662` | land tiers-0-8-late-rows/p03 | not proven: same-subject land 905692d06d differs | packages/git/contracts/mutation-census.v1.json |
| `land-1724812-1795803585030810800-3-fdPCiA` | 867M | `89079bd75a` | land ready-plan-runs-unattended/p01 | not proven: same-subject land f0348e3f07 differs | .fgos/instructions/effective/rules.json AGENTS.md |
| `land-1905484-1795803724941038790-1-6B4sWm` | 867M | `a52f4c30cd` | land ready-plan-runs-unattended/p02 | not proven: same-subject land c36df922e6 differs | .fgos/instructions/effective/rules.json AGENTS.md |
| `land-2017062-1795803811240049631-1-x8PvGg` | 867M | `72218b31e4` | land ready-plan-runs-unattended/p01 | not proven: same-subject land f0348e3f07 differs | .fgos/instructions/effective/rules.json AGENTS.md |
| `land-2122657-1795778684321459087-1-If4apG` | 866M | `b9e8a0daed` | land shaper-worktree/p03 | not proven: same-subject land 02cc221e55 differs | none |
| `land-2134217-1795803907631014316-1-Imycqz` | 867M | `850c759120` | land h2-step2-core-write-door/p01 | not proven: same-subject land 712f1b9028 differs | .fgos/instructions/effective/rules.json AGENTS.md |
| `land-2267602-1795711037028845917-1-2bQ0wE` | 853M | `a617c129e1` | land orchestration-skeleton/p05c | delivered: tree equals b1337a2401 | packages/git/contracts/mutation-census.v1.json |
| `land-2294930-1796458477138876322-1-zVtalW` | 900M | `b4f8d6a4e0` | land agent-shell-pinned-bash/p03 | not proven: same-subject land d09e1689d8 differs | packages/git/contracts/mutation-census.v1.json |
| `land-235191-1796389253449175336-1-UaOsQj` | 899M | `41ebc30e1e` | land tier-9-surface/p10 | not proven: same-subject land 272db3fbae differs | .agents/skills/fgos-supervisor/SKILL.md packages/git/contracts/mutation-census.v1.json |
| `land-2528311-1795804108665680559-1-HJdqu3` | 868M | `82aecee4c3` | land h2-step2-core-write-door/p07 | not proven: same-subject land da775af821 5216bb90ef differs | .fgos/instructions/effective/rules.json AGENTS.md |
| `land-2840512-1796189740688971936-3-dGR5Xl` | 885M | `2ff0bffe36` | land 261202-0538-tier-0-process-and-shared-leaves-one-door/p03c | not proven: same-subject land 94df9e36c2 differs | packages/git/contracts/mutation-census.v1.json |
| `land-3600951-1796312952382491331-3-qniSdd` | 895M | `4d4066ed49` | land tiers-0-3-late-rows/p07-r3 | not proven: same-subject land d8918b74ee differs | packages/git/contracts/mutation-census.v1.json |
| `land-3813220-1796206936170041674-2-vgah5Y` | 216M | `5a73b21cb0` | plan(261201-1206-component-authority-decision-kinds-and-rendered-prose): phase 10 done | delivered: tip on main | none |
| `land-4047780-1795595622666185514-1-GwaIUi` | 839M | `086de584d2` | land heads-operate-without-owner/p06 | not proven: same-subject land 47b3371219 differs | packages/git/contracts/mutation-census.v1.json |
| `land-4113271-1795802396251748843-5-R5Dmy1` | 867M | `4c517e9876` | land ready-plan-runs-unattended/p02 | not proven: same-subject land c36df922e6 differs | .fgos/instructions/effective/rules.json AGENTS.md |
| `land-455858-1795805618956537080-2-WRkgyp` | 867M | `eff2164312` | land ready-plan-runs-unattended/p03 | not proven: same-subject land 7c04d297ca differs | packages/git/contracts/mutation-census.v1.json |
| `land-479983-1795788982703920782-1-fcDFaA` | 866M | `0b83cb2723` | land plan-footprint-overlap-warns/p03 | not proven: same-subject land a2ca43c722 differs | .fgos/instructions/effective/rules.json |
| `land-569189-1795802577920898343-1-5IClxi` | 867M | `f1bd982af9` | land ready-plan-runs-unattended/p02 | not proven: same-subject land c36df922e6 differs | .fgos/instructions/effective/rules.json AGENTS.md |
| `land-805433-1795719224485507736-1-Z6R3xt` | 856M | `bcc851863d` | land head-run-own-failure-domain/p01 | not proven: same-subject land 809ec35c05 differs | packages/git/contracts/mutation-census.v1.json |

- **Delivered (4):** `land-100818-…`, `land-119193-…` and `land-2267602-…` are delivered by tree equality, and their dirt is a generated file.
  `land-3813220-…` has its tip on main and is clean. The new reclaim frees the first three only when their dirt equals
  main's bytes at that path. Otherwise it keeps them and names the file. Host step 2 (supervisor, after activation):
  `fgos worktree remove <path> --delivered-to main`.
- **Not proven (18):** kept, never removed. Each note names the path, the unmerged commit and the dirty files, with
  `git -C <path> status` and `fgos worktree remove <path> --delivered-to main --discard-ignored` as the verbs. They go
  in the closing report. Removing them needs a person to judge each one.

## After the land (lead)

- Landed at `f5471314fb`; land gates passed, including `test/architecture.test.mjs`. An earlier attempt was refused there
  because a raw `libc::flock` sat outside the kernel-lock-primitive door; the second fix round replaced it with the merge slot.
- The land ran on the activated release, which predates this phase. Its result therefore had no `landTarget`, and its
  free pass used the old rules. The trim and the reclaim take effect once a release with this change is activated.
- Land target today: 55 GB, against the new default budget of 60 GiB. Free disk: 59 GB of 457 GB (87% used).
- **Criterion 7, debt-ok part (free disk over a day of lands after activation):** waits on activation of a release with
  this phase. The closing report records it or names it as debt.
- **Review nits deferred:** the trim measures the whole target on every land, which is seconds against a gate of
  minutes. Nested `<target>/<triple>/<profile>` directories are not trimmed; the land target builds only for the native
  target.
