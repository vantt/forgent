# Cross-OS legs run only the crates each OS supports

Branch `fix/cross-os-supported-crates` (not pushed, not landed). Owner decision 2026-12-16.

## Mechanism
`cargo test --locked --workspace --no-fail-fast --exclude <crate>...` in `cross-os-macos` and `cross-os-windows`
(step now `shell: bash`, crate list in a `for` loop, comment above the step gives reasons and rows). Whole crates
only; a new workspace crate runs by default. `continue-on-error`, `needs` and the Node suite steps are unchanged,
so the advisory-leg test is unaffected. Docs: one sentence group in `docs/platform/packaging-distribution/spec.md`
(CI legs bullet). No changelog fragment (not user-visible).

## Windows (25 crates left out), from run 49758579444 (41 failing targets, 257 tests)
- Group 1, runtime unsupported (row p-ffz65fjo6u): fgos, event-store, config, questions, identity, human-gate,
  execution, execution-engine, run-supervisor, session-host, work-state, supervision, host-runtime, mailbox.
- Group 2, Windows test red that is not a missing runtime (rows p-nmhwjv5ymw, p-255ethjzzt; fixes on
  fix/windows-ci-legs): agent-context-engine, agent-start-context, component-authority, distribution,
  durable-file, observe, process, semantic-search, terminal-control, yaml-doc, herdr-fgos-common.
  Causes seen: CRLF third-party digests, path spelling, access denied on temp fixtures, fake-herdr timing.

## macOS (12 crates left out)
fgos, event-store, questions, work-state, git, checkout, holder-lock, mailbox, execution-engine, run-supervisor,
distribution, observe. Source: the macos-debug branch run 49759062855 (all workspace targets, with the fixes of
fix/macos-ci-leg applied), grouped by the crate of each panic: git-wal-unsupported (91), event-store-unsupported-
platform (38), borrow-unsupported (3). Run 49758579444's macOS log stops at the first red binary, so it could not
supply the list.

## Proven
- YAML parses (python yaml); every excluded name is a workspace member (`cargo metadata`, 44 members).
- Both extracted step scripts run under bash on Linux with `--no-run` and build the remaining crates.
## Not proven (only CI can)
- That the legs go green. The Windows list is exact for main plus nothing else; the macOS list is from the
  macos branch, so on main-without-it `fgos-process`/`fgos-git`-style spawn red may still show in crates kept
  (e.g. fgos-process); landing fix/macos-ci-leg first is advised. Crates kept may also hide the Node-suite red
  (`npm test` not evaluated).
- Windows run time: kept crates include slow ones (fgos-git ~90 s, git-wal gate ~290 s in `fgos`' sibling targets).
- No branch-push trigger: ci.yml leg runs on workflow_dispatch/main only; branch not pushed.

## Merge notes
fix/windows-ci-legs edits the same Windows `cargo test` line (adds `--no-fail-fast`); this branch already has it, so
resolve by taking this branch's step. fix/macos-ci-leg adds a job `env:` block, no overlap.
Concern: group 2 hides real, fixable Windows bugs (not unsupported runtime); revisit after the windows branch lands.
