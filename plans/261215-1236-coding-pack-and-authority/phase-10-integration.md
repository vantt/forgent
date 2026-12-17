# Phase 10 — Integration

**Re-plan 261217.** No merge step (one branch). Steps 6-8b (closing gate, land, rollout, rebase notice) are host
steps for the landing session; this branch stops at step 5 plus the closing report, and lists them with exact argv.

Wave 3. Depends on phases 1-9 and on Plan 1 being on main. Owns no new file; it merges, regenerates, proves and rolls out.

## Steps
0. Collision check (precondition; section "Rebased on harden-next-round" of plan.md): main carries harden-next-round
   and Plan 1; `git log --oneline <plan base>..origin/main -- <every path in the phase tables>` lists nothing that the
   section does not already account for, or the lead re-reads the hit before merging.
1. Integration worktree on `plan/coding-pack-and-authority` rebased on main (which carries harden and Plan 1). Merge
   phases in order 1, 2, 3, 4, 5, 7, 8, 6, 9 (7 before 6 so `apps/fgos` compiles at the first point both are in; 8
   before 6 so `routing.rs`/`help.rs` embed the edited verb data).
2. Regenerate (the verb data are hand-edited since harden; no generator): `npm run build:skills`, `cargo fmt --all`,
   `node scripts/git-one-door-scan.mjs --root . --write-census` (the census pins the moved and deleted files; the
   pre-commit hook refuses drift; `packages/git/contracts/mutation-census.v1.json` is this phase's file; RT-19),
   `npm run fgos:dev -- coding authority render` (always: the view marker text changed in phase 2, Q11; then
   `render --check` must pass), commit what changed.
3. Build and structural proofs:
   ```bash
   cargo build -p fgos -p fgos-coding
   cargo tree -p fgos -e normal,build,dev --prefix none | grep -E '^fgos-(component-authority|coding) '; test $? -eq 1   # AC1
   test ! -e packages/component-authority/rust                                                                          # AC1
   touch domains/coding/rust/src/lib.rs
   cargo build -p fgos -p fgos-coding -v 2>&1 | grep -E 'Running `.*--crate-name fgos ';  test $? -eq 1                 # AC2
   cargo build -p fgos -p fgos-coding -v 2>&1 | tail -n 3                                                                 # fgos Fresh
   ```
   (Run step 3's AC2 pair right after a full build; do not `cargo clean` — the target is shared.)
4. Behaviour through the dev host (working tree):
   ```bash
   npm run fgos:dev -- coding authority check --diff origin/main            # AC3 (dev)
   npm run fgos:dev -- coding authority check --all                         # AC8
   npm run fgos:dev -- --help coding ; npm run fgos:dev -- --help coding authority check   # AC5
   FGOS_HEAD_PERSONA=planner npm run fgos:dev -- can-i coding authority locate x            # AC5: no row (local run, parity)
   npm run fgos:dev -- authority model ; test $? -ne 0                       # AC4: unknown verb
   npm run fgos:dev -- doctor                                                # AC7 rust-host-binary-present covers the pack
   ```
5. Tests:
   ```bash
   cargo test -p fgos-coding -p fgos-host-runtime -p fgos-session-host -p fgos-event-store -p fgos-distribution -p fgos-supervision -p fgos-agent-context-engine
   cargo test -p fgos
   node scripts/run-tests.mjs test/rust-host/release-tree.test.mjs test/rust-host/dev-host.test.mjs test/rust-host/help-routes.test.mjs test/rust-host/command-routes.test.mjs   # AC3 owning e2e
   node scripts/test-affected.mjs run --base <branch point>                  # AC9
   cargo test -p fgos --bin fgos -- routing:: help::                        # AC11
   git grep -nE 'fgos authority|"authority"\s*:\s*\{|authority\.locate|wiring::authority|fgos_component_authority|event_store_clone' -- apps packages src scripts core domains test docs/platform docs/how-to .fgos/config.yaml ':!packages/workflow/contracts/propose/' ':!docs/platform/proposals/'   # AC4, AC10 (expect only history paragraphs)
   ```
6. Closing gate: `fgos release check --worktree <integration worktree>`. Expected new red: only the `release.checks`
   entry `fgos coding authority check --all --record` (the activated host predates the route). It is proven green
   by step 4's dev-host run and the release-tree e2e case; record that in the closing report (Q4).
7. Land: `fgos land plan/coding-pack-and-authority` (Plan 1's land: no gates run).
8. Roll out immediately (host steps, supervisor or the lead with release rights), **by hand, not `fgos release run`**:
   that recipe runs `release.checks` with the old activated host first, and the renamed authority entry fails it, so
   it would never stage or apply (RT-20). Build release artifacts (`cargo build --release --workspace`), stage
   (`node scripts/build-rust-distribution.mjs --out <dir>`), activate (`fgctl upgrade --from <release>`), then verify
   through the installed shim: `fgos coding authority check --diff origin/main`, `fgos doctor` (row
   `rust-host-binary-present` passes and names the pack), `fgos release check` on main (authority entry green) →
   AC3-live. Rollback: `fgctl repair` to the previous release and `git revert` of the land commit restore both sides
   (the model and contract files did not move).
8b. In-flight branches (RT-21): before activating, list open plan branches (`git branch -r --no-merged origin/main`
   with a plan dir); after activation their `verify.regenerate` (`fgos authority render`) and `plan-contract-check.mjs`
   (`['authority','model']`) fail on the new host until they rebase. Raise one `fgos supervisor raise --kind
   coordination-help --reason "rebase onto main: fgos authority is now fgos coding authority"` listing them.
9. Closing report in this plan directory: AC evidence, the AC3-live line, the trunk-red baseline if any.

## Done when
- AC1-AC10 hold with the evidence above; the release carrying the pack is active on main.
