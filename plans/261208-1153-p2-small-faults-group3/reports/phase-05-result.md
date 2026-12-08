# Phase 5 result: journal counts read no ledger entry body

## Change
- `packages/git/rust/src/wal.rs`: `Wal::scan` now delegates to one private `scan_with(bound, verify_ledger)`; new `Wal::scan_counts` calls it with `false`. In counting mode a ledger entry is listed from directory metadata (valid id, size, mtime) and never opened. `scan` (verifying) is unchanged in behaviour, so admission and recovery still fail closed.
- `packages/git/rust/src/incidents.rs`: `journal_facts_with` uses `scan_counts` when `per_chain` is false, i.e. `journal_counts`. `journal_facts` (fgos git status) keeps the verifying scan. Doc comment updated.
- Tests: owning proof `a_counting_scan_reads_no_ledger_entry_while_the_verifying_scan_still_reports_a_damaged_one` (wal.rs; healthy journal both readers agree; a damaged entry is counted but only the verifying scan reports it). Wiring proof `the_journal_counts_a_damaged_ledger_entry_without_opening_it_and_the_full_status_reports_it` (tests/incidents.rs). Why no existing test: existing scan tests only run the verifying path.
- Spec: new section "Verified scan and counting scan" in docs/platform/git/spec.md. Changelog: changelog.d/261208-1153-p2-small-faults-journal-counts.md.

## Doctor call sites (not edited)
apps/fgos/src/wiring/doctor/git.rs reaches the journal only via `fgos_git::repository_facts::inspect_repository`, which already calls `journal_counts`, so every doctor row built on that (git-operation-journal, node-version-and-git, git-repository-config facts, etc.) now gets the counting scan with no doctor edit. No doctor call site needs to switch.

Verifying scans that remain on the doctor path, deliberately (they fail closed):
- `packages/git/rust/src/repository_config.rs:726` `hooks_provenance` (hook-wired / repo-config rows).
- `packages/distribution/rust/src/git_gate.rs:25` activation admission (event-store-open-root, x2).
Both are in the git/distribution crates, outside my footprint. Expected scans per doctor run drop from 8 to roughly 5 (not re-timed). Step 6 re-timing not done: no activated release carries this build; re-time after build/stage.

## Tests (CARGO_TARGET_DIR=.../targets/g3-p5)
- `cargo test -p fgos-git --test incidents`: 33 passed.
- `cargo test -p fgos-git`: all passed except `land_crash_matrix` (6 failed under full parallel load); rerun alone with `--test-threads=2`: 15 passed, and the failing test passes in isolation. Load-related, unrelated to the scan.
- `cargo test -p fgos-distribution git_gate`: 4 passed.
