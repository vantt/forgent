---
contract: plan-v1
title: "The native addon and dev host test files stage small stub bytes instead of real binaries"
status: running
blockedBy: []
lead: head:lead-forgent-261222-2218-native-d7181
host: fg-server-sqs7es
base: 88ada413fe5a40d6c68b9e43657f623bc8da34b0
source:
  - p-fqka5xu435
footprint:
  - plans/261222-2218-native-addon-dev-host-small-fixtures/**
  - test/distribution/native-addon.test.mjs
  - test/rust-host/dev-host.test.mjs
created: 2026-12-22
---

# The native addon and dev host test files stage small stub bytes instead of real binaries

## Outcome

`test/distribution/native-addon.test.mjs` and `test/rust-host/dev-host.test.mjs` prove the same staging and launcher
behaviour as today, but a case copies a real binary only where the code under test loads it. Both files finish within
their existing limits on a loaded machine.

The cause is disk writes, not computing. The staged debug host is 346 MB and the addon 102 MB, and nearly every case
copies both through a stub cargo, the publish step and, in the dev host file, the per-run directory. Under load
`native-addon.test.mjs` took 16 min 43 s for 43 s of CPU
(`plans/261218-1525-land-gate-failure-causes/reports/phase-03-cause.md`) and was killed at the 600 s file limit.

### Which bytes must be real

| Consumer | Loads or runs the file? | Bytes |
|---|---|---|
| `publishGitAddon`, `intactGitAddon` without `load`, `nativeAddonComponent` | no, they copy and hash | stub |
| `reuseGitAddon`, `ensureAddonForScript` | load the addon; only check that the host exists | real addon, stub host |
| `scripts/run-rust-dev-host.mjs` | loads the addon (process scan in `releaseRunDir`) and runs the host | real addon, stub host script |

### Why the dev host file needs no real host

- The real host started by the real launcher is already proved by `test/rust-host/help-routes.test.mjs`, "fgos --help
  --json through the fgos:dev door is the whole manifest".
- The host's check of a dev manifest is not proved by the dev host file today. Its call, `config show`, exits 0 even with
  `FGOS_ACTIVE_MANIFEST_PATH` naming a missing file (tried on 2026-12-22). The check runs for pack verbs, and
  `test/architecture.test.mjs` runs one (`coding authority model`) on the host and manifest that
  `scripts/run-tests.mjs` staged. It starts that host directly, not through the launcher.
- What the dev host file owns is the launcher: working directory, exit code, stderr, cargo output location, symlink
  refusal and run directory clean-up. A stub host shows each of these.
- The concurrent case compares digests of the run directory's host with the host cargo produced. The launcher copies and
  hashes those bytes and never reads their meaning, so a stub proves the same copy, isolation and clean-up.
- The host's own hook behaviour is owned by Rust tests: `apps/fgos/tests/cli_tests.rs` runs `hook dispatch-decide`, and
  `apps/fgos/tests/mailbox_routes.rs` and `apps/fgos/src/routing.rs` prove the refusal of an unknown hook kind.
- `ensureGitAddon()` in the fixture copies nothing: `scripts/git-addon.mjs` exports the reuse-or-build door under that
  name, and `scripts/run-tests.mjs` stages the checkout before any test file starts, so the call reuses that stage.

### Measured on scratch copies (2026-12-22, fg-server)

The three dev host parts and the native addon file ran at the same time, with the limits unchanged.

| File | Result | Wall | Written |
|---|---|---|---|
| native addon, whole file | 12 of 12 pass | 10.5 s and 12.1 s (two runs) | 0.41 GB |
| dev host, in three parts | 9 of 9 pass | 13.6 s, 19.6 s, 20.5 s | 1.5 GB in total |

IO pressure (`some avg10`) was 6 to 31 % for the dev host runs and 27 to 42 % for the 12.1 s native addon run. In that
heavier window a dev host case that still used the real host hit its 30 s spawn limit, so no dev host case keeps it.

### Rejected

- Raising the time limits: it hides the cost and slows every run.
- Hard links or copy-on-write clones: the disk is ext4, which has no clones, and a hard link changes the inode data
  that the loader's hash cache keys on.
- Stripping the addon: it only halves the size (50 MB) and adds a tool dependency.
- Changing the launcher or the stage door: the copies there are what keeps a published directory immutable.

## Acceptance criteria

1. [core] No case in the two files copies the real host. The real addon is used only where the code under test loads it:
   `rg -n "built.hostBin|built.addon|nativeBinary" test/distribution/native-addon.test.mjs test/rust-host/dev-host.test.mjs`
   shows only such uses.
2. [core] Every behaviour named by a test title in the two files at `base` is still asserted, or the commit message names
   the test that owns it.
3. [core] Each file passes three times in a row through `node scripts/run-tests.mjs <file>`, with the two files running at
   the same time, inside the existing 600 s file limit and 20 to 30 s case limits, none of them raised.
4. [core] Measured with `/usr/bin/time -f %O` (512-byte blocks) on an already staged checkout, the native addon file
   writes under 1 GB and the dev host file under 2 GB.
5. [core] The closing gate shows no new red against the branch point.

## Non-goals

- Any change to `scripts/`, to the time limits or to the size of the debug binaries.
- `test/rust-host/help-routes.test.mjs`: it owns the proof with the real host and stays as it is.
- Refreshing `test/suite-baseline.json`: its weights come from a recorded full `npm test` run.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| stub addon and host bytes inside the two test files | `packaging-distribution` | test fixtures only; no new module, verb or contract |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Stage stub bytes in both test files](phase-01-stub-bytes.md) | - | `test/distribution/native-addon.test.mjs`, `test/rust-host/dev-host.test.mjs` | 1 | running |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the branch | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase in one step: two test files with one cause, no state outside the worktree, and one commit to revert.

## Owner questions

None.

## Risks and rollback

- A stub could hide a fault only the real host shows. The two proofs named above keep the real host covered; the phase
  runs both files.
- The dev host cases still write the real addon, so an extreme disk stall can still reach a 30 s limit. Criteria 3 and 4
  bound this; if a case still times out, record the IO pressure and report it, never raise the limit.
- Rollback: revert the one commit. Only test files change.

impact-analysis: full (`fgos dispatch decide --for impact-analysis --json` answers `in-process`, 2026-12-22). The scope
holds two test files that no other file imports and changes no product symbol, so there is no symbol to query.
