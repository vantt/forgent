# Windows CI legs: what was red, what is fixed, what remains

Branch `fix/windows-ci-legs` (pushed to origin, not landed). Evidence came from run 49739969707 (v0.2.0-rc.33),
main runs, and branch runs of `workflow_dispatch` on `ci.yml` and `release-assets-check.yml`
(49748983158, 49748989229, 49756476860, 49758579444, 49763784797). Nothing here could be run on Windows
locally; Windows type-checking was done with `cargo check --target x86_64-pc-windows-msvc --workspace --all-targets`
(fake `cl.exe`/`lib.exe` for the C build scripts), everything else was proven on Linux or on the branch's CI.

## Findings per leg

### assets (x86_64-pc-windows-msvc) and its addon compare
- The `vcvarsall failed ...` text is the `::error::` line inside the pin step's failure branch. It was only
  printed in the step's script echo, never executed: the pin step passed in every log.
- The job failed in `scripts/ci-external-consumer.ps1` (PowerShell 5.1): the step installed from a local asset
  base with `FGCTL_VERSION` removed, which `install.ps1` refuses by design (`FGCTL_ASSET_BASE_URL names the
  directory that holds the release assets ... set FGCTL_VERSION=<tag>`). The script now asserts that refusal
  (non-zero, names `FGCTL_VERSION`, installs nothing) and then installs with the tag set.
  Backlog row p-n7d7akmonw. Proven green on branch runs 49748983158 and 49756476860.
- `compare addon digests (windows)` failed on rc.33 because the two jobs ran on different runner images
  (20261207.335 and 20261213.340) and the pinned directory `14.52.37025` holds `link.exe` 14.52.37029 on one and
  37032 on the other. Byte diff of the two addons: only the Rich header and the PE fields derived from it
  (checksum, debug repro hash); no code bytes differ. Pinned `MSVC_TOOLSET_VERSION` to the side-by-side
  `14.44.35207` (Windows-only edit in `.github/workflows/release-assets.yml`, env block; the spec's edge-case
  line records why). Branch runs on a single image passed before and after the pin, so the pin is not yet proven
  across an image split. If 14.44 is also serviced in place, the next fallback is comparing the addon with the
  linker-derived header fields masked, or building both Windows addons on one runner.

### cross-os (windows-latest)
- Rust compile error: `std::os::unix` in two test fixtures (`supervision.rs`, `events.rs`) without `cfg(unix)`
  (rows p-c7joj4gc6v, p-uaodratg6d, p-255ethjzzt: fgos-git already compiled). Fixed. The whole workspace now
  type-checks for the Windows target including tests.
- The step now compiles and runs the tests. With `--no-fail-fast` (added to the Windows `cargo test` step so a
  red target no longer hides the ones after it) run 49758579444 shows 41 failing targets and 257 failing tests.
  Most are not test bugs: they are the Windows runtime not being supported yet
  (`event-store-unsupported-platform`, `EventStoreLockDirInvalid`, `config-platform-unsupported`,
  `the config patch window is available on Unix only`, herdr). Counts from that log: about 30 event-store
  unsupported-platform refusals, 17 `InvalidFilename` (colon file names), 14 lock-dir refusals, 9
  `sequence-unreachable`, 9 config unsupported. That cannot go green without Windows Event Store and Config
  support (backlog row p-ffz65fjo6u) or an owner decision to narrow what the Windows job runs.

## What changed (commits on the branch)
- Fixtures and tests made Windows-correct: cfg(unix) for lock-dir mode; set-mtime helper
  (`fgos_process::test_support::set_modified`: attribute-write access + backup semantics, works on directories);
  second Git program is a `.cmd` addressed by its plain path; JSON/TOML bodies escape backslash paths
  (hook files, run-supervisor trust files, dispatch corpus probe, placement records, activation records);
  `canonicalize` scratch roots go through `plain_path` before reaching git or the config door; release dirs use
  `sha256-<hex>`; `fgctl.exe` name; unit file quoting; stamps are never written off Unix (assertion split by
  `stamps_are_proof()`); recorded corpus paths and attempt run paths compare by separator;
  gateway lock refusal compares the path as asked; codex hook reinstall leaves mailbox rows alone when the config
  door refuses (Windows has no Config); cwd-lease-owner tests run one at a time (std `Command` inherits every
  inheritable handle, so a concurrent `node` spawn held a borrowed command's pipe open).
- `.gitattributes`: `packages/*/contracts/** -text` so recorded vectors, manifests and corpus runs are never
  CRLF-converted on Windows checkouts (fixes the help manifest byte compare and the corpus digests).
- 16 app tests are `#[cfg_attr(windows, ignore = "<reason>")]` with the reason in the attribute: Config
  unsupported (10), POSIX shell fixtures (3), borrow helper role not served by the unit-test binary (2), shell
  rc detector reads PowerShell profiles only (1). No test was deleted or weakened; each ignore names a platform
  limitation, as the row p-nmhwjv5ymw "done when" allows.
- `ci.yml`: Windows `cargo test` step gets `--no-fail-fast` (the one change outside tests).
- `release-assets.yml`: only the pinned toolset value and its comment.
- Node: `test/util/host-bin-path.test.mjs` names the Windows release dir with a hyphen and compares POSIX-spelled
  state roots by slashes. No changelog fragment: nothing user-visible changed.

## Proven where
- Green on branch CI: `assets (x86_64-pc-windows-msvc)` including the PowerShell 5.1 and PowerShell 7 consumer
  proofs, `compare addon digests` (windows and linux), `windows git custody`, `windows cwd lease owner`
  (the run before the serialization fix passed too, so that fix is by reasoning from the module's own note),
  `windows lock inheritance probe`, focused tests (windows) cargo steps (distribution, doctor rows, identity)
  up to the Node host-discovery step, which the last commits fix and run 49769607443 re-checks.
- Proven on Linux only: every touched crate's tests (`fgos`, `fgos-git`, `fgos-distribution`), `cargo fmt`, the Node
  host-bin-path test, and the Windows type-check above.
- Provable only on Windows CI: the `.cmd` second-git test, TOML/JSON escaping tests, `.gitattributes` effect,
  the `plain_path` scratch roots, the toolset pin across a runner-image split, the cwd-lease serialization.

## Still red and why
- `cross-os (windows-latest)` (`continue-on-error`, owner decision 2026-12-08): about 250 tests in 40 targets,
  mostly the unsupported Windows runtime above. Remaining app-bin failures not fixed because the cause is not
  readable from the log: `git_incidents::a_ticket_read_...` ("no ticket t-1": ticket scan on Windows),
  `supervision::done_is_refused_naming_the_ticket...` (same ticket path), three `unit_run_host` tests
  (`inputs_resolve_...`, `resolve_command_applies_regenerate_chain...`, `the_git_door_opens_a_worktree...`: assertion
  values not in the log), `worktree::trim_land_target...` (state `within-budget` assertion), the dispatch
  attention view (`D:/SCRUBBED-PATH` vs `/SCRUBBED-PATH`), one execution_routes symlink refusal on a `\\?\` path
  (possible product bug: the resolver compares a plain root with a verbatim path).
  Other targets (fgos-config, fgos-execution-engine, fgos-questions, fgos-run-supervisor, fgos-identity mint,
  fgos-mailbox, fgos-observe, ...) were not worked.
- `focused tests (ubuntu-22.04)` is red on main and the branch, unrelated to Windows: the Node installer tests
  fail because `cargo build --workspace --message-format=json` of the `fgos` bin exits 101 (the compile error text
  is swallowed by the JSON message format). Not investigated.
- `Release assets check` overall stays red until the Node steps of `focused tests (windows)` and the Linux focused
  tests are green.

## Recommendation (owner decision, not taken)
Narrow the Windows `cross-os` `cargo test` to the crates and targets the Windows runtime supports (the focused
list in `release-assets-check.yml` is the model), or accept it stays advisory until Windows Event Store and
Config land. Mass-ignoring 250 tests would hide real gaps.

Unresolved questions
- Is 14.44.35207 stable across runner images? Needs two branch runs that straddle an image split.
- Why does the Windows ticket scan find nothing in `git_incidents`/`supervision` tests?
