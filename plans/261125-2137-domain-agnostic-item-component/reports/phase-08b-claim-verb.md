# Phase 8b — claim adapter: done

Status: **done** (implementation and requested CLI proof cutover).
Third assignment: `unit-run-1796978636760-4c0989d0/producer/1`.
Second assignment: `unit-run-1796977856371-02b3ef0b/producer/1`.
First assignment: `unit-run-1796976659944-3f6226cc/producer/1`.
Owner direction: `q-zgdzw5lgfm = A`. The first unit's uncommitted work was preserved. No staging, commits, project-origin changes or Work lifecycle calls were made. All test transports used disposable local origins.

Implementation and the two CLI owning-proof updates are complete. The third unit preserved all prior uncommitted work and changed only the two requested proof files and this report. All three checks requested for this unit pass. No plan/frontmatter status was changed. Phase 15 owns maintained spec/changelog work.

## Preserved first-unit work

- Publication grants `refs/fgos/claims/`, explicit claim-mirror fetches and non-force claim pushes; default Event Store fetch policy is unchanged.
- Remote handles exact plan/discussion claim mappings and one-ref deletion through its existing pinned URL, hardened bounded Git child, WAL and receipts. No raw production Git push was added.
- `GitClaims` reuses Publication for objects/local CAS, Event Store seal layout and Remote for transfers. First claims are parentless; successors use the remote claim as parent. Refusals distinguish `held-other-machine:<host>` and `held-claimed:<role>`. Claim facts follow acknowledgement.
- Claim parsing/dispatch supports `--holder`, `--claim-base`, `--advance`, `--release`, `--reason`, `--base`, `--key`; advance/release are exclusive. Preconditions run before remote effects.
- The owning exclusion proof uses two clones of one bare origin, concurrent real adapters, one winning ref/fact, readable refusal, no cross-machine advance/delete and a fast-forward successor from another writer on the winning machine. Publication's transport proof covers events and claims across SHA-1/SHA-256 and files/reftable.

## Required scope additions / deviations — resolved per item

1. **WAL claim release — done.** `packages/git/rust/src/wal.rs` permits an absent target only for a `RemotePush` of one claim destination, one exactly matching `:<destination>` deletion refspec, one matching resource and a present advertised old tip. Remote intent-level tips retain their existing absent sentinels; no fake next object or WAL bypass was introduced. Other remote deletions remain refused. The validator's owning unit proof `remote_deletion_is_valid_only_for_one_bound_claim_release` accepts the release and rejects eleven malformed/non-claim/fetch variants. The previously failing `a_released_claim_frees_the_ref_for_another_holder` now passes through the real adapter.
2. **Canonical CLI registration — done.** `src/cli/command-registry.mjs` now registers claim, all seven flags, examples, its store mutation and external Git effect. The guide distinguishes claim object/ref pushes from work-branch commits/pushes. `node scripts/export-command-selectors.mjs` regenerated `command-manifest.json` and `command-routes.json`; neither was hand-edited. `--check` passes. The built host's `backlog --help --json` lists all seven subcommands including claim and describes its remote effect. Route annotations require no duplicate declaration.
3. **Host lock ordering — done.** The existing repository `work-item-record` mutex moved from rank 65 to **57** in its owning registry, retaining its name, path, scope and full read/check/effect/append critical section. This preserves local base-version and duplicate-check serialization rather than opening a race around the push. Rank 57 precedes seal 58 and is below Git's admission ceiling 60. The host passes its opaque record-lock handle into `GitClaims`; every Remote admission receives a verified borrow, and seal acquisition checks a scope seeded from that borrow. Claim deletion now accepts the same explicit held-handle input as other transfers. The registry's existing proof was extended, not bypassed. New host wiring proof `host_claim_publication_and_release_obey_the_record_lock_order` runs actual host `run_call` with the real Event Store and origin through acquire, successor and release, verifies three acknowledged facts, and reacquires the record mutex afterward. The existing backlog-add suite also passes, including concurrent record writes and duplicate adds.

## Proofs and counts

Earlier Rust transport/WAL/regression logs are local to this host/session at `/tmp/fgos-p08b-second-*.log`. The third unit reran the Node command, backlog-door suite and formatting check below; their output is in its assignment tool transcript.

| Command | Result |
|---|---|
| `ORT_LIB_LOCATION="$HOME/.cache/fgos/ort-static/1.31.1" cargo test -p fgos --test backlog_door` | **16 passed**, 0 failed, 0 ignored; release and new host wiring both pass |
| `cargo test -p fgos-git --test publication --test refs_remote` | publication **44 passed**, 1 ignored (`crash_child`, existing helper); refs_remote **23 passed**, 0 ignored; no failures (child invocations excluded from totals) |
| `cargo test -p fgos-git --lib wal::` | **34 passed**, 0 failed, 0 ignored; 100 unrelated tests filtered |
| `node --test test/holder-lock/registry-contract.test.mjs test/rust-host/command-routes.test.mjs test/cli/fgos-manifest.test.mjs` | **57 passed, 0 failed**, 0 skipped (third-unit rerun) |
| `ORT_LIB_LOCATION="$HOME/.cache/fgos/ort-static/1.31.1" cargo test -p fgos --test backlog_add` (additional regression check) | **20 passed**, 0 failed, 0 ignored |
| `cargo fmt --all -- --check` | pass |
| `git diff --check` | pass |
| `node scripts/export-command-selectors.mjs --check` | pass |
| `"${CARGO_TARGET_DIR:-target}/debug/fgos" backlog --help --json` | exits 0; seven subcommands, including claim |

Third-unit requested tests: **73 passed, 0 failed, 0 ignored/skipped** (Node 57 + backlog-door 16); `cargo fmt --all -- --check` and `git diff --check` pass. No assertions were loosened or existing vectors removed. Cargo emitted three existing vendored `arraydeque` lifetime-style warnings.

Across the recorded suites, requested Rust tests total **117 passed, 0 failed, 1 ignored**. Including the additional backlog-add suite and final Node checks: **194 passed, 0 failed, 1 ignored** (earlier transport/WAL/backlog-add results retained, not rerun by the third unit). Full workspace/npm/release gates were not run; this is not a green integrated release candidate.

WAL tests live in `wal.rs`; `cargo test -p fgos-git --test wal` reports no such integration target. The complete owning `--lib wal::` suite above was run instead.

## Remaining scope request: CLI proof cutover — done

The third assignment admitted and updated exactly these two existing owning proofs:

- **`test/rust-host/fixtures/store-declaration-vectors.json`** — added a true mutation vector for `backlog claim p-1 --holder lead`, with `landsWork: false` and `eventStoreChild: false`. Every existing vector, including false/read rows, remains unchanged. The existing manifest shape-coverage proof now passes.
- **`test/rust-host/command-routes.test.mjs`** — extended the owning backlog route proof from six to seven subcommands with claim's exact generated flags (`dir`, `json`, `help`, `holder`, `claim-base`, `advance`, `release`, `reason`, `base`, `key`) and claim in its ordered `mutates_store` assertion. Every other assertion remains unchanged.

No production changes or further scope additions were needed. No tests were weakened or skipped; all requested checks pass.

## Fourth unit

Assignment: `unit-run-1796978966273-a64116c5/producer/1`. Review fixes only; prior work retained. No staging, commits or Work lifecycle calls.

- Release now passes the holder's checked OID into `delete_claim_ref`. Remote includes it in the request digest and WAL target's old tip, and sends `--force-with-lease=<ref>:<checked-oid>` with the sole `:<ref>` deletion refspec. The lease is a **compare-and-delete**, stricter than the plain delete, and does not force anything. There is no plain force or `+` refspec. The WAL exception remains limited to one exact claim deletion with a present old tip; other deletions remain invalid.
- A rejected release re-reads the remote holder and returns `held-other-machine:<host>` or `held-claimed:<role>`; an uncertain transfer stays unknown. The existing release proof now swaps the checked tip before push's own advertisement, using the existing trusted Git-program injection seam through an explicit-driver constructor. Both another machine's claim and another role's claim survive; refused releases append no fact. No test-only production branch or environment switch was added.
- The owning atomic rejection proof now moves the remote after advertisement and before transfer. Git's per-ref porcelain `!` yields `Rejected`, not `Unknown`, even though the observed tip differs from the WAL old tip; the other atomic destination remains absent. The existing rejection classifier needed no change.
- Host wiring receives the state root explicitly through `run_call_with_state_root`; the test no longer mutates `FGOS_STATE_ROOT`. The normal host entry resolves the same default as before. Reused Remote transfer/WAL, Publication's exact-lease argv pattern and GitDriver's trusted-program seam; no new transport, config or dependency.

Fresh fourth-unit checks (child subprocess helper runs excluded from totals):

| Command | Result |
|---|---|
| `ORT_LIB_LOCATION="$HOME/.cache/fgos/ort-static/1.31.1" cargo test -p fgos --test backlog_door --test backlog_add` | backlog_door **16 passed**, backlog_add **20 passed**; 0 failed/ignored |
| `cargo test -p fgos-git --test publication --test refs_remote` | publication **44 passed**, 1 existing helper ignored; refs_remote **23 passed**; 0 failed |
| `cargo test -p fgos-git --lib wal::` | **34 passed**, 0 failed/ignored; 100 unrelated tests filtered |
| `cargo fmt --all -- --check` | pass |
| `git diff --check` | pass |

Total: **137 passed, 0 failed, 1 ignored**. Logs: `/tmp/fgos-p08b-fourth-backlog.log`, `/tmp/fgos-p08b-fourth-git.log`, `/tmp/fgos-p08b-fourth-wal.log`. Full workspace/npm/release gates were not requested or run. Impact analysis remains degraded: the capability reports in-process GitNexus but exposes no MCP tool in this assignment; source search covered the sole deletion caller and shared transfer/WAL paths. Plain friction ranking required explicit `--dir /home/vantt/projects/forgent`; projected development rules are absent in this worktree. These gaps did not bypass checks or require out-of-scope writes.

## Prior art, impact and friction

Reused Remote's held-handle admission and WAL, Holder-lock's registry/verified borrows/LockScope, Publication's CAS/compaction and Event Store's seal layout. No new lock identity, transport mechanism, config key or runtime dependency was added. Prior record-lock commits `bc00ac6954` and `54b843c950` establish why checks and append remain one critical section. The first unit found the existing `ClaimRef`/door seam through prior backlog commits `b2c5d71d87` and `e64c60d818`.

Impact analysis remains **degraded**: `fgos dispatch decide --for impact-analysis --json --dir /home/vantt/projects/forgent` reports configured/in-process GitNexus, but this assignment exposes no GitNexus MCP tools. Prior CLI impact lookup could not bind this worktree. Source searches checked claim consumers, deletion callers, registry/routing and the common projector; the actual adapter, host wiring, transport and WAL suites provide the executed proof, not a claimed complete blast-radius result.

Friction: the widened scope omits the two existing CLI owning-proof files required by registration. Plain `fgos friction rank --limit 10` still cannot resolve this linked worktree's project. Projected outside-tool docs are absent here; MDView guidance was read from the main checkout instead. `mdview open` of this report failed with `attempt to write a readonly database`; no preview URL was produced. These do not justify bypassing checks or writing outside scope.
