# Stabilize batch 1 handoff (fg-server, code only, not landed)

Branch `fg-server/stabilize-batch-1`, built from origin/main d8ae091c6c plus a merge of the newest origin/main. Nothing was landed, tagged or released from this machine.

## Commits (one per job, plus census and this report)

1. `fix(land)`: a paths land commits a tracked `.fgos` file it names, and land runs `cargo test {crates}`.
2. `fix(session-host)`: type into claude 2.1.339 and keep 2.1.337 tested.
3. `chore(census)`: regenerated git mutation census.

## Footprint (files for fg-server2 to land)

- `.fgos/config.yaml` (new gate, updated `land.gates` doc line; store file, list it literally in the footprint)
- `core/config-standard/land.yaml`, `core/config-schema/land.schema.yaml`
- `packages/supervision/rust/src/land.rs`, `packages/supervision/rust/tests/land.rs`
- `packages/agent-protocol/rust/src/terminal/claude.rs`
- `packages/agent-protocol/contracts/fixtures/terminal/claude/idle-empty-2.1.339.txt`, `.../vectors.json`
- `packages/session-host/rust/tests/typed_wake.rs`
- `packages/git/contracts/mutation-census.v1.json`
- `changelog.d/261208-1300-claude-2-1-339-session-type.md`
- `plans/reports/fg-server-261208-1337-stabilize-batch-1-handoff.md`

None of the owned files (fgos-lead skill, domains/coding/AGENTS.md, the clippy batch files) were touched.

## Job 1: land gate and the land-paths-empty root cause

- Root cause of `land-paths-empty`: in `land.rs` the paths-land removed the named files from the baseline's pre-existing dirt with `matches_any`, which never matches a `.fgos/` store path. A named `.fgos/config.yaml` therefore stayed in the baseline dirt, the commit door (`scoped_commit.rs`, which does match store paths literally) excluded it as pre-existing, selected nothing, and returned no commit.
- Fix: the baseline filter now uses a store-aware match (`matches_any_including_store`), the same rule the commit door selects with. No flag added.
- Owning proof: `a_paths_land_commits_an_edited_tracked_store_file_it_names_literally` in `packages/supervision/rust/tests/land.rs`. It failed with `land-paths-empty` before the fix and passes after.
- Gate added by hand to `.fgos/config.yaml`: `cargo test {crates}` on `apps/**/*.rs`, `packages/**/*.rs`, `test/**/*.rs`. `{crates}` substitution and skip-when-empty already existed and have their own tests (`land.rs` tests around the crates gate). The `@fgos:doc` line of `land.gates` now mentions `{crates}` in the standard, the schema and the render.
- The `fgos config patch` refusal `comment-would-be-lost` is not fixed here: it is a separate behaviour of the config patch door that I did not investigate. Not done.

## Job 2: claude 2.1.339 pin

- Real frame recorded with tmux `capture-pane` from a live 2.1.339 head after one finished turn. A frame taken before any turn shows a suggestion line (`Try "edit ..."`) in the composer and reads as `unknown`; I did not loosen the classifier for it, since plain text cannot tell a suggestion from a draft. This is a possible follow-up for owners of the claude profile.
- Pin is now 2.1.339, with 2.1.337, 2.1.334 and 2.1.332 kept as tested. New vector `composer-state-empty-idle-at-2.1.339`.
- Test `an_idle_claude_2_1_339_pane_is_typed_into_and_an_untested_version_is_refused_by_name` replaces the 2.1.337 one; it types into 2.1.339 and every kept version and refuses 2.1.340 with `untested-cli-version`.

## Pre-delivery steps

| Step | Result |
| --- | --- |
| merge origin/main (no rebase) | done, only `.fgos/distribution.json` came in |
| `cargo fmt --all` | clean |
| `node scripts/git-one-door-scan.mjs --write-census` | census changed, committed |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | clean |
| `cargo test -p fgos-supervision --test land` (env -i, own target and tmp dirs) | 147 passed |
| `cargo test -p fgos-agent-protocol` and `-p fgos-session-host --test typed_wake` (same env) | all passed |
| `test/config/committed-config-render.test.mjs` | passed; `.fgos/config.yaml` schema validation was skipped (no fgos host binary on this checkout) |

## Gate under the current release

- What was run: the command the gate expands to for this branch (`cargo test -p fgos-agent-protocol -p fgos-session-host -p fgos-supervision`) in the clean env; every test of the three changed crates passed.
- What was not shown: a land that actually runs the gate under the activated release. The land door cannot be run from this machine, a land is not allowed here, and `fgos config check` reads only the main project's config, so the new config could not be validated by the host. `{crates}` expansion and skip-when-no-crate ship in the active release and have their own tests; the gate takes effect when fg-server2 lands this branch. Until the fixed land door is released, land `.fgos/config.yaml` as part of the branch land, not as a paths land.

## JS tests run after the disk incident

`node scripts/run-tests.mjs test/setup/git-mutation-census.test.mjs test/architecture.test.mjs test/config/committed-config-render.test.mjs` in a clean env: 88 tests, 88 passed, 0 failed. These are the land gate's own suites that touch the census and config changes of this branch.

## Not done

- `fgos config patch` refusal `comment-would-be-lost` was not investigated.
- `cargo test --workspace` was attempted on 2026-12-08 12:4x and aborted by `No space left on device` (the machine's root disk was at 100%; the clean-env target dir alone was 25G). That is an environment failure, not a test failure, and no test result came from it. I removed my own target dir and did not rerun, since a full workspace build would refill the disk. `npm test` was not run. Only the three changed crates were tested, plus clippy of the whole workspace. fg-server2's release check is the first full run.
- Disk: fg-server root disk was 100% full (324M free) until my 25G target dir was removed; it is now 95%. Someone should look at what else holds the space.
