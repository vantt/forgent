# Status: 8 of 11 phases landed; phases 2 and 9 parked; phase 6 waits on them

Lead `head:lead-forgent-261205-0611-stabil-be5d3`, 2026-12-05 19:21-22:10 (Asia/Saigon).

## Landed (each reviewed by an independent reviewer; every blocking finding fixed and re-checked)

| Phase | Row | What landed | Proof |
|---|---|---|---|
| 1 | p-v5ee3ud76g | Land footprint check and the confined run door accept a literally listed `.fgos/` file; unlisted and wildcard-only `.fgos/` paths stay refused | `fgos-supervision --test land` 126, `fgos-git --test scoped_commit_sync` 41 |
| 3 | p-ynyv25kr3d | Every `fgctl` test run pins `docLocate.modelSource` to a local folder (through the config fixture helper); the cause report names the real cause (a since-retired case spawned `fgctl` directly, so the seed never ran; release log line 9522) | the land gate ran `fgctl-init-download-sources.test.mjs` green |
| 4 | p-ah335xpqcj | `activated_host_bin` resolves `releases/<artifactDigest>` by the launcher's rule and refuses a disagreeing `releasePath` and a bad digest | `fgos-host-runtime --test activation` 6; callers' fixtures moved to digest-named releases |
| 5 | p-q5zrq4pisc | Operation choice reads `run.json`/`result.json` through `readAgentFileSync` with an 8 MiB cap | the over-cap test fails without the cap and passes with it |
| 7 | p-gujymqbnry | A head's send is stamped with its Identity role; a reply to its ended name, or to a role alias with no live holder, is held for the role and claimed by its next holder; snapshot version 4 when a header holds `reply_role` | mailbox core owning proofs, `-p fgos --test mailbox_routes` 63 |
| 8 | p-ytkdj7qfho | `fgos git status <ticket>`: record, journal parts, bounded log tail and the live members of a running ticket, read-only, for lead and supervisor | permissions, head_request (socket) and git_incidents tests |
| 10 | p-ym7iigm6yp | The supervisor's request socket forwards `land --catch-up` (no other flag); every other persona refused; supervisor skill and CLI help updated | permissions 19, head_request 103, manifest 14 |
| 11 | p-xfesr7xwgr | Cause: the coding shaping skill said "commit" with no door; it now points at `fgos session save` and `fgos land --branch discussion/<dir>`; the owning proof saves two rounds and lands the discussion branch | `-p fgos session_write_publish` 2 |

## Parked

- **Phase 2 (p-q3vwjxfg6o)** on owner question q-zcv6rdywvm. Cause proven by reproduction (`reports/lead-261205-2039-phase-02-e0463-cause.md` on the branch, evidence in `reports/lead-261205-2039-phase-02-e0463-log-evidence.md`): cargo releases its build-directory lock before doc-tests, and any other build into the shared target rewrites the same rlib mid-run. A lock covers only gates: worktree builds also write the shared target. Branch `stabilize-land-door-gate-and-reads/p02` holds the lock attempt, unlanded.
- **Phase 9 (p-5bqyx2ukp7)** on a release: the activated release's run door refuses the `.fgos/config.yaml` write (`write-outside-footprint`), which is the defect phase 1 fixed on main.

## Open for phase 6 (integration)

- Criterion 3: the unreachable-remote run (`FGCTL_TEST_MODEL_SOURCE=https://127.0.0.1:1`) needs a host that can build `fgctl`; neither the lead nor a unit sandbox can.
- Criterion 7: the live read of `fgos git status <ticket>` from a confined head needs a release carrying phase 8.
- Changelog entries for user-visible changes (phases 7, 8, 10) and the source rows set `done`.

## Follow-ups seen (not in this plan's scope)

- `test/rust-host/fgctl-init.test.mjs:328` spawns `fgctl` directly (no seed, no model-source pin).
- Node's host-binary resolver (`src/util/host-bin-path.mjs`) follows the digest only, while Rust now also refuses a disagreeing `releasePath`: the rule is written four times.
- Units cannot run `cargo` on the default target (read-only in the sandbox) and need `--target-dir`; scripts and compound commands are refused in headless units.
- The phase-7 widen of `packages/mailbox/contracts/frame.v1.txt` (ticket c-62916, answered `added`) does not appear in `plan.md` on main.
