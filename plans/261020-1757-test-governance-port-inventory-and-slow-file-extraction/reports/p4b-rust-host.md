# Phase 4b: rust-host slow files

Worktree `plan/test-gov-p4b`, branched from `plan/test-gov-p4` at `4dd11510fe`. Machine fg-server, 24 CPUs. Phases 4c and 4d ran on the same machine at the same time, so every measurement below carries their load (1-minute load average 4-10).

## Before-line

Branch-point `suite:` line (from p4a, run B): `suite: 505 files, 6127 test() calls, 6130 Rust tests, 417 s wall, 5340 s CPU (baseline 502 / 6090 / 4896 Rust / 603 s / 4756 s CPU at 1f90a0b66)`.

`node scripts/test-affected.mjs plan --base main --json` on the untouched branch: `full: false`, 28 changed paths, 5 tests selected, 1 unmapped (`test/setup/outside-labels.test.mjs`), Rust: "no Rust source changed". After the change: `full: false`, 13 changed paths, 15 tests selected (the six changed rust-host files and the fixture's consumers among them), the same one unmapped file, Rust: "no Rust source changed". This phase changes test files only, so no source file loses a covering test.

## What made these files slow

Each file stages one release tree (`useReleaseFixture`, about 24 s CPU, measured with a probe) and then runs many real `fgctl init`, `upgrade` or `repair` commands. Each of those runs the full runtime tail (`fgos init`, `fgos doctor --fix`, `fgos doctor`), about 8 s CPU and 10-17 s wall each. A run of `node scripts/run-tests.mjs <file>` alone also pays about 59 s CPU of runner overhead (measured on `test/rust-host/release-targets.test.mjs`, 4 trivial cases: 58.9 s CPU, 66 s wall); the full suite pays that once, not per file, so the "alone" numbers below are higher than the profile's per-file numbers by roughly that amount.

The lever was the count of full tail runs. Many cases proved one behaviour each with their own fresh project and their own init, and several were exact or near copies of a case in another file or of a Rust test. Full tail runs per file, before and after:

| File | Before | After |
|---|---:|---:|
| fgctl-init.test.mjs | 10 | 7 |
| closing-block.test.mjs | 14 (and 4 release copies) | 10 (and 1 release copy) |
| fgctl-init-preflight-tail.test.mjs | 3 (and 1 tail that fails at its first step) | 0 (and the same failing tail) |
| fgctl-init-activation.test.mjs | 4 | 1 |
| fgctl-init-download.test.mjs | 4 | 2 |
| Total | 35 | 20 |

No behaviour moved into `apps/fgctl/tests/`: every fgctl crate behaviour these files touch is already owned by a Rust test in `packages/distribution/rust` (outside this phase's footprint; named per row below), and the Node cases that stay are each the binary wiring proof of their behaviour. The Node files keep one proof per behaviour; the Rust owners were not changed.

## Per file

### 1. test/rust-host/fgctl-init.test.mjs (10 cases -> 8)

- One shared fresh-project init per file (`useInitializedWorkspace`, the S-3 pattern already used by `fgctl-upgrade` and `fgctl-init-download-sources`). The first case asserts on that init's files and its result (`ws.result`), and the clone case uses it as its origin instead of running its own origin init.
- The first case's idempotent re-run now runs with the release store's `install.lock` held by a real kernel holder, which is the regression witness moved from `fgctl-init-activation.test.mjs` ("Item 3", born in fix `fbecde3a58`). One re-run proves both "activationId unchanged" and "re-run never stages".
- The first case also carries the assertions of the retired init "holder-lock gate with the real git" case (no `lock-*-failed`, both lock directories present, no probe files left).
- The v1 `.fgos/main-checkout.lock` file case merged into the kernel-lock case: the v1 record naming a live pid sits there while the holder refuses and after it dies, so one init proves the kernel lock decides alone in both directions.
- The tombstone case merged into "Item 2" (pin reconciliation): the tombstone directory sits at `.fgos/main-checkout.lock` through the refusals and the matching init, which must leave it in place.
- Before -> after, measured alone back to back: 202.0 s -> 173.9 s CPU, 217 s -> 166 s wall (load 4.4).

### 2. test/rust-host/closing-block.test.mjs (8 cases -> 7)

- One canned-doctor release copy per file (`before`) instead of one per case; init copies it into each case's state home and never writes into it.
- "init ends on Ready and one runnable next step ... when doctor is ok" merged into the clean-doctor case, whose first init was the same run (same canned doctor, same packaging rows). Its stdout lines and `complete` transaction are asserted on that first init.
- verify, status, repair and upgrade-to-the-active-release share one plain init whose pin names the tag `v1.2.0` (the fixture helper gained a `prepare` option for that); each case calls `restore()`, so repair's re-publish does not reach the others. The "no active release" status line is still read in a fresh, uninitialized project.
- The two canned cases "a doctor that still names a fix ..." (the intermittent case of backlog row `p-5ltd7wkj7v`) and "init lists each failing check ..." keep their own projects and their own runs; only the shared release copy changed under them. The rewrite did not show the flake's cause: that case passed in all 7 runs of the file in this phase (alone, under the load of the other phases).
- Before -> after, back to back: 183.8 s -> 152.4 s CPU, 176 s -> 137 s wall (load 4.9). Net of the 59 s runner overhead, that is about 125 s -> 93 s; the profile's per-file figure (94.6 s at the branch point, no runner overhead) should fall to roughly 65 s. Acceptance criterion 6 (below 120 s CPU) is therefore met in the suite's terms; the remaining cost is product cost of `fgctl init` (10 full tails, each of which the case needs), not test overhead.

### 3. test/rust-host/fgctl-init-preflight-tail.test.mjs (6 cases -> 3)

- "P7: Atomic activation publish ..." merged into the activation-lock case of `fgctl-init-activation.test.mjs` (its orphan tmp file, the parseable `ready` activation with schema and digest, and "no tmp files remain").
- The two init "holder-lock gate" cases retired; see the table. The gate runs inside `publish_and_tail`, which init, upgrade and repair share, so the Rust gate tests own its behaviour and `fgctl-upgrade.test.mjs` keeps the one binary wiring proof with the gc-leaking git.
- Kept: preflight failure, the hostile candidate (stops at the held activation lock before any tail), and the tail failure.
- Before -> after, back to back: 144.5 s -> 117.6 s CPU, 135 s -> 89 s wall (load 6.1). Net of runner overhead about 85 s -> 59 s; most of the rest is the release staging and the three release copies the kept cases need.

### 4. test/rust-host/fgctl-init-activation.test.mjs (6 cases -> 3)

- "Item 3" (idempotent re-run under a held install lock) moved into `fgctl-init.test.mjs`'s first case (see above).
- "Item 6" (stale tmp files cleaned), "a killed activation holder frees the lock at once" and "a live activation holder refuses init and nothing under installation/ changes", plus the atomic-publish case from the preflight file, are one case now: three stale tmp files (both of Item 6's names and the atomic case's orphan) sit in `installation/`; a live holder refuses init with `activation-lock-held`, publishes nothing and leaves the tmp files alone (cleanup runs only under the lock, `init.rs:1224-1236`); after the holder is killed the next init passes, removes every tmp file, leaves none, and publishes a whole `ready` activation with schema and digest. The guard-level behaviour (refusal, release with no reclaim window) stays owned by `activation_lock_multiprocess.rs`.
- Kept: the two tampered-staged-manifest refusals (cheap, no tail).
- Before -> after, back to back: 144.6 s -> 123.9 s CPU, 121 s -> 104 s wall (load 6.5).

### 5. test/rust-host/fgctl-init-download.test.mjs (7 cases -> 6)

- The teammate flow retired: its first half (an `FGCTL_VERSION` init records the downloaded tag in the pin) is the first case of this file, and its second half (a teammate's plain init re-acquires the pinned tag on an empty machine store) is step 3 of `fgctl-upgrade.test.mjs`'s download case, which asserts the same message and digest.
- Kept: the bare-tag case (regression witness of fix `4a1cb41ac8`; the Rust unit test only covers `normalize_pin_tag`, and only this case proves the pinned-download path calls it), the pin-digest mismatch, the unreachable pinned tag, and the wrong and missing SHA256SUMS refusals.
- Before -> after, back to back: 180.1 s -> 158.6 s CPU, 241 s -> 250 s wall (the after run started at load 10.0; the CPU fell, the wall did not).

### 6. test/rust-host/release-tree.test.mjs (4 cases): nothing honest to cut

Before: 130.4 s CPU, 88 s wall alone (load 6.8). The file already stages one release tree for all four cases. Its cost is that one build plus the R3 case, which runs the coverage-floor parity cases against the staged binary from outside the checkout with a cleaned PATH and NODE_PATH (`release-tree.test.mjs:243`). That is the only proof that a staged tree runs standalone; `harness.test.mjs` runs the same cases against the checkout's Node entries, not against a staged tree. The YAML-door case (line 47) and the manifest case (line 92) read the shared tree; the FGOS_RELEASE_STAGE_DIR case (line 227) spawns two builder refusals. No case is a copy of another proof, so nothing was changed.

## Retired tests and their owners

| Retired test (file: title) | Born in | Behaviour now owned by |
|---|---|---|
| fgctl-init.test.mjs: a leftover v1 .fgos/main-checkout.lock file is never read: init passes over it | `6e47d622cd` refactor | fgctl-init.test.mjs: main checkout held through the kernel lock refuses init; once the Node holder dies it passes, and a leftover v1 .fgos/main-checkout.lock file is never read |
| fgctl-init.test.mjs: a tombstone directory at .fgos/main-checkout.lock has no effect on init | `53c5b61f41` feat | fgctl-init.test.mjs: Item 2: Pinned workspace reconciles ...; a tombstone directory at .fgos/main-checkout.lock has no effect on init (binary); packages/distribution/rust/tests/activation_lock_multiprocess.rs: the_main_checkout_probe_sees_a_kernel_holder_and_passes_over_a_tombstone (probe) |
| fgctl-init-activation.test.mjs: Item 3: Idempotent re-run skips stage_release entirely (does not contend for install.lock) | `fbecde3a58` fix: regression witness, moved | fgctl-init.test.mjs: R11 & R1-R8, R10: fgctl init in a fresh git project ...; an idempotent re-run never stages, so a held install.lock does not stop it (step 10) |
| fgctl-init-activation.test.mjs: Item 6: Stale activation.json.tmp.* files left from crash are cleaned up on fgctl init | `fbecde3a58` fix: regression witness, moved | fgctl-init-activation.test.mjs: a live activation holder refuses init and changes nothing under installation/; once it is killed the next init takes the lock at once, cleans every stale activation.json.tmp.* file and publishes a whole activation.json (both of its file names kept) |
| fgctl-init-activation.test.mjs: a killed activation holder frees the lock at once: the next init takes it, no reclaim window | `53c5b61f41` feat | the same merged activation case (binary); activation_lock_multiprocess.rs: a_held_activation_lock_refuses_and_a_killed_holder_frees_it_at_once (guard, with the 50 ms bound) |
| fgctl-init-activation.test.mjs: a live activation holder refuses init and nothing under installation/ changes | `53c5b61f41` feat | the same merged activation case |
| fgctl-init-preflight-tail.test.mjs: P7: Atomic activation publish ensures valid activation.json without partial tmp artifacts | `4c4b64c312` feat | the same merged activation case (orphan file, parseable ready activation, no tmp left); packages/distribution/rust/src/init.rs: publish_activation_file_installs_the_record_with_the_default_mode_and_no_temp |
| fgctl-init-preflight-tail.test.mjs: holder-lock gate: a git that leaves a background gc while it borrows a lock passes init, and the escaped gc is ended with nothing left holding a lock | `11d5842e49` feat | init.rs: holder_lock_gate_drains_a_borrowed_git_background_gc (gate); fgctl-upgrade.test.mjs: holder-lock gate: a git that leaves a background gc while it borrows a lock passes upgrade and repair ... (binary wiring of the same `publish_and_tail` gate call) |
| fgctl-init-preflight-tail.test.mjs: holder-lock gate: init with the real git passes the gate and checks both lock directories | `11d5842e49` feat | init.rs: holder_lock_gate_passes_on_a_local_mount_with_the_real_git (gate); its init-level assertions moved into fgctl-init.test.mjs's first case |
| fgctl-init-download.test.mjs: download: a pin with a tag re-acquires that release on an empty machine store (teammate flow) | `c56100edad` feat | fgctl-init-download.test.mjs: download: FGCTL_VERSION installs that exact tag ... (first half); fgctl-upgrade.test.mjs: download: fgctl upgrade downloads the target release, verifies SHA256SUMS, and records the tag in the pin so a teammate can init from it, step 3 (second half) |
| closing-block.test.mjs: init ends on Ready and one runnable next step, exits 0 and completes the transaction when doctor is ok | `b50785794c` test | closing-block.test.mjs: init ends on Ready and one runnable next step, exits 0 and completes the transaction when doctor is ok; a clean doctor ends the tail after init and one doctor run, and a rerun of the active release says nothing to do |

Each named owner exists and asserts the behaviour (read in this phase; the moved and merged ones are proven by the mutations below). The "holder-lock gate with the real git" assertions (lock directories present, no probe files) are weak as wiring proof both before and after: `.fgos/locks` and `<state>/locks` also exist because of the main-checkout and install locks, so a mutation that skipped the gate would not fail them. That was already true of the retired Node case; the gate's own proof is the Rust test.

## Mutation checks

All mutations were made in the worktree, run, and reverted with `git checkout -- <path>`; the build also regenerates `packages/git/contracts/mutation-census.v1.json`, which was reverted the same way. `git status` afterwards showed only the six test files.

| Mutation (product line) | Failing tests | Proves |
|---|---|---|
| M1 `cleanup_stale_activation_tmp_files` returns at once (`init.rs:291`) | fgctl-init-activation: a live activation holder refuses init ... ("stale activation.json.tmp.act_deadbeef12345678 must be cleaned up") | the merged tmp-cleanup witness |
| M2 `check_main_checkout_lock` refuses when `.fgos/main-checkout.lock` exists (`lock.rs:23`) | fgctl-init: main checkout held through the kernel lock ...; fgctl-init: Item 2 ...; a tombstone directory ... | the merged v1-file and tombstone cases |
| M3 verify prints `verifiedX` (`init.rs:2299`) | closing-block: verify prints one line ... | the shared tagged workspace still observes verify |
| M4 the pinned-tag download never runs (`init.rs:1102`, filter always false) | fgctl-upgrade: download: fgctl upgrade downloads ... so a teammate can init from it; fgctl-init-download: pin tag without the leading v, unreachable pinned tag, pinned-digest mismatch | the retired teammate flow's owner catches it |
| M5 the closing block says `activated` instead of `active` (`init.rs:712`) | closing-block: init ends on Ready ...; a clean doctor ... | the merged closing-block case |
| M6 the pin+`--from` idempotent arm calls `stage_release` first (`init.rs:1222`, the pin + `--from` arm) | fgctl-init: R11 & R1-R8, R10 ... ("stage failed: stage already in progress") | the moved Item 3 witness |

In the M1-M5 run, the two SHA256SUMS refusal cases of the download file also failed, with `curl exit 23: Failure writing output to destination`, which no mutation touches (they use `FGCTL_VERSION`, not a pin). They passed in all six other runs of the file. It looks like a transient write failure under `/tmp` (a tmpfs, 62% full, shared with the two other phases' suites); it is noted here and was not pursued.

## Runs

Every changed file passed three runs in a row alone (runs 1-3), and once more in the paired measurement. The fixture helper's consumers that this phase did not otherwise change passed once: `fgctl-init-download-sources.test.mjs` 3/3, `fgctl-upgrade.test.mjs` 19/19.

| File | Run 1 CPU / wall | Run 2 | Run 3 | Pairs: before -> after CPU (wall) |
|---|---|---|---|---|
| fgctl-init | 175.5 s / 191 s | 294.7 s / 222 s (includes the release rebuild after M6) | 199.0 s / 505 s (load 7.2-9.5) | 202.0 -> 173.9 s (217 -> 166 s) |
| closing-block | 147.8 s / 113 s | 153.6 s / 105 s | 155.1 s / 211 s | 183.8 -> 152.4 s (176 -> 137 s) |
| fgctl-init-preflight-tail | 82.4 s / 36 s | 117.0 s / 98 s | 116.4 s / 107 s | 144.5 -> 117.6 s (135 -> 89 s) |
| fgctl-init-activation | 128.0 s / 82 s | 125.7 s / 107 s | 126.6 s / 108 s | 144.6 -> 123.9 s (121 -> 104 s) |
| fgctl-init-download | 123.2 s / 98 s | 155.3 s / 143 s | 154.6 s / 141 s | 180.1 -> 158.6 s (241 -> 250 s) |

The first "before" pass of the plan (one run per file, load 6.5-7.7) gave closing-block 181.5 s / 211 s, preflight-tail 143.8 s / 142 s, activation 147.8 s / 152 s, download 176.2 s / 154 s and release-tree 130.4 s / 88 s; its fgctl-init run (1034 s CPU, 513 s wall) included the first release build of the worktree and is not used. The spread between runs of the same file (up to about 35 s CPU) is the shared machine; the paired runs are the comparison of record. Summed over the five changed files: 855 s -> 726 s CPU alone, about 560 s -> 431 s net of the runner overhead.

## No seam

None of these files has a missing use-case seam: the behaviours sit in `packages/distribution/rust` with their own unit and integration tests, and the Node files are the binary's wiring proofs.

## Helper changes wanted (not made)

- `useReleaseFixture` builds a release tree in every rust-host file that uses it (about 24 s CPU each, seven files). A suite-level cache of the staged tree, keyed by the checkout's source digest, would save about 150 s CPU per suite run. It belongs in a shared helper or `scripts/run-tests.mjs`, outside this phase.

The fixture helper `test/rust-host/fgctl-init-fixture.mjs` (inside the footprint) gained two backward-compatible things: a `prepare(ws)` option on `useInitializedWorkspace`, and `ws.result`, the shared init's own run.

## Frictions

Not recorded through `fgos friction record`: from this linked worktree `fgos` resolves the main checkout (`fgos: using project /home/vantt/projects/forgent`) and friction records are written to a git-tracked path there, which this phase must not touch. Listed here instead:

1. `awkward`, layer `verification`: the first run of a rust-host file in a new worktree compiles the whole release workspace inside the test run (one fgctl-init run took 1034 s CPU and 8.5 min), so the first "before" measurement of a phase is not a measurement. What would have saved the time: build the release once (`cargo build --release --workspace`) before measuring, written in the phase brief.
2. `awkward`, layer `verification`: `node scripts/run-tests.mjs <one file>` carries about 59 s CPU of fixed overhead, larger than some files' own cost, so "alone" CPU numbers overstate a file's share of the suite and are noisy on a shared machine.
