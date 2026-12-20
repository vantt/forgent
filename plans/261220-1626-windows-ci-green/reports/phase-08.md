# Phase 8 report: the store, observe and coding crates on Windows

Status: **crate code and tests fixed and proven green on `windows-latest`; phase not marked done.** Two groups of reds
remain that are another phase's to close and that this phase cannot edit (hand-overs 1 and 2): the Git driver's counter
sync and drive-path remote (phase 3's `packages/git`), and the CRLF checkout of generated and vendored text
(phase 5's `.gitattributes`). Both were proven away on a scratch branch (carrying a scratch-only copy of the `packages/git`
patch and a line-ending normalisation of the checkout), and the numbers below say which proof used which.

## Measure (before): run 50630627255, main with phases 1 and 2

| crate | red | causes |
|---|---|---|
| fgos-coding | 7 | CRLF checkout 4 (render check of the model views x3, fast-plan rule text, tombstone read as a live legacy config); edges of a drive path 1; crate dirs against a short temp path 1; model root `\\?\` and directory times 2 (counted with the CRLF ones in the run: 7 in all) |
| fgos-observe | 13 | transcript directory name and `cwd` spelling, escaped backslash in `cwd`, shard file name separator |
| fgos-mailbox | 7 | adapters contract refused on Windows (`a one-shell-hop topology names an absolute hookShell`) |
| fgos-identity | 6 | `Access is denied (os error 5)` on the counter ref (1), `transport 'file' not allowed` for a drive-path origin (4), verbatim main root (1) |
| fgos-questions | 1 | the platform-refusal case (hand-over from phase 2) |
| fgos-process | 2 | `containment_windows` supervisor test, plumbing cwd |
| fgos-durable-file | 1 | sweep race test |
| fgos-yaml-doc, fgos-supervision, fgos-agent-context-engine, fgos-agent-start-context | 1+1+1+4 | CRLF checkout of vendored and generated text |
| herdr-fgos-common, fgos-work-state | 0 | already green (the Event Store and Config drivers cleared them) |

## What was wrong, per cause, and the fix (one commit each)

| cause | fix |
|---|---|
| `store_usecases::every_verb_refuses_on_a_platform_the_event_store_does_not_run_on` expects a refusal the Event Store no longer gives on Windows | its gate excludes `windows` (phase 2 hand-over a) |
| three `#[ignore = "Config is not supported on Windows yet"]` in `domains/coding/rust/src/authority/verb.rs` | removed; they pass (phase 1 hand-over 3) |
| sweeping a stale temporary on Windows deleted the file object by name: a writer renaming the same temporary into place between listing and removal lost its finished file (2886 of 3000 records) | `sweep_stale_temps` opens the temporary with delete-on-close and without delete sharing (`remove_temporary`), so the writer's rename either happened first (`NotFound`, skipped as before) or is refused while the sweep holds it (sharing violation, left for the next sweep). The Windows no-follow door of phase 1 is untouched. Unix is `remove_file` as before |
| observe read nothing on Windows: the CLI names a project's transcript directory with `/`, `\`, `:` and `.` all written `-` (`C--Users-me-p`); the root was canonicalized to the verbatim `\\?\C:\...` form, which neither the name nor a transcript `cwd` carries; a `cwd` with escaped backslashes (`C:\\Users\\...`) cannot be a borrowed `&str`, so serde dropped every line | one `canonical_path` (plain spelling through `fgos_git::plain_path`) used for the root, the worktree list and the memory directory; `encode_project_dir` also maps `\` and `:`; `cwd` is a `Cow<str>`; the shard `file` name is slash-spelled. Tests build their fixtures the same way (JSON-escaped plain path) |
| adapters contract refused on Windows: `Path::is_absolute` says `/bin/sh` is not absolute there, but the contract is data measured on linux and parsed everywhere | absolute means `is_absolute` or a leading `/`; relative `sh` is still refused (the existing refusal case) |
| `fgos-process`: the `tree` helper role was inherited by every child (each child started the same children again) and the `holder` role by its own agent, which kept the job open, so the "job closes when the last handle closes" test saw a live agent for ever | `helper_command` gives every helper the idle role unless the caller names another after it |
| `fgos-process`: `domain_kill_all(&record)` returned as soon as `TerminateJobObject` returned, before the job was empty (a measured flake: `record_alone`, `NotEmpty` after `Ok`) | it waits, up to the default empty wait, until the job reports empty, as the Linux branch already waits for its gate |
| `fgos-process`: plumbing test compared the child's `cwd` to `canonicalize` (verbatim, long name) while the child prints the short name it was started in | both sides are resolved before comparing |
| coding: `cargo metadata` names a crate directory in the spelling the process was started in (8.3 short name) while the root was resolved to the long verbatim form, so no prefix was stripped (`C:/\/Users/...`) | the crate directory is resolved the same way before the prefix is stripped |
| coding: an import of `C:/x/y.mjs` or `file:///C:/x/y.mjs` was no edge (`/C:/x` kept its URL slash, a drive path was not "absolute") | `file_url_to_path` drops the slash before a drive letter; `is_drive_path` (either separator) counts as absolute in `resolve_relative_imports`. The test spells paths with `/` and the URL as the platform does |
| coding tests: model root compared with the verbatim form; a project listing compared directory modified times, which NTFS refreshes lazily | root through `plain_path`; directories carry no time in the listing, their entries are still compared |
| identity: `project info` answered the verbatim root | `main_root` canonicalizes to the plain spelling (`fgos_process::path::plain_path`, the existing door) |
| mailbox: three tests build the one-shell-hop ancestry from real POSIX shells; Claude's hook shell is not measured on Windows | `cfg(unix)` with the cause in the file and **row `p-tjeyyvpipj`** (named gap) |
| observe test split the transcript path on `/` only | splits on either separator |

## Proof

Windows scratch runs (`scratch/win-p08-N`, deleted from origin; every run is the scratch workflow, per crate, `--no-fail-fast`):

| run | scope | result |
|---|---|---|
| 50630627255 | measure, main as of phases 1 and 2 | the table above |
| 50633005238 | fixes + LF checkout + scratch-only `packages/git` patch | coding, questions, identity, yaml-doc, herdr-fgos-common, work-state, supervision, agent-context-engine, agent-start-context: 0 red. Left: sweep (an over-strict skip rule, fixed), observe 9 (escaped `cwd`, fixed), mailbox 3 (named gap), process `record_alone` (fixed) |
| **50637339398** | final tree (14 commits) + LF checkout + scratch-only `packages/git` patch | **fgos-durable-file, fgos-process, fgos-observe, fgos-mailbox, fgos-identity, fgos-questions, fgos-coding: 0 failed** (`scratch-parse-cargo.py` empty, no `test result: FAILED`) |

The two scratch-only changes of run 50637339398 are exactly the hand-overs below; on `main` alone fgos-identity stays red (5 of its mint cases) and the CRLF crates stay red until phases 3 and 5 land. Re-run the group `fgos-identity fgos-yaml-doc fgos-supervision fgos-agent-context-engine fgos-agent-start-context fgos-coding` after them.

Linux (this machine, branch tip after rebase): `cargo test` of fgos-coding, fgos-observe, fgos-mailbox, fgos-process, fgos-durable-file, fgos-questions, fgos-identity green; `cargo clippy --all-targets -D warnings` of the touched crates clean; `cargo fmt --check` clean; `cargo check --tests --target x86_64-pc-windows-msvc` for process, observe, mailbox clean; `test/scripts/rust-test-targets.test.mjs` green; `git-one-door-scan` 0 undeclared sites. macOS: the changes to shared code are the path helpers (identity on Unix), the sweep (Unix branch unchanged), the `cwd` `Cow`, the process kill wait (Windows branch only) and tests; macOS was not run by me.

## Named gaps and rows

- `p-tjeyyvpipj`: Mailbox one-shell-hop head position is not measured or tested on Windows (3 tests, `cfg(unix)`). The contract itself parses on Windows and its facts stay platform-scoped, so the Claude drain is quiet there.

## Hand-overs

1. **Phase 3 (`packages/git/rust`)** - two defects that make the counter claim fail on Windows (`fgos identity mint d-adr`, `claim_sequence`, 5 identity tests, and the Node `mint-door` case):
   - `src/sequence.rs::sync_ref_file` opens the ref file read-only and calls `sync_all`; `FlushFileBuffers` needs write access, so it answers `Access is denied (os error 5)`. Open with `.read(true).write(cfg!(windows))` (or give Durable File a `sync_file`). This is the real cause of the phase 6 hand-over (the counter was not replaced over an open file).
   - `src/remote.rs::remote_target` classifies `C:\...\origin` as an scp-style `ssh` remote (`C` is a valid host), so git refuses `transport 'file' not allowed`. A drive path (`[A-Za-z]:` then `\` or `/`) is `file`, tested before `is_scp_form`.
   Both patches were proven on run 50637339398 (scratch only).
2. **Phase 5 (`.gitattributes`)** - a Windows checkout turns LF text into CRLF and these byte-exact checks fail: `fgos-yaml-doc` `third_party_integrity` (vendored `packages/yaml-doc/third-party/**` must be `-text`, a tree digest of exact bytes), `fgos-agent-context-engine` `repository_units` (held text of `.fgos/instructions/outside/**`), `fgos-agent-start-context` 4 `goldens` (`core/instructions/head-*.md` front matter `---\n`), `fgos-supervision` `fast_lane` golden plan file, and in fgos-coding the model-view blocks of `docs/platform/**` (`authority render --check` x2, the linked-worktree case) and the fast-plan rule text. `.fgos/config.json` (the tombstone) is the same family: `fgos_config::files::is_tombstone` compares bytes, so a CRLF checkout reads it as a live legacy config (`config-legacy-shadowed`), which also reds `authority_render_check_finds_every_view...` and the `fgos-human-gate` cases of phase 7. Either `eol=lf` for those paths or CRLF tolerance in `is_tombstone` (phase 1's crate); a user's own Windows checkout of a fgOS project hits the same read, so tolerance there is worth the owner's choice.
3. **Phase 7** - `fgos-human-gate` (3 reds, `config-legacy-shadowed file=.fgos\config.json`) is cause 2's tombstone, not a human-gate defect.
4. **Phase 9 / doctor** - no refusal or doctor row changes: nothing in this phase removed a platform refusal. `changelog.d`: "observe finds Claude Code transcripts on Windows" is user-visible.

## Process notes

- Scratch branches `scratch/win-p08-1..3` used `--no-verify` for the scratch workflow commit only; all are deleted.
- The disk was at 97% during the work; my cargo target was removed between runs.

## Re-measure on main with phase 3 landed, real checkout line endings (run 50643602404, then 50645682467)

Main at `591655bcc7`, no LF normalisation, all 13 crates in three jobs. Every red left is the CRLF checkout (hand-over 2), nothing else:
fgos-coding 4 (`authority_verb` x3 render/tombstone, `plan_check` fast-plan rule text), fgos-yaml-doc 1, fgos-supervision 1, fgos-agent-context-engine 1,
fgos-agent-start-context 4. fgos-identity (including the root table), fgos-questions, fgos-mailbox, fgos-observe, fgos-durable-file, herdr-fgos-common and
fgos-work-state: 0 red. One more flake showed in fgos-process (`windows_job::fast_exits`: job accounting trailing the leader's exit); the case now waits up to 5 s
for the domain to settle empty (commit "a domain whose leader exited settles empty within a bound"), and run 50645682467 shows fgos-process 0 red.
Phase 8 stays not done until `.gitattributes` (phase 5) lands and these 11 cases are re-run.

## Final: line endings fixed on main (run 50659356666)

With `* text=auto eol=lf` (phase 5) and the CRLF-tolerant tombstone (phase 7) on main `4071f61589`, a Windows run with the real checkout of
fgos-coding, fgos-process, fgos-yaml-doc, fgos-supervision, fgos-agent-context-engine and fgos-agent-start-context has 0 failed tests. Together with run
50643602404 (the other seven crates, 0 red), every crate of this phase is green on Windows. `git-one-door-scan` on Linux: 0 undeclared sites (the
`node-addon/src/git.rs` site the lead mentioned does not appear on this main). Phase 8 is done.
