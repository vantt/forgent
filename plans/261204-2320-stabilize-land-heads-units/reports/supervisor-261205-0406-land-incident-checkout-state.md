# Land incidents: checkout state recorded in the git land journal

Requested by head:supervisor-forgent (help event 89e909eeadafcc5a, plan 261204-2320, acceptance 1). Read by lead:SUPERVISOR on 2026-12-05 at about 04:30, from `.git/fgos/git/operations/` in the main checkout's git common dir. Path byte arrays were decoded to text. This file is untracked and is not landed.

## (2) Tier-9 phase 08, land commit ee9b296be5 (2026-12-04 15:34)

- Record: `.git/fgos/git/operations/land-2377974-1796373218111167241-1/` (00000000 to 00000004).
- Request: message `land tier-9-surface/p08`, source 656d785717, target e41d9bdbbf, candidate ee9b296be5.
- `land-verified` (00000002) recorded the checkout change for 3 paths, each with an old and a next sha256:
  - `.github/cargo-deny.toml`
  - `.github/workflows/ci.yml`
  - `apps/fgos-gateway/Cargo.lock`
- `target-attempt` (00000003) moved main from e41d9bdbbf to ee9b296be5.
- `outcome` (00000004): `{"kind":"land","checkout":"recoveryRequired"}`.
- So the ref moved, but the main checkout was not brought to the new content. It was left with these 3 paths still holding the pre-land content, staged. At about 15:58 lead:SUPERVISOR found exactly these 3 paths staged in main with blobs equal to `ee9b296be5^`, and restored them with `git restore --staged --worktree --source=HEAD`. That is the incident of row p-afcct2wcum.

## (1) Tier-0 plan 261202-0538 phase 06

- No land record named "p06 retry r3" exists. The journal has none in `operations/`, and a search of `compacted/` turned up nothing either.
- The only tier-0 phase-6 land record is:
  - Record: `.git/fgos/git/operations/land-3631757-1796185343006712690-2/` (00000000 to 00000004).
  - Request: message `land 261202-0538-tier-0-process-and-shared-leaves-one-door/p06b`, source 3a18338b58, target 205b830c2c, candidate cde23fb590. The operation id's clock reads 2026-12-02 11:22 local.
  - `land-verified` (00000002) recorded the checkout change for 6 paths:
    - `changelog.d/261202-0538-wal-temp-names.md` (old: missing)
    - `packages/durable-file/rust/src/lib.rs`
    - `packages/git/contracts/mutation-census.v1.json`
    - `packages/git/rust/src/wal.rs`
    - `packages/git/rust/tests/publication.rs`
    - `packages/git/rust/tests/scoped_commit_sync.rs`
  - `target-attempt` (00000003) moved main from 205b830c2c to cde23fb590.
  - `outcome` (00000004): `{"kind":"land","checkout":"pending"}`. Nothing later in this chain settles the checkout. The checkout update for those 6 paths was left pending: the ref moved, and the main checkout's settling was deferred.
- If the r3 retry ran on 2026-12-03 under another message (for example a `p06c`, or a paths land), its chain has been compacted or archived beyond what a message search finds. The journal holds no record matching it today.

## Pattern

Both chains end with the ref moved and the checkout not settled: one `recoveryRequired`, one `pending`. Each `land-verified` step names the exact paths left behind. That matches the "main keeps pre-land content staged" symptom.
