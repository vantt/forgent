# Phase 12 fix B report

Run in a confined sandbox: `/var/tmp` is read-only, the PID namespace hides host processes, and `cargo` is on PATH only in the shell. Items 2 and 4's environment effects below come from that.

## 1. run-tests.test.mjs:168 (status 1, git-addon digest mismatch, cargo ENOENT)
- Cause: not reproducible on this branch. `scripts/lib/git-addon-stage.mjs` (digest-keyed directories) and its consumers (`gitAddonDirectory(cwd)` defaults the digest to the current sources) agree. The gate's failure matches a stale staged addon plus a gate-environment PATH without cargo.
- Fix: none needed; no footprint file edited.
- Proof: `node scripts/run-tests.mjs test/scripts/run-tests.test.mjs` — that case passes. 3 other failures there are `EROFS /var/tmp` (cases 57, 80-82, sandbox only).

## 2. closing-block.test.mjs:258 (no active runtime found)
- Cause: undetermined. `scripts/run-rust-dev-host.mjs` `stageLauncherDoor` uses `gitAddonDirectory(checkoutRoot)` and so already follows phase 9's layout (no change needed). In this sandbox all 8 cases fail earlier, at `init`, with `git-predecessor-writer-live: process scan ... PID namespace hides the host's processes`, so the upgrade case cannot be exercised here.
- Fix: none. Needs a re-run on the host (`cargo build --locked --release --workspace` first, then `node scripts/run-tests.mjs test/rust-host/closing-block.test.mjs`).

## 3. install-ps1.test.mjs "declared 15, reported 3"
- Cause: checker miscount. The file's `describe('install.ps1 e2e installer suite', { skip: powershell ? false : ... })` is skipped when PowerShell is absent; node never reports the cases inside a skipped suite, but `declaredTestCases` counted them as declared.
- Fix: `scripts/run-tests.mjs` `declaredTestCases` marks the file dynamic when a `describe`/`suite` is skipped (`.skip`/`.todo`, or `skip`/`todo` in its options before the callback).
- Proof: two new assertions in the `declaredTestCases` case of `test/scripts/run-tests.test.mjs` (pass); `node scripts/run-tests.mjs test/install/install-ps1.test.mjs` now prints no "reported fewer cases" error (3 pass).

## 4. git_wal_activation_gate (NotFound on CARGO_BIN_EXE_fgctl)
- Cause: shared cargo target race — the binary was being rebuilt by another gate step while the test ran. Not this branch's doing.
- Fix: none.
- Proof: `cargo test -p fgctl --test git_wal_activation_gate` — 3 passed.

Status: DONE_WITH_CONCERNS (item 2 unverified in this sandbox).
