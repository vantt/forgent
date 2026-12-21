# Spec: Packaging-Distribution

```txt
Document type: Area spec
Audience: Human reviewer, maintainer, implementation agent
Purpose: State the user-visible and maintainer-visible behavior of fgOS packaging/distribution
Design status: Accepted (the 2026-12-04 review covered the bridge, hook, timer, fetch, init, shell-integration and cargo-target text; the other sections keep their earlier review)
Implementation status: Implemented preview. The doctor rows owned by `bridge:S6b` and `bridge:S7` in the registry still run in the Node rows bridge (`src/setup/doctor-bridge.mjs`); every other row, and `fgos init`, run in the Rust host
Canonical: Yes, after review
Owner: Platform documentation
Source type: Promoted from docs/specs/distribution.md, README.md, code/test scan
Last reviewed: 2026-12-04
Related:
- Source coordinate (provenance only; not a reader destination): `docs/specs/distribution.md` at `ccc6b32e68539fea7b7289df41ef91660a2e3715`
- docs/platform/packaging-distribution/verification/implementation-alignment.md
- docs/platform/packaging-distribution/README.md
- docs/platform/packaging-distribution/history/distribution-vision.md
Implementation: Original section-specific implementation statements retained; provenance does not certify current implementation
Provenance: Existing area document plus source-detail carriage at 77830ba77eb05991d95b005919776ee6254e833b
Writer type: Human + agent coauthor
Canonical for: The topic stated by this document, subject to the unchanged switchboard route and independent review
Use this when: Reading this area topic and its retained design details
Do not use this for: Claiming a truth review or an authority cutover from carriage alone
Supersedes: No authority transition in this carriage pass
Superseded by: None recorded
```

## 1. Purpose

Packaging-distribution defines how fgOS is packaged, installed, selected for a workspace, repaired, upgraded, and kept compatible with the existing Node CLI payload.

The spec is written for current behavior and near-term accepted target behavior. Target-only claims must link to implementation status in `verification/implementation-alignment.md`.

## 2. Entry Points

| Entry point | Status | Purpose |
| --- | --- | --- |
| `install.sh` | Implemented | Installs `fgctl` from release assets into a machine-local install directory. It runs nothing until its last line (`main "$@"`), refuses plain `http://` (loopback aside), caps each download, requires exactly one `SHA256SUMS` entry for the archive, checks the archive listing before extracting only `fgctl`, and runs the candidate (`fgctl --version`) before it replaces anything. |
| `install.ps1` | Implemented preview | The Windows counterpart of `install.sh` (PowerShell 5.1 or later, no administrator rights, no `PATH` change): installs `fgctl.exe` for `x86_64-pc-windows-msvc` with the same `FGCTL_VERSION` / `FGCTL_INSTALL_DIR` / `FGCTL_ASSET_BASE_URL` / `FGCTL_TARGET` semantics and a mandatory `SHA256SUMS` check (rule RUL16 (Windows is a native release target: same assets, an installer and launchers that need no POSIX shell) in `docs/platform/packaging-distribution/spec.md#311-windows-native-channel`). |
| `fgctl init` | Implemented preview | Initializes a project/workspace from a release chosen by `--from` > `FGCTL_FROM` > `FGCTL_VERSION` > the committed pin > the latest GitHub release; a downloaded asset is checksum-verified against `SHA256SUMS` before staging (rule RUL15 (fgctl init downloads a checksum-verified release when no source is given) in `docs/platform/packaging-distribution/spec.md#business-rules`). For recovery, `--override-pin <reason>` activates a release already staged on this machine although it differs from the pin, without changing the pin file. |
| `fgos` launcher | Implemented preview | One `fgos` (`fgos.cmd` on Windows) written next to `fgctl` by `fgos doctor --fix` (which `fgctl init` runs): it walks up to the nearest `.fgos/installation/activation.json` and runs `<stateRoot>/releases/<artifactDigest>/bin/fgos` from the machine release store, never a file under the project, so each project runs its own activated release with no absolute path and no rc edit. A different `fgos` found first on `PATH` is reported, never overwritten. See distribution spec RUL17 (one fgos on PATH runs each project's own activated fgos). |
| `fgctl upgrade` | Implemented preview | Moves a workspace activation to a new release chosen by `--from` > `FGCTL_FROM` > `FGCTL_VERSION` > the latest GitHub release (checksum-verified against `SHA256SUMS` when downloaded), records the previous release for rollback, and updates `.fgos/distribution.json` (including `releaseVersion` when downloaded). Then it replaces the running `fgctl` with the one the activated release ships when their bytes differ, keeping the old binary as `<path>.prev` (RUL110 (a release ships its `fgctl` and `fgctl upgrade` installs it)). |
| `fgctl repair` | Implemented preview | Repairs a workspace installation under the selected release model; current preview proof covers repair after activation. |
| `fgctl uninstall` | Implemented | Removes what fgOS installed in the project and keeps the person's config and data; `--dry-run`, `--yes`, `--purge` (6.1). |
| `fgos uninstall` | Implemented | The project half of `fgctl uninstall`, in the host: reverses the project wiring from one plan; without `--yes` it prints the plan and exits 0 (6.1). |
| `fgos wire-agents` | Implemented | Opt-in, in the host: installs the fgOS plugin into the agents present on the machine and backs up each file it changes (RUL111 (fgOS changes a person's own agent config only through the opt-in `fgos wire-agents`, and never widens a permission)). |
| `.fgos/installation/bin/fgos` | Implemented preview | Stable workspace command surface after activation; current preview proof reports `host: "rust"` and the activated `artifactDigest`. |
| `.fgos/installation/bin/fgos.cmd` | Implemented preview | The same stable surface for PowerShell and `cmd.exe`, written by `fgctl init`/`repair` next to the `sh` pair and needing no POSIX shell; `fgctl verify` reports a missing or edited launcher and `fgctl repair` regenerates it. |
| `npm install -g github:vantt/forgent` | Retired (3.2) | Not an install channel: it ships no native addon; `fgos init` there refuses and points to `fgctl init`. |
| `scripts/fgos-shell-integration.sh` | Implemented | Contributor/dev helper that resolves fgOS command tiers from shell functions; it runs the activated release and refuses a committed shim (section 6). |
| `fgos init` | Implemented | Runs in the host (no Node process except the Work-store step, which goes through the rows bridge on Linux until the Work layer moves): adopts/materializes workspace state after `fgctl` publishes a ready activation. It writes `.fgos/installation/root.json`, the record that binds the workspace to its store, through the durable-file door like `activation.json`, so it survives a crash. |
| `fgos doctor` | Implemented | Runs in the host over one registry (`packages/distribution/contracts/doctor-registry.v1.json`); answers whether fgOS can run on this machine and in this project (readiness only, RUL109 (doctor answers readiness only; incidents and repo rules live elsewhere)) without writing by default; a live incident is a read-only pointer row naming its component's own verb. |
| `fgos doctor --fix` | Implemented | Runs registered readiness fixes and then reports checks; it repairs no incident (RUL109 (doctor answers readiness only; incidents and repo rules live elsewhere)). |
| `fgos setup` (12f8a187a) | Retired (2026-11-16) | Answers "unknown verb" (exit 4) like any unknown verb. Onboard with `fgctl init`; repair with `fgos doctor --fix` (6). |

## 3. Install Channels

**Release posture:** external installs run `fgos` through the Rust host (3.1), and public docs state the Rust host as the installed runtime. The legacy Node channel (3.2) is retired: its 30-day window after the `v0.1.0` preview (published 2026-09-18) ended on 2026-10-18.

## 3.1 Recommended Native Channel

The README recommends the release install script:

```bash
curl -fsSL https://github.com/vantt/forgent/releases/latest/download/install.sh | sh
```

This installs `fgctl`, then the user initializes a project with:

```bash
fgctl init
```

With no pin and no explicit source, `fgctl init` downloads the latest release through the system `curl` and refuses unless the asset matches its `SHA256SUMS` entry. `FGCTL_VERSION=<tag>` selects an exact tag (pre-releases are never "latest"); `FGCTL_FROM=<path | URL>` or `--from` installs a non-release build. `install.sh` itself defaults to the latest release and takes `FGCTL_VERSION` the same way. A `FGCTL_ASSET_BASE_URL` names a directory of assets, never a repository, so the latest release cannot be looked up there: the three download doors (`fetch.rs`, `install.sh`, `install.ps1`) refuse a base with no `FGCTL_VERSION` and say to set it. `fgctl upgrade` refreshes the machine's own `fgctl` from the release it activated, judging the `fgctl` in the install directory (the running binary only when none is there).

## 3.1.1 Windows Native Channel

On Windows 10 and later, from a plain PowerShell session (no Git Bash, no WSL, no administrator rights):

```powershell
irm https://github.com/vantt/forgent/releases/latest/download/install.ps1 | iex
fgctl init
```

`install.ps1` installs `fgctl.exe` into `%LOCALAPPDATA%\fgos\bin` (or `FGCTL_INSTALL_DIR`) and prints, without running, the commands that put that directory on `PATH`. Like `install.sh` it takes the latest NON-prerelease unless `FGCTL_VERSION` names a tag, so a pre-release such as `v0.2.0-rc.2` needs `FGCTL_VERSION`. `fgctl init` then downloads the `x86_64-pc-windows-msvc` asset through the `curl.exe` that ships with Windows, verifies it against `SHA256SUMS`, and writes the workspace launchers: `.fgos/installation/bin/fgos.cmd` for PowerShell and `cmd.exe`, beside the `sh` `fgos` for Git Bash. A release publishes the same asset set for `x86_64-unknown-linux-gnu` (built on `ubuntu-22.04`, with a CI gate that its binaries need no glibc newer than 2.35) and `x86_64-pc-windows-msvc`; macOS is not published. The full rule is RUL16 (Windows is a native release target: same assets, an installer and launchers that need no POSIX shell) in `docs/platform/packaging-distribution/spec.md#311-windows-native-channel`.

Implementation evidence includes `packages/distribution/rust/src/fetch.rs`, `packages/distribution/rust/tests/fetch_download.rs`, the download tests in `test/rust-host/fgctl-init-download.test.mjs` and `test/rust-host/fgctl-init-download-sources.test.mjs`, `install.sh`, `.github/workflows/release.yml`, `.github/workflows/release-assets.yml`, `.github/workflows/ci.yml`, `test/install/install-sh.test.mjs`, `test/install/install-ps1.test.mjs`, `scripts/install.ps1`, `packages/distribution/rust/src/shim.rs`, `scripts/package-release-assets.mjs`, `scripts/check-glibc-ceiling.sh`, `scripts/ci-external-consumer.sh`, and `scripts/ci-external-consumer.ps1`.

## 3.2 Legacy Node Channel (retired)

`npm install -g github:vantt/forgent` is no longer an install channel and the README no longer offers it. It ships no native addon, so on it `fgos init` refuses and points to `fgctl init`, and `fgos doctor` reports `git-addon-unavailable`. A verb that exists only in the Rust host answers with the same pointer. The `fgos` entry point in `package.json` stays only for the dev checkout (3.3) and the legacy-node payload a release stages (`libexec/legacy-node/`).

## 3.3 Dev Checkout Channel

Contributors can source:

```bash
source /path/to/forgent/scripts/fgos-shell-integration.sh
```

The helper resolves command tiers in this order:

1. workspace installation;
2. dev checkout;
3. project-local install;
4. global install.

Building the Rust host from source needs two things a release install does not. The `fgos` host links pkm (`vantt/pkm`, pinned by tag) from a private repository, so Cargo needs read access to it: `gh auth setup-git` on a dev machine, the secret `PKM_READ_TOKEN` in CI. On Linux x64 the host links a static ONNX Runtime 1.31.1 that fgOS builds on Ubuntu 22.04 and publishes as the release asset `ort-static-1.31.1-linux-x64-glibc2.35`; `npm run ort:static` (`scripts/ort-static.mjs`) fetches it once per machine into `$XDG_CACHE_HOME/fgos/ort-static/1.31.1/`, accepts it only at its pinned sha256, and the build entry points (`npm run fgos:dev`, the test and staging scripts) pass it to Cargo as `ORT_LIB_LOCATION`. A hand-typed `cargo build` on Linux needs `npm run ort:static` and `ORT_LIB_LOCATION` set. Other platforms link ONNX Runtime the way the `ort` crate does by default.

## 4. Runtime Selection

The target runtime selection rule is:

```txt
workspace installation > dev checkout > project-local install > global install
```

Workspace installation is the tier-zero model. When `.fgos/installation/activation.json` points to a valid release and manifest entry, commands should enter through the workspace installation binary.

Legacy global/project install remains valid but should not silently override an activated workspace runtime.

## 5. Release Tree

The native release tree contains:

```txt
bin/fgos
libexec/legacy-node/
manifest.json
activation-stamp.json   # written by activation after a full verification
```

The release tree builder refuses unsafe payload shapes such as source entries escaping the checkout, symlinks in release payloads, and non-empty arbitrary output directories. In Git checkouts the shared source walker selects tracked and non-ignored untracked files, so ignored setup output never enters the payload; unpacked tarballs retain filesystem selection. This changes a release digest once when the previous builder included ignored output. The manifest carries `artifactDigest`, computed from canonical manifest content rather than archive bytes. `activation-stamp.json` is written into this tree by activation, not by the tree builder (`docs/platform/host-invocation-routing/spec.md`, 2026-12-13, and "Activation Boundary" below).

A release also ships the binary of each domain pack beside the host binary, at `<release>/bin/fgos-<pack>` (today `fgos-coding`), named by `entries.packs` (`{ "<pack>": "bin/fgos-<pack>" }`) with its digest in `files[]`; the host runs it for `fgos <pack> ...` only from a verified release (plan `261215-1236-coding-pack-and-authority`). The content payload carries the pack's data, `domains/<pack>/pack.yaml` and the domain's doctrine files, never the pack's Rust source: `package.json` `files` lists the `domains/coding` data entries one by one, so `domains/coding/rust/` stays out. A release built without Node must keep `domains/` in its content payload, because the host reads each pack's manifest from there. The doctor row `rust-host-binary-present` also checks every pack binary the manifest names.

Since documentation build step 1 (2026-11-24), the release's `fgos` host binary links pkm and a static ONNX Runtime, so a release ships no ONNX Runtime library and the Linux binary still needs no glibc newer than 2.35 (`scripts/check-glibc-ceiling.sh`). Measured on design-lap on 2026-11-24, the Linux host binary of release `648d59dc` is 77.6 MB, against 17.5 MB for release `29ea8197`, the last one before pkm was linked. The difference also holds every other Rust change between the two releases, so ONNX Runtime's own share is not isolated; the plan's estimate for it alone was about 20 MB. The payload carries pkm's licence files under `packages/semantic-search/third-party/pkm/` (`third-party.json` and `LICENSE`).

The decision index unions committed rows with local state (state wins by scope and decision ID, otherwise scope and timestamp); generator and doctor share this computation. Until cross-machine event history is complete, explicit removal requires removing a row from both state and the committed index.

Repository, workspace, worker-capsule, release-store, and projection layout boundaries belong to `contracts/repository-runtime-layout.md`. The spec should not inline the full tree; the contract is the source for layout details.

## 6. Doctor And Fix

There is no setup verb (`fgos setup` (12f8a187a) was retired, 2026-11-16). One-command workspace onboarding is `fgctl init`; after publishing the ready workspace activation, `fgctl` invokes the active local runtime tail:

```txt
local fgos init
local fgos doctor --fix
local fgos doctor
```

`fgctl init` therefore wires the agent hooks (through the registered fixes of `doctor --fix`) and writes no config defaults of its own. `fgctl init` ends on the last doctor report: `Ready: fgOS <tag> active (<digest12>)` plus `Next: fgos run "<prompt>"` with exit 0 when no `release`-scope row fails (a failing `machine` or `project` row is named in one `Note:` line and does not stop it; scopes are in `contracts/setup-doctor-registry.md`), otherwise `<N> checks need you:` and one numbered line per failing `release` row (its fix command, or its message when only a person can fix it) with exit 2 (`precondition`); it has no `--yes` flag. The tail's own exit status stays 0 whatever the checks say, so a tail that crashes is told apart from one that found checks to fix. A `.fgos/distribution.json` that exists but is not a pin stops `fgctl init` with exit 4 (`validation`) before anything is fetched; `fgctl --help` and `fgctl init --help` list 2 and 4 beside 0 and 1, and `apps/fgctl/tests/cli_surface.rs` checks those numbers against `packages/host-runtime/contracts/exit-codes.v1.json`. `fgctl`'s usage-error exit is 4, the table's `validation` code; 2 stays `precondition` alone.

`fgos doctor` and `fgos init` run in the Rust host. Doctor has one registry, `packages/distribution/contracts/doctor-registry.v1.json`, listing every row and fix in run order with its `owner`: `rust:<component>` (judged in process by that component's crate through an adapter under `apps/fgos/src/wiring/doctor/`) or `bridge:<step>` (the row's layer is still written in Node; the step, S6b or S7, is the one that moves it; the registry carries seven entries owned by each). The engine is `fgos-distribution::doctor` (status, fix attribution, `ok`, `next`, `--strict`, the JSON envelope and `--pretty`). The rows of bridged layers run in **one bounded Node rows bridge**, `src/setup/doctor-bridge.mjs` (deleted after bebe5a70f5), which the host starts through the legacy payload path (no verb, no route): one call per consecutive run of bridged fixes and one for all bridged checks, in exact registry order; when Node is missing, fails or times out, each bridged row is `fail` with the cause and `fix: null`, and the doctor still answers. A bridged row leaves the bridge when its step moves the layer; the bridge file goes with the last bridged row (step S7) and is live until then. `fgos init` composes the same Rust owners and uses the bridge only for the Work-store step. Node stays required until S6 (owner answer Q2 = (b): `requires.node` and the `fgctl init` preflight stay). The row `node-version-and-git` starts no Node of its own: it judges the `process.version` that the rows bridge's Node reports on its `end` line against the release manifest's `requires.node`, together with the Git floor. A missing Node, a Node that starts but never ends its call, or a Node older than `requires.node` fails it and names the Node to install; before any bridge call has answered, the row judges Git alone.

`fgos doctor`:

- runs registered checks;
- answers readiness only: can fgOS run correctly here (RUL109 (doctor answers readiness only; incidents and repo rules live elsewhere));
- does not write by default;
- reports pass/fail and what to do next: `ok` (true only when no check fails) and `next` (the commands to run);
- exits 0 whatever the checks say, and 1 with `--strict` when a check still fails;
- carries at most one read-only pointer row per component with live incidents, naming the component's own verb.

`fgos doctor --fix`:

- runs every registered fix, each a readiness repair;
- then reports checks;
- uses named fix registrations rather than ad hoc command-specific repair logic;
- repairs no incident: Git recovery is `fgos git recover` (also run by `fgos init`), stuck run attempts are adopted by the next `fgos run`, and the other incident verbs are named by the pointer rows;
- `--fix --only <fix-id>` (repeatable) runs just the named fixes and judges just the rows they repair;
- `--fix --dry-run` shows before it writes: each fix is listed as "would run" in the report's `fixed` entries (`changed: false`) and nothing is run, so no file changes. A hook fix names the hook file and shell-pin file it would write; a fix served by the Node rows bridge is listed as "would run" and is never called; any other fix says its files are known only when it runs. `--dry-run` without `--fix` is refused;
- keeps a backup: before a fix rewrites a file a person owns and its content changes, it copies the old file to `<file>.fgos-backup-<unix seconds>` beside it (a `-N` suffix when that name is taken) and names the backup in its message. That covers the hook fixes (settings and extension files), the config fixes (`config-refresh-docs`, `config-remove-redundant`, `config-move-*`, `config-remove-empty-provider-accounts`, `config-copy-to-destination`, which rewrite `config.yaml` or `private/accounts.yaml`) and `git-publication-refspecs` (which rewrites `.git/config`). One helper names the copy for all of them (`fgos_config::files::copy_beside`). A file left unchanged is not copied. `project-fgos-launcher` and `bin-discovery-cache` write only fgOS-generated files that a fix regenerates in full, so they are exempt and keep no backup;
- locates a parse failure: a hook file that is not valid JSON is left alone and reported with file, line and column (`<file>:<line>:<column>`) by both the fix (`skipped: malformed (parse failure at ...)`) and the hook row.

Exact registry behavior belongs to `contracts/setup-doctor-registry.md`.

The semantic-search component's rows serve every search space (`docs/platform/semantic-search/spec.md`; `fgos doc locate` is the first, `docs/platform/documentation/subcomponents/document-identity/spec.md` section 8.2). `semantic-search-model` checks the embedding model in the machine model folder `<machineReleaseStore>/models/` (one copy per machine, every file at its pinned size and sha256); a missing or corrupt file is a warning that lists the files, never a failure. Its fix `semantic-search-model-fetch` downloads the model (about 130 MB) through `curl` from `semanticSearch.modelSource` (default `huggingface`; a mirror or an offline folder), once per machine: a second `fgos doctor --fix` downloads nothing. A config that sets only the key's former name is refused by the fix, which names the key to set and never falls back to the default source. `semantic-search-index` is one read-only pointer row to `fgos search-space status` for every space: it warns with the number of spaces whose index (a directory per space under `.fgos/runtime/search-spaces/`) exists and is not ready, passes when the project has no index yet, and never fails. Both caches can be deleted without loss.

The `*-hook-wired` fixes (`fgos setup` (12f8a187a) is retired) render the agent guard hooks from one table (`packages/distribution/rust/src/agent_hooks.rs`): Claude Code `.claude/settings.json`, Codex `.codex/hooks.json`, agy `.agents/hooks.json` and the OMP and Pi extensions. Claude Code also gets the owner-reaction row on UserPromptSubmit (`fgos hook owner-reaction --event user-prompt-submit`, guarded `|| true`, 10 s; `apps/fgos/src/wiring/owner_reaction_hook.rs`), one friction producer among many: a reaction signal of `packages/observe/contracts/owner-signals.v1.json` in the owner's prompt records one `owner-communication` friction per signature through `fgos friction record --private-detail`, so the owner's words and the agent message they answer reach only the private detail store; it prints nothing and exits 0 on every path. Besides the dispatch and decision-question guards, every CLI gets the main-checkout delete guard (`fgos hook main-checkout-delete-guard`) before each shell tool call. It refuses a command that would mass-delete inside the main checkout of a fgOS project (a directory with a `.git` directory and a `.fgos` directory): `git clean` with `-x` or `-X`, `xargs ... rm`, `rm -r` of the checkout root, an ancestor of it or a top-level `.fgos`, `.claude`, `target` or `node_modules`, and `find ... -delete` or `-exec rm` under it; the inner command of `xargs` and `find -exec` is unwrapped, and a shell's script (its `-c` operand, or a heredoc or here-string fed to it) is judged too, while a shell reading its script from a pipe is refused in a main checkout. `rm -r` of a deeper path such as `.fgos/installation` is a named delete and stays allowed. It resolves the directory from the payload's cwd, every `cd` and `git -C`; a `cd` joined by `;`, `||` or a newline keeps the old directory in play, because the shell continues there when the `cd` fails; `NAME=literal` and `export NAME=literal` are followed. A directory or operand it cannot resolve (a variable, a command substitution, `cd -`) is refused where the command may run in a main checkout. A linked worktree and single named files stay allowed. The refusal names `fgos worktree remove <path> --delivered-to <ref> --discard-ignored` and `git -C <linked-worktree>`. It is a guard against accidents, not a sandbox: a command built to evade a shell reader (an alias, `${IFS}`, a script file) passes. Every CLI answers a call that cannot be refused before it starts the shim (starting it costs about 170 ms of node per shell call): one keyword list in `packages/distribution/rust/src/agent_hooks.rs`, pinned to `packages/distribution/contracts/delete-guard-prefilter.v1.json`, is rendered as a `case` over the payload in the Claude Code command, as the same script under `/bin/sh -c` in the Codex and agy commands (agy gets its `allow` decision on stdout for a skipped call), and as a regular expression inside the omp and pi extension before it spawns the shim. The list covers `rm`, `xargs`, `clean`, `-delete`, `eval` and every shell name the guard unwraps, and the guard's own test (`packages/git/rust/tests/delete_guard.rs`, over `packages/git/contracts/delete-guard-vectors.v1.json`) runs each refusal it records through it. The judgement is Git's (`packages/git/rust/src/delete_guard.rs`, D-ADR0089 (Git owns the mass-delete verdict)), answered natively by the host (`apps/fgos/src/wiring/delete_guard_hook.rs`, D-ADR0088 (guard hooks may run natively in the host)). Every row of every CLI carries the same guards and names the project's shim by its absolute path, so a hook runs from whatever directory a session starts in. A shell-run row (Claude Code, Codex, agy) lets the call through when the shim is missing or not executable, because the doctor row reports that; the OMP and Pi extension refuses a guarded call when the shim is missing, cannot start, times out or exits with any code but 0 or 2, naming the guard, so a lost shim never skips the guard unnoticed.

**The activated release, and the timer.** What runs for a project is the release the machine store holds for the project's ready activation (the launcher's rule, section 7 and the launcher rules in the retained distribution detail below). The shell-integration script and the managed timer name it; neither runs a tier-0 shim or anything committed under `.fgos/installation/`. `scripts/fgos-shell-integration.sh` runs that release and refuses a committed shim. The managed timer (`packages/distribution/rust/src/timer.rs`) reads the activated host through `activated_host_bin` (the activation's `releasePath`; it does not yet follow the launcher's digest-under-state-root lookup) and writes no timer when no activated host resolves. It also writes no timer when the project's state root is not the default `<home>/.local/state/fgos`: a unit started by the scheduler carries no `FGOS_STATE_ROOT`, so on a private root (a scratch or benchmark project) it would look in the default store and fail on every tick; the doctor row passes with that reason. It writes no timer either for a project that lives in `/tmp`, `/var/tmp` or `$TMPDIR` and not under the home directory, even on the default state root (a scratch or benchmark checkout would leave a timer that fails on every tick once it is deleted). Each timer fix first sweeps stale units: any unit carrying the schedule's marker, whatever its project, whose binary or `--dir` project no longer exists is disabled and removed, and a unit without the marker is never touched. A scheduler expands `%` and `$` and ends a line at a control character, so a timer value (binary, words, variables) that holds one of them is refused, never escaped.

The doctor row `git-fence-missing` (`apps/fgos/src/wiring/doctor/git.rs`) says activation comes first and points at `fgctl init` when the project has no ready activation. The row `shell-rc-source-lines-live` reads the person's rc files (`rc_lines.rs`) and warns, with file and line, for each fgOS integration `source` line whose script no longer exists; it repairs nothing, because deleting a line from a person's profile is theirs to do. Skill-file frontmatter is cut by one reader, `skill_stamp::cut_frontmatter`, which the stamp test and `uninstall.rs` both use.

**Closed-lane cargo targets.** `fgos worktree targets` lists the cargo target directories this project created (`<worktrees>/targets/<lane>`, `<worktrees>/<lane>-target` and the land target), the lane each belongs to and whether a process uses it. `--reap` removes only the targets of closed lanes that no process uses, with `cargo clean --target-dir`, and always keeps the land, release and seat targets (a head's build directory has its own size budget, `cleanup.headTargetBudgetGb`, trimmed by the tick sweep or `worktree targets`), but removes the directory of a head that no process uses and in which nothing was built within `cleanup.ttlDays`, after cleanup and whether or not it carries `CACHEDIR.TAG` (landed with `77b795ecb5`); a head's cargo directory is created with `CACHEDIR.TAG` through the one marker door, `write_cachedir_tag` in `fgos-git`, so `cargo clean --target-dir` accepts it; it refuses when no linked worktree could be listed, because an empty listing would make every lane look closed. Source: `packages/distribution/rust/src/targets.rs`, `apps/fgos/src/wiring/worktree.rs`. `fgos worktree remove` on a dirty worktree answers `worktree-dirty-preserved`.

## 6.1 Uninstall

`fgctl uninstall [--dry-run] [--yes] [--purge]` removes what fgOS installed in the project and keeps the person's config and data. It prints the plan first (every change, every keep, what is left to the person) and asks only at a terminal when `--yes` is absent; it never prompts without one. The order is fixed:

1. the project's activated `fgos uninstall --yes` reverses the wiring: the hook entries and generated extensions the install table wrote (`.claude`, `.codex`, `.agents`, `.omp`, `.pi`), the generated skill directories that carry the wrapper stamp, the git hooks path fgOS wired and the project's managed timers. Each file it rewrites or deletes is copied to `<file>.pre-uninstall-<time>` first, and an entry that is not fgOS's own (a user hook, a foreign skill directory) is kept and named;
2. `.fgos/installation/` goes, after its two records are copied to `.fgos/uninstall-backup-<time>/`;
3. with `--purge`, the release store entries go: only the entries of `releases/`, `quarantine/` and `installs/` whose names have the shape fgOS gave them, then each of those directories when nothing foreign keeps it. The rest of the machine state root (`identity/`, `locks/`, `machine-id`) is not release data and stays. Other projects pinned to a purged release need `fgctl init`.

A failed step makes every later irreversible step skip. A link is refused, never followed, in any component of a path it reaches; a root that is not absolute, contains `..`, or is `/`, `$HOME` or an ancestor of `$HOME` or of the project is refused. `fgos uninstall` itself refuses, before it reads or removes anything, a project root that is `/`, `$HOME` or a directory that contains `$HOME`, as a `precondition` refusal (exit 2). With an activation but no runnable shim the plan says to run `fgctl repair` and `--yes` changes nothing (exit 1).

Kept: `.fgos` data and `config.yaml`, the committed `.fgos/distribution.json` (so `fgctl init` can bring fgOS back) and the person's shell profile. Named but never removed: the `fgctl` binary, the `fgos` launcher beside it, a shell-rc line the retired `setup` wrote, and global agent config changed by `fgos wire-agents` (the plan prints `claude plugin uninstall fgOS@fgos-plugins`, `claude plugin marketplace remove fgos-plugins` and the backup note, because `wire-agents` records no ledger to undo it from). Source: `packages/distribution/rust/src/uninstall.rs` (`fgctl`), `apps/fgos/src/wiring/uninstall.rs` (the project half, `fgos uninstall`, composed from `agent_hooks.rs`, `skill_stamp.rs`, `timer.rs`, `rc_lines.rs` and RepositoryConfig); proofs the unit tests in both files, `apps/fgos/tests/cli_tests.rs`, `apps/fgctl/tests/uninstall_surface.rs` and `test/rust-host/fgctl-uninstall.test.mjs`.

## 6.2 Command Surface And Exit Codes

Both binaries answer `--version` (`fgctl <version> (<commit>, <date>)`, `fgos <version>`; `fgctl version --json` and `fgos version` carry the fields as data), print "Get started" with an "Agents / automation" line and exit 0 when run with no arguments, and answer `<verb> --help` on stdout with exit 0. Each `fgctl` verb and the five guided `fgos` verbs (`init`, `doctor`, `config`, `run`, `uninstall`) state what they change, their prerequisites, their options with defaults, examples, exit codes and the next command. The top-level list has a "Compatibility" section for deprecated manifest verbs; the retired `fgos setup` (12f8a187a) is not in it and answers "unknown verb". An unknown verb or flag gets a did-you-mean when one is near (`fgos-distribution::suggest`). Output carries no ANSI when stdout is not a terminal or `NO_COLOR` is set.

Exit codes:

| Case | `fgctl` | `fgos` |
| --- | --- | --- |
| Success, or nothing to do | 0 | 0 |
| Usage error (unknown verb, option, missing value) | 4 (validation) | 4 (validation) |
| `init`, `upgrade` or `repair` activated but a `release`-scope doctor row fails | 2 (precondition) | n/a |
| A committed pin that cannot be read | 4 (validation) | n/a |
| Failure | 1 | the category of the one exit-code map |

Settled deviation: the packaging standard asks for exit 2 on a usage error; both binaries use 4 because 2 is `precondition` in the one exit-code map that 80 verbs and their tests use (owner choice Q-A, default taken; `fgctl` followed the standard until 2026-12-06, when a usage error and "activated but not ready" shared exit 2 and a release run read a rollback's exit 2 as `rollback-failed`). Exit 2 from `fgctl` now means one thing: activated, with checks listed. The release run reads a rollback that exits 2 as rolled back, with the reason.

The release run's apply step applies the tree the run checked. The recipe key `release.stage` lists commands the run executes in the clean check checkout after every check passed (only for a reversible release); `FGOS_RELEASE_STAGE_DIR` names an empty directory outside the checkout for them to write the tree to, and the apply then runs with `FGCTL_FROM` set to it, so the apply argv itself (`fgctl upgrade`) does not change. The directory is removed when the run ends. The apply always carries `FGOS_RELEASE_RUN=1`: `fgctl upgrade` with that variable set and neither `--from` nor `FGCTL_FROM` refuses `release-run-needs-source` (exit 3, `conflict`; nothing is downloaded) instead of falling through to a version, the pin or the newest release. `scripts/build-rust-distribution.mjs` takes `FGOS_RELEASE_STAGE_DIR` as its output when `--out` is not given. Source: `packages/session-host/rust/src/release.rs`, `packages/run-supervisor/rust/src/head_request.rs`, `packages/distribution/rust/src/init.rs`. The refusal of a release older than the `git-wal-v1` addon (`git-addon-missing`) names its next step: to activate that older release, install its own `fgctl` with that release's install script (`install.sh`, or `install.ps1` on Windows) for the refused release's own tag (from its manifest), then restore the global and project config files the upgrade moved. `fgos doctor` exits 0 whatever the checks say and 1 with `--strict` (owner choice Q-B, default kept; `ok` and `next` carry the verdict).

**Starting a release when no head is alive.** `fgos release run` is served only through a head's request socket, so a shell, or any session that is not a head, cannot call it. With no head alive, the owner or the secretary starts a supervisor head (`fgos session start supervisor --name <name>`), and that head runs `fgos release run`; if no secretary is alive either, the owner starts the supervisor from a shell with the same command. This takes no new grant and no new door (row p-f3vvnxyd43; the argv is the one in `fgos session start --help`).

`fgctl init`, `upgrade` and `repair` end on one result: `Ready: fgOS <tag> active (<digest12>)` with `Next: fgos run "<prompt>"`; `nothing to do: fgOS <tag> already active, doctor ok` when the release was already active and the doctor is clean, with no failing row of any scope (no `doctor --fix` and no second doctor run in that case); or the numbered list of `release`-scope checks that need the person (exit 2). A `Note:` line follows when the tail moved a legacy config (the note says the global config file moved and that projects on an older release refuse until `fgctl upgrade`). `fgctl verify` prints `verified <digest12>`; `fgctl status` ends on `active <digest12>`.

## 6.3 Pin Drift

The committed pin stays exact-digest (`.fgos/distribution.json`). When the active release is not the one the pin names, `fgctl status`, `fgctl verify` and the doctor row `activation-matches-pin` say `active <digest12> != pin <digest12> (override: <reason or none>)`. The row is a warning that never fails the doctor and has no registered fix (its `fixCommand` names both choices: `fgctl init` to follow the pin, or `fgctl upgrade --from <build>` when the project is ahead on purpose, which leaves the committed pin alone and records the local-build override in the activation; `fgctl repair` back to a local build and a `file://` source behave the same). The digest-only-pin error lists the three ways out (`--from <release>`, `FGCTL_VERSION=<tag>`, `--override-pin <reason> --from <staged release>`). A pin file that exists but is not a pin is reported as unreadable and `fgctl init` refuses (exit 4). The pin moves at each official release: `FGCTL_VERSION=<tag> fgctl upgrade`, then commit `.fgos/distribution.json` (release how-to). Source: `packages/distribution/rust/src/init.rs` (`pin_drift`, `read_tracked_pin`), `packages/distribution/rust/src/release_rows.rs` (`check_activation_matches_pin`); proofs the golden `packages/distribution/rust/tests/goldens/pin-drift-cases.json` read by `tests/pin_drift.rs`; the row's own cases are in `release_rows.rs`.

## 6.4 Release Defaults And Agent CLIs

The release's standard config routes only to agent CLIs that are on `PATH` (`claude`, `codex`, `omp`, `pi`). An executor whose programs are all absent is skipped with the reason `cli-missing` (visible in `fgos dispatch explain`); on a machine with none, `fgos run` exits 4 with `agent-cli-missing`, the CLIs it looked for and the fix. Detection is stateless (probed at bind time and by the doctor rows through `isCommandAvailable`), so a CLI installed later just works. The standard names no machine's own routing: the `thehive` pool cells and the `ak:cook` skill declaration are declared by a machine in its own `~/.fgos/config.yaml`. The doctor rows `trust-store-readable`, `agent-cli-project-trusted`, `executor-skills-installed` and `confined-pane-accounts` skip a CLI that is not installed, and `seat-binding-dry-bind` treats a seat that no installed CLI can serve as a warning that names the CLI to install. A claude seat that runs in the sandbox needs a login of its own (`~/.fgos/private/claude-login`) and a `runner.providers.claude.accounts` entry; until then `confined-pane-accounts` fails (how-to 5.3.1).

## 6.5 Agent Shell Pin

Where fgOS wires an agent CLI into a project, the CLI's shell tool runs one known bash, so a bash idiom (for example an unquoted `$IDS` list in `for i in $IDS`) means the same whatever the person's login shell is. The pin is written by the same fill-only install as the hook rows (`packages/distribution/rust/src/agent_hooks.rs`, site and keys in `packages/distribution/contracts/agent-hooks.v1.json` `shellPin`) and never touches a file outside the project:

- Claude Code: `env.CLAUDE_CODE_SHELL` in the machine-local `.claude/settings.local.json` (machine-local; a linked worktree is a separate checkout and has no copy until its own hook-row fix runs). pi: `shellPath` in `.pi/settings.json`.
- The value is the absolute path of a bash that answers `--version` with `bash`; a value already there that names such a bash is kept, one that does not is replaced only when it names a file that is gone, otherwise left for the person (doctor says "repair it by hand").
- codex, agy and omp have no project setting that selects the interpreter of the model's shell tool (omp's `shellPath` covers services, terminals and `!`; its plain tool runs an embedded engine). They are not pinned. codex and agy get a zsh trap check in the delete guard (`packages/git/rust/src/delete_guard.rs`, enabled by `--cli=codex` in the codex hook row and by the agy hook format; shell taken from the account login shell, because codex reads `pw_shell`, not `$SHELL`). It refuses an unquoted scalar `for ... in $VAR` and an unmatched or option-operand glob, with a fix hint. omp is not trapped.
- The doctor row `agent-shell-pinned` reports each wired CLI's pinned path and first `bash --version` line and fails (never warns) on a missing pin, a pin that is not an executable bash, or no bash on PATH; the hook-row fixes repair it.
- The always-loaded rule `core/instructions/agent-shell-commands.md` states the bash 3.2 floor. Tracked `.sh` files name `sh` or `bash` by shebang (`test/repo/tracked-shell-scripts.test.mjs`) and CI runs shellcheck with that dialect.

Evidence and the per-CLI facts: `plans/261204-1306-agent-shell-pinned-bash/reports/` (`agent-shell-traps.md`, `live-proof.md`, `closing.md`).

## 7. Global, Project, And Dev Contexts

fgOS recognizes multiple contexts on one machine:

| Context | Rule |
| --- | --- |
| Workspace activation | Highest-priority runtime selection when valid. |
| Dev checkout | Contributor self-hosting path. |
| Project-local install | Local `node_modules/.bin/fgos` can be selected before global install. |
| Global install | Fallback path, with cache populated by registered fix paths. |
| Project config | Overrides global config for matching keys. |
| Global config | Fills missing project config keys and stores machine-wide defaults/cache. |

## 8. Plugin And Skill Packaging

Skill packaging is a distribution concern when one canonical fgOS skill must be rendered into host-specific surfaces:

- `.agents/skills` for portable Codex/OpenAI skill projection;
- `.claude/skills` for Claude wrapper projection;
- `plugins/fgOS/skills` for plugin-only consumers.

No Gemini target is provided (the unused prototype generator was removed on 2026-11-09).

The canonical skill body belongs to the owning component or domain. Packaging-distribution owns only the generated/adapted host surfaces, install packaging, and stale/missing-target checks.

Current implementation assembles canonical skills from `core/skills` and `domains/*/skills`, generates `.agents/skills` and `.claude/skills`, and mirrors required `fgos-*` dev skills into the fgOS plugin. Mirror integrity is tested by `test/skills/fgos-mirror.test.mjs`; doctor/fix checks detect missing or stale plugin packaging surfaces.

The render writes only skill names fgOS owns, refuses what it cannot prove it wrote, and is a fixed point; a new worktree receives the foreign skill directories of the main checkout without naming any kit. These rules, their proofs and the one known limit are in `contracts/skill-package-distribution.md` section 3.1.

Exact source-of-truth, host adapter, trigger vocabulary, and doctor/fix obligations belong to `contracts/skill-package-distribution.md`.

## 9. Instruction Composition And Projection

Instruction packaging is a distribution concern when rules from platform, component, domain, workspace, command, or skill sources must become host-visible instructions. The rule store, composition and the `when:` key registry belong to the Agent Context Engine (`docs/platform/agent-context-engine/spec.md`); selecting rules for a start, budgets and reading plans belong to the agent start context component; packaging-distribution owns discovery, installation, writing host files, the projection ledger, block markers, projection health and repair (see the 2026-11-26 decision in the decision history, which supersedes main RUL102 (composition belongs to the Agent Context Engine, delivery stays in packaging-distribution), and the boundary in `contracts/instruction-composition-and-projection.md`).

`AGENTS.md` is the primary portable projection when a host supports it. Host-specific files such as Claude or Gemini context files should be generated only for host syntax, plugin/extension behavior, command surfaces, or compatibility gaps.

The hard contract is merge policy, not Markdown rendering. Composition must resolve rule force, authority, specificity, valid override/refine relationships, and conflicts before rendering any projection.

Exact instruction unit fields, rule force, composition order, conflict rules, effective instruction set, and doctor/fix obligations belong to `contracts/instruction-composition-and-projection.md`.

### 9.1 Outside text: scan, capture and check

Other tools write instruction text into the files agent CLIs read whole (`AGENTS.md`, `CLAUDE.md`, a project's
`.claude/rules/`). Packaging-distribution finds that text, cuts it at the tool's own boundaries and hands it to the
Agent Context Engine to hold (ACE spec, section 9); it never edits a tool's text or installer. A tool's own switch to
write less (`writeLessSwitch` in `distribution/outside-tools.v1`) is shown as a hint, never used as the mechanism, since
not every tool has one. Data: [instruction-readers.v1.json](../../../packages/distribution/contracts/instruction-readers.v1.json)
(which files each CLI reads, with scope, walk, symlink rule and byte cut) and
[outside-tools.v1.json](../../../packages/distribution/contracts/outside-tools.v1.json) (thin adapter rows for known tools:
paths, markers, sub-boundaries, volatile lines, equivalent rewrites, version and presence probes). A tool with no row still
works and is named `unknown:<marker name slug>`.

**What is outside text.** In the files a CLI reads whole, text fgOS did not render: (a) a marker-delimited block whose
markers are not fgOS's, and (b) a whole file in a read-whole folder (`.claude/rules/`) that fgOS did not render (no
fgOS generated header). Unmarked text in `AGENTS.md` or `CLAUDE.md` (the project's own head, the `@AGENTS.md` import) is
the project's own: it stays, and the check reports a change to it but never moves it.

**Marker grammar (any tool, no adapter).** Own-line HTML comments, matched case-insensitively:
`<!-- NAME:start -->` ... `<!-- NAME:end -->` and `<!-- BEGIN NAME -->` ... `<!-- END NAME -->`, with an optional `:label`
after start or end (AgentKit writes `<!-- AGENTKIT-OMP:START:engineer -->`). `NAME` ends at the first colon-delimited field
equal to `start` or `end`. A `NAME` that starts with `fgos:` is never outside text (fgOS's own blocks). Each end marker
pairs with the nearest earlier start marker of the same `NAME`. A start marker left unpaired stays in place and is
reported (a tool that rewrites from it could swallow a line it does not own). A duplicate start marker byte-identical to
a paired start of the same `NAME` is removed by capture with that block.

**Names and paths.** A tool or unit name is a slug `^[a-z0-9][a-z0-9._-]{0,63}$`; anything else gets a digest-derived
slug and the raw text stays data, so a name read from outside bytes is never used as a path. Every path is `lstat`-checked:
a symlink, or a path that resolves outside the project root, is a problem, never read or written, and ancestor and global
files are read only as regular files in the reader rows' folders. A file that cannot be read is recorded as data, never
raised.

**Canonical unit form.** Trailing blank lines trimmed, one final newline. Digest, held bytes and comparison use it. The
digest is taken after the tool's volatile lines are removed and its equivalent rewrites applied, so a re-index reads as
unchanged and AgentKit's `.claude/rules` file (`/ak:`) and its `AGENTS.md` block slice (`/ak-`) are one unit with two
sources.

**Units.** A marker block is one unit; a tool's `subBoundaries` cut it further at the tool's own headings (AgentKit's block
into its eight files); a file in `files` or an unknown whole file is one unit named by its stem. Never cut inside a text,
never edited.

**The route** `fgos internal outside-text` has three ops:

| Op | Does |
|---|---|
| `scan` | read-only: answers `units` (tool, unit, source with `tracked` and byte span, digest, `heldDigest`, state `unheld`, `changed` or `held-but-present`), `held` (held units no file carries), `unselectable` (outside bytes in ancestor and global files, with their size), `projectText`, `problems` (symlinks, unpaired starts, unreadable files) and `writeLessSwitch` (the tool's own write-less hint) |
| `capture` | for each unit: hold it (ACE store), fsync, read it back and verify the digest, re-read the project file and compare it with the digest the scan recorded (a changed file is refused and left untouched), then write the file without the unit through a temporary file and rename, keeping its mode. A crash in between leaves `held-but-present`, which the next capture converges. A gitignored or untracked source is removed only when a held unit equal to it after the tool's equivalent rewrites exists, and only by the exact path the scan names; otherwise it is reported and left. Idempotent by digest. Answers `held`, `unchanged`, `changed`, `refused`, `problems` and `cut`; exit 1 when `refused` is not empty. A unit whose only sources are untracked and not yet held is refused `untracked-source-not-held`; a symlink or a non-regular file is refused `unsafe-path`. |
| `check` | read-only: unheld and changed units since the last capture, one entry each (tool, file, bytes, digest); exit 1 when there is any |

A host that answers no line for the route is the refusal `outside-text-route-unavailable` (any other refusal of `capture` except `untracked-source-not-held` is `OUTSIDE_TEXT_CAPTURE_REFUSED`), never a silent skip, so a gate cannot pass
with outside text still in the files. Every op takes `--protocol 1` and optional `--root <dir>`, and answers one framed line `\x1eFGOS-OUTSIDE-TEXT {v,protocol,op,result|error}` (it has no `--json` flag; the line is the JSON).

**Setup steps.** `fgos init` (run again on an installed project; its answer carries `outsideText` when a unit was held, changed or refused, or `outsideTextWarning` when capture failed, never a refusal) and `npm run build:skills` (this repository) capture; keep
the label of an unchanged digest; mark a changed digest pending and relabel it; then write the files without outside text.
Relabelling goes through the existing doors only: when an out-of-process executor serves `review`
(`fgos dispatch decide --for review`) the step calls `fgos run --capability review` and ACE's label door; otherwise
pending units stay skill lines and the step prints how to label them. The setup projection writes only what `compose`
returns for a setup start (`outsideBlocks[]`).

**Between setups.** `check` runs in the SessionStart hook of Claude Code heads and hand-opened sessions (one line per
changed unit in the hook context; the other CLIs see it through the doctor row) and before `fgos land` (a warning,
never a refusal).

**Doctor.** One read-only pointer row `outside-instruction-text` (warn only, never repairs): "N outside units not held,
run `fgos init`". The registry row is in `doctor-registry.v1.json`.

## Retired Setup Scenario

`fgos setup` (12f8a187a) is retired (2026-11-16). The scenario it had keeps one holder, marked retired: [Setup and doctor registry — Setup](contracts/setup-doctor-registry.md#setup); the retirement itself is [section 4 of that contract](contracts/setup-doctor-registry.md#4-retired-fgos-setup). This spec does not keep a second copy.

## Dependency Upgrade Discipline

- **RUL107 (a third-party crate that a component's contract rests on is pinned exactly and has an upgrade record and acceptance tests; 2026-10-23).** Such a crate (the YAML parser under `fgos-yaml-doc`, the JSON Schema validator under `fgos-config`) is pinned with `=` in the root `[workspace.dependencies]`, never a range; the package that relies on it carries an `upgrade-record.md` (what was read, transitive crates, audit coverage, deny result, known defects with their guards and upstream links, bump procedure, owner sign-off) and acceptance tests that fail when a bump changes a behavior the contract depends on, including one test per known defect that fails when upstream fixes it. A bump lands only when those tests pass and the record is updated. Backlog item p-3c9e7a15 extends this to every dependency. Records: `packages/yaml-doc/upgrade-record.md`, `packages/config/upgrade-record.md`.

- **RUL108 (every YAML parse goes through the native door: one Rust parser behind `src/config/yaml.mjs`, deleted after b9912669cd; supersedes RUL101; 2026-10-23).** `fgos-yaml-doc` (parser `saphyr-parser` =0.2.2, pinned and vendored under RUL107 (a third-party crate under a component contract is pinned exactly with an upgrade record and acceptance tests)) is the only YAML parser. `parseYaml(text, { filename })` keeps its signature and calls the addon's `yaml` namespace with the `tool` profile; objects reach JavaScript from JSON text, so a `__proto__` key stays an own key; a Rust panic becomes the named refusal `yaml-internal-error` and never aborts Node. There is no JavaScript fallback: a process that cannot load the addon fails every YAML read with the door's named error (`git-addon-unavailable` or `git-addon-not-shipped`). `package.json#dependencies` stays empty. `test/architecture.test.mjs` fails on any YAML library import anywhere, the door included; `.github/cargo-deny.toml` bans the other Rust YAML crates. Authority for what YAML means: `docs/platform/yaml-document/spec.md`.

The former vendored-parser upgrade procedure is retained only as superseded history below; current parser maintenance follows `packages/yaml-doc/upgrade-record.md` and RUL107 (third-party crates under a component contract are exactly pinned with an upgrade record and acceptance tests).

## 10. Non-Goals

Packaging-distribution does not define:

- workflow semantics after a correct local runtime has been selected;
- shared gateway/dashboard serving many projects;
- confinement policy behavior beyond doctor/fix readiness checks;
- host invocation provider routing inside the selected runtime.

## 11. Verification

Use:

- `verification/implementation-alignment.md` for claim-by-claim status;
- `verification/install-and-release-proof.md` for proof paths and commands.


## Retained Scope Map Source Detail

The distribution rules below include the setup and doctor registry contract at `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md`.

### Packaging Distribution Scope Map

```txt
Legacy status: Promoted migration/source map
Promoted to:
- docs/platform/packaging-distribution/README.md
- docs/platform/packaging-distribution/spec.md
- docs/platform/packaging-distribution/verification/implementation-alignment.md
Current reader entry: docs/platform/packaging-distribution/README.md
Use this legacy file for: Original scope classification source
Do not use this legacy file for: Current canonical navigation
Last reviewed: 2026-09-13
```

> Status: historical redirect. The active area boundary now lives in
> [docs/platform/packaging-distribution/README.md](../../platform/packaging-distribution/README.md),
> with preservation tracking in
> [source-preservation-audit.md](verification/source-preservation-audit.md).
> Keep this file only as the discussion-era concern map.

**Status:** Historical architecture discussion map.
**Date:** 2026-09-04.
**Purpose:** Preserve the concern split that was promoted into
`docs/platform/packaging-distribution/**` without letting this old map compete
as the current navigation surface.

Packaging distribution is not one component. It cuts across bootstrap,
runtime payload, project semantics, host surfaces, state authority, skill/prose
materialization, runner autonomy, Rust migration, and product packaging
cleanliness.

This document maps those concerns to the architecture documents that should own
or reference them.

#### 1. Concern Map

| Concern | Core Question | Primary Architecture Home | Notes |
|---|---|---|---|
| Global bootstrap/control | What can the machine-level command install, repair, upgrade, or start? | `docs/platform/packaging-distribution/README.md` | `fgctl` owns bootstrap and machine services. It must not own project workflow semantics. |
| Project-local runtime payload | What exactly is installed into a project and how is it identified? | `docs/platform/packaging-distribution/README.md` | Includes CLI, host/runtime, legacy Node payload, Rust artifacts, runner, adapter, skills, agents, prose, docs, manifest, ledger. |
| Workspace/runtime/work-state topology | How do worktrees share release content and work-state authority without forcing one active runtime or dirtying/racing each other? | `../system-architecture/architecture/workspace-topology.md` | Critical for coding-domain worktree isolation. Release store, workspace activation, work-state coordination, and projections have different scopes. |
| Runtime identity records | How does a project prove which fgOS runtime it is running? | `docs/platform/packaging-distribution/architecture/runtime-identity-and-activation.md` | Central contract for version safety, activation, drift detection, downgrade refusal, rollback, and provider identity. |
| Init/doctor/repair | Which layer may create workspace state, materialize projections, repair config, or repair runtime files? | `docs/platform/packaging-distribution/README.md` | Target architecture removes `setup` as onboarding behavior; `fgos setup` (12f8a187a) is retired (2026-11-16) and answers "unknown verb". `fgctl init/repair/upgrade` may change runtime identity; local `fgos init`, `fgos doctor --fix`, and final read-only `fgos doctor` operate under the installed identity. |
| Host-visible skills/agents/prose | Where does canonical workshop material live, and how does the host discover it? | `docs/platform/packaging-distribution/README.md`, `docs/platform/component-boundary.md#component-boundary` | Canonical source belongs to the local runtime payload; host-visible files are projections with ownership/fingerprint records. |
| Shared web dashboard | Is the web UI one shared surface or one per project? | `docs/platform/packaging-distribution/architecture/future-constraints.md`, later gateway/herdr architecture | Architecture constraint only for now; not active delivery scope. |
| Shared gateway front door | Is the gateway shared or per-project? | `docs/platform/packaging-distribution/architecture/future-constraints.md`, later gateway architecture | Architecture constraint only for now; not active delivery scope. |
| Project Runtime Adapter | Who translates stable web/chat command context into local project semantics? | `docs/platform/packaging-distribution/architecture/future-constraints.md`, `host-invocation-routing/*`, `docs/platform/component-boundary.md#component-boundary` | Adapter is versioned with the local project payload. Design enough now so packaging can carry it later; do not implement shared gateway/web now. |
| Host invocation/provider routing | How does a selected payload route an operation to Rust, legacy Node, runner, plugin, or external provider? | `host-invocation-routing/*` | Distribution selects the payload/adapter first; host invocation routes inside that payload. |
| Runner/autonomy payload | Which runner version drives a project? | `docs/platform/packaging-distribution/README.md`, runner architecture/spec later | A runner that mutates project state must come from the selected project's local payload/version. |
| Global daemon/MCP substrate | Which services may be global without owning project semantics? | `docs/platform/packaging-distribution/architecture/future-constraints.md`, later gateway/substrate architecture | Allowed direction: project registry, read-model cache, event/signal/mailbox/bus, process supervision. Not all fgOS verbs as MCP. |
| Rust host release | What artifact shape is needed before Rust becomes the installed public `fgos` entry? | `host-invocation-routing/*`, `docs/platform/packaging-distribution/README.md` | Rust R1 requires install/upgrade/rollback, compatibility payload placement, and payload identity. |
| fgOS self-development cleanliness | How does fgOS dogfood itself without dirtying the product package surface? | `docs/platform/packaging-distribution/README.md`, possibly later self-hosting note | This is a special case of local workshop files coexisting with product source in the same workspace. |
| Coexistence with other harnesses | How does install avoid overwriting another tool's hooks/skills/host files? | `docs/platform/packaging-distribution/README.md`, `docs/platform/component-boundary.md` | Preserve D-ADR0009 (detect other harnesses and require ownership before shared-path writes): detect, yield, and require explicit ownership before writing shared host-visible paths. |

#### 2. Historical Document Split

This discussion proposed the split below. The active promoted split now lives
under `docs/platform/packaging-distribution/**`.

```txt
docs/architect/
  workspace-topology.md
    repository/workspace/work-state identities, state classes, modes,
    operation-to-root matrix, lifecycle/failure modes, dirty-tree rules

docs/architect/packaging-distribution/
  README.md
    discussion spine and target model later promoted to platform docs

  scope-map.md
    this file; concern map and document routing

  runtime-identity-and-activation.md
    immutable release manifest, workspace activation binding, pin, projection
    ledger, migration journal outline, invocation lease, drift, rollback,
    quarantine

  future-constraints.md
    future shared web/gateway constraint, Project Runtime Adapter,
    out-of-process protocol, global substrate boundary

  history/distribution-baseline.md
    old Node/npm baseline and generated-spec fragments preserved as input

future optional splits, only when they outgrow runtime identity:
  fgctl-and-local-fgos-contract.md
  workshop-materialization.md
```

[Workspace Topology Architecture](../system-architecture/architecture/workspace-topology.md) must be read before
runtime identity, because packaging consumes topology rather than owning it.
[Runtime Identity And Activation](architecture/runtime-identity-and-activation.md)
is the promoted first packaging-specific contract. Gateway/web itself is not
active delivery scope; its constraints live in
[Future Constraints](architecture/future-constraints.md).

#### 3. Boundary Rule

Use this rule to decide whether a detail belongs in packaging/distribution:

```txt
If the detail affects which fgOS payload is selected, trusted, materialized,
started, repaired, upgraded, or allowed to mutate a project, it belongs in
packaging/distribution.
```

Use this rule to decide whether it belongs elsewhere:

```txt
If the detail assumes the correct local payload is already selected, then it
probably belongs in host invocation, runner, work-state, agent coordination,
domainization, or gateway architecture instead.
```

Examples:

- "Where is `.fgos/runtime/bin/fgos` installed?" belongs to distribution.
- "Which provider handles `work.pick` after the local payload is selected?"
  belongs to host invocation/provider routing.
- "Can shared gateway accept a remote chat command for a project?" belongs to
  gateway/host surface later. For now, distribution only records the boundary
  so local payload shape does not make that impossible.
- "How does shared gateway translate that command into this project's semantic
  verb?" belongs to Project Runtime Adapter, currently recorded under
  distribution because it affects package shape.
- "Which event schema version is valid for this project?" belongs to
  work-state semantically, but distribution must record which local payload
  owns that schema.
- "Where do generated `.agents/skills` files come from?" belongs to
  workshop materialization under distribution.

#### 4. Historical Architecture Position

The promoted direction captured from this old map is:

```txt
fgctl
  machine/global bootstrap and service control

shared web/dashboard
  future one human-visible surface for many projects
  not active delivery scope

shared gateway front door
  future stable remote/chat/UI command contract and project selection
  not active delivery scope

Project Runtime Adapter
  versioned with each project-local fgOS payload
  translates shared UI command context into local project semantics

project-local fgOS payload
  owns workflow semantics, state schema, runner version, skills/prose,
  doctor/init behavior, and provider routing for that project
```

The unresolved future deployment question is behind the shared gateway:

```txt
shared gateway front door
  -> per-request local process
  -> per-project worker process
  -> future project-local daemon
```

That execution choice should remain open until payload identity, adapter
contract, and repair semantics are clearer. Active delivery should focus on
project-local packaging/distribution and Rust `fgos` CLI correctness.

#### 5. Activation Boundary

The activation-boundary shape captured here was:

```txt
acquire artifact
  -> stage immutable release in shared release store
  -> verify release manifest
  -> prepare workspace with candidate runtime
  -> publish ready workspace activation binding atomically
  -> allow project-state mutation
```

No project workflow command should run from a payload that has not crossed the
activation boundary. `fgctl` owns acquisition, staging, verification,
workspace binding publication, repair, upgrade, rollback, and quarantine.
Local `fgos` owns project semantics only after this workspace has a ready
activation binding and the runtime is write-compatible with the selected
work-state root.

Verification at step 3 leaves `activation-stamp.json` beside the release's own
`manifest.json`: each declared file's path, size, inode, `mtime_ns`, `ctime_ns`
and the digest of the manifest it was taken for, written through the
durable-file door once `fgctl init`, `upgrade` or `repair` has verified the
whole candidate. Activation is its only writer, and the running host only reads
it: a call after activation compares those stats and reads no byte of the
release, and hashes the whole release when the stamp is missing or disagrees.
The stamp is not part of `files[]`, an older host ignores it, it is deleted
with its release, and it proves the declared files are unchanged since that
verification, never that their bytes are the intended ones
(`docs/platform/host-invocation-routing/spec.md`, 2026-12-13).



## Retained Workspace Runtime Model Source Detail

Retained source material — complete source units from `docs/architect/packaging-distribution/workspace-runtime-model.md` at `77830ba77eb05991d95b005919776ee6254e833b`. Source design, dated status and obligations are preserved here; this carriage does not certify current implementation. Relative links retain their destination.

### Workspace Runtime Model

```txt
Legacy status: Superseded pointer
Superseded by:
- docs/platform/system-architecture/architecture/workspace-topology.md
- docs/platform/packaging-distribution/architecture/runtime-identity-and-activation.md
Current reader entry: docs/platform/packaging-distribution/README.md
Use this legacy file for: Redirect only
Do not use this legacy file for: Current model detail
Last reviewed: 2026-09-13
```

> Status: historical redirect. Active topology remains
> [docs/platform/system-architecture/architecture/workspace-topology.md](../system-architecture/architecture/workspace-topology.md), while active
> packaging-distribution runtime records live under
> [docs/platform/packaging-distribution/](../../platform/packaging-distribution/README.md).
> Keep this file only as the old pointer that explains the split.

**Status:** Moved.
**Date:** 2026-09-04.

Workspace/runtime/work-state topology is broader than packaging/distribution.
The canonical architecture document is now:

[Workspace Topology Architecture](../system-architecture/architecture/workspace-topology.md)

Packaging/distribution consumes that topology for release store placement,
workspace activation binding, projection ledger scope, leases, and dirty-tree
rules. Do not update this file with new topology decisions; update
`docs/platform/system-architecture/architecture/workspace-topology.md#workspace-topology-architecture` instead.

## Retained Distribution Source Detail

Retained source material — complete source units from `docs/specs/distribution.md` (deleted in 97dd62aa7) at blob `13d2e172de35a570d148022d4c859cac05223acb`, after the boundary main sync. Dated decisions, implementation rules and recorded gaps are retained; current assertions remain subject to the independent truth sample.

---
area: distribution
updated: 2026-10-16
sources: [distribution-packaging, str76-runner-bootstrap, str77-79-doc-gap-fixes, str87-fgos-install-ux, str88-fgos-pnpm-lifecycle, str87-fgos-setup-doctor]
decisions: [12aedbc8, 469f4c79, 5d669ff6, 38f7e0b8, ea8b9a8d, cbb4736a, 862ac01f, b799cbaa, 563db0a9, e52cc667, e8852403, 4cb11e46, 589eb4b0, 175cfc08, 1005dae0, 4206a0a6, 7d982955, ef531b22]
coverage: full
---

```txt
Legacy status: Promoted source
Promoted to:
- docs/platform/packaging-distribution/spec.md
- docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
- docs/platform/packaging-distribution/verification/implementation-alignment.md
- docs/platform/packaging-distribution/history/distribution-baseline.md
Current reader entry: docs/platform/packaging-distribution/README.md
Use this legacy file for: Generated/curated source facts during migration
Do not use this legacy file for: Final human navigation or post-migration authority
Last reviewed: 2026-09-13
```

### Spec: Distribution

How a developer gets the `fgos` command running — either
onto their own machine and into their own project from outside the forgent
source repository, or directly from inside a checkout of the source
repository itself, without a separate install. Used by: a developer who
wants to run `fgos` in a project that is not this repo, and a forgent
contributor working inside this repo's own checkout (or a linked worktree
of it).

#### Entry Points & Triggers

- `npm install -g github:vantt/forgent` (run anywhere) → resolves and installs
  the `fgos` command globally from the forgent GitHub repository.
- After install, `fgos init` (run inside the target project) → on the npm
  channel it refuses (`git-addon-unavailable: addon not shipped on this
  channel: onboard this project with fgctl init`) and changes nothing: this
  channel ships no native Git addon and Git has one door, so a project is
  onboarded with `fgctl init`, whose activated release carries the addon. The
  init/doctrine/marker-detection behavior itself (owned by the coexistence
  area, see `docs/platform/coexistence/spec.md`) runs from that activated release.
- Sourcing the dev checkout's shell helper file from a contributor's own
  shell profile → makes `fgos` available directly from any
  location inside a checkout of the forgent source repository itself
  (including a linked git worktree of it), with no separate install step.
- `fgos setup` (12f8a187a) (run anywhere) → retired (2026-11-16); answers "unknown verb".
  New workspace onboarding uses `fgctl init` (which downloads the latest
  release when `.fgos/distribution.json` is absent, RUL15 (fgctl init downloads a checksum-verified release when no source is given))
  plus local `fgos doctor --fix` and `fgos doctor`; the config files, hook
  wiring and Claude Code hook come from `fgos init` and the registered fixes.
- `fgos doctor` (run anywhere) → reports whether the environment is set up
  correctly (Node/git present, shell helper sourced, config up to date).

#### Data Dictionary

| # | Element | Meaning | Values | Required | Default |
|---|-------|---------|--------|----------|---------|
| 1 | Package name | The npm package identity used for the git-based install command | `forgent` | yes | — |
| 2 | Package version | A semantic version string tooling (e.g. packaging commands) needs to treat the package as valid | semver string | yes | `0.1.0` |
| 3 | Distribution file allowlist | The exact set of paths shipped to anyone installing the package — everything else in the source repo is excluded | `bin`, `src`, `scripts`, `core`, `domains`, `.agents`, `README.md`, `LICENSE`, the end-user documentation subset (`docs/how-to`, `docs/explanation`, and `docs/enduser-docs-index.json`), plus `packages/convention/contracts/convention.rules.v1.json`, which installed doctor needs to interpret per-rule cutoffs without duplicating native rule data, and `packages/seat-binding/contracts/seat-binding.tier-ladder.v1.json`, the tier names the runner config loader accepts, read from the same file the Seat Binding crate embeds | yes | — |
| 4 | CLI entry points | The commands exposed once installed | `fgos` → runs `bin/fgos.mjs` (deleted after 352bc104c0) (the `fgos-runner` entry was retired on 2026-12-15 with the Work runner loop) | yes | — |
| 4b | Claude Code plugin skill set | `plugins/fgOS/skills/` — the Claude Code plugin's own skill bundle, distributed via the Claude Code plugin marketplace mechanism (a separate distribution channel from the npm-installed `fgos` CLI above). Ships two layers: hand-authored CLI-wrapper skills (`cook`, `discover`, `pick`, `submit`, ...) and mirrored `fgos-*` dev-skills plus `_shared/` for plugin-only consumers. Dev-skills are authored in `core/skills/` or `domains/*/skills/`; run `npm run build:skills` in the fgOS source repo to assemble `.agents/skills/`, generate `.claude/skills/` thin wrappers and references, and mirror dev-skills/shared fragments into the plugin. Plugin mirrors stay byte-identical to `.agents/skills/`, while Claude `SKILL.md` files are thin redirects with byte-identical frontmatter (`test/skills/fgos-mirror.test.mjs`). Assembled Markdown carries a generated-from source header. Do not hand-edit `.agents`, generated `.claude` files, or plugin mirrors; hand-authored CLI-wrapper skills remain sources. `test/skills/fgos-mirror.test.mjs` fails on a missing or stale plugin mirror | mirrored dev-skills + shared fragments + hand-authored CLI-wrapper skills | yes (the mirrors let plugin-only consumers dispatch dev-skills without a source checkout) | — |
| 5 | Dev checkout shell helper | An opt-in file, sourced from a contributor's own shell profile, exposing the same two CLI entry points from inside a checkout of the source repository — no install, no package fetch | one file, both commands | no (contributor's own choice) | not sourced automatically anywhere |
| 5b | Global config file | `~/.fgos/config.yaml` (legacy `~/.fgos/config.json` until `fgos config migrate --global --convert --machine-checked`) — holds only what this machine changes from the release standard; project over global over standard, resolved by the Config component (`docs/platform/config/spec.md` section 3), read through `src/config/facade.mjs` (deleted after b9912669cd); `fgos init` (the config door's create-only step, `apps/fgos/src/wiring/init.rs`) creates a header-only file when none exists and never writes defaults into it. Account pools and the gateway token live in `~/.fgos/private/` (rows of that spec), not here | one file, home-dir-relative | no (optional; a missing file is not an error, the standard applies) | not created by anything except `fgos init` |
| 5c | Machine backend registry file | `~/.fgos/confinement-backends.json` (overridable via `FGOS_CONFINEMENT_BACKEND_REGISTRY_PATH`) — machine-local backend registry declaring confinement backends (e.g. `bwrap`, container) available on the host (`confinement-backend-registry.v1`); managed by `fgos doctor --fix` (not project-over-global merge), trust store for security isolation drivers | one file, machine-local path | no (optional; bootstrap creates default bwrap backend on demand) | `~/.fgos/confinement-backends.json` |
| 5d | Provider-capacity runtime state | `~/.fgos/runtime/provider-capacity/state.json` — machine-local selected-account lease/quarantine state for provider-capacity rotation. Intentionally host-global only (never project-overridden) so multiple projects sharing provider accounts coordinate concurrency and rate limits safely without starvation. It is never packaged, never committed, and never repaired by `doctor`; `fgos dispatch inspect --provider-capacity` and the `provider-capacity-state` doctor check report it, while manual clear goes through `fgos dispatch reconcile provider-capacity clear-quarantine ...`. An account locked for a dead login is also unlocked by one real call when a dispatch would otherwise find no usable account (the lazy-probe unlock rule, now in `docs/platform/runner/subcomponents/h-02842f76ffd2/spec.md#data-dictionary`). Its locks are holder-lock kernel locks under the machine lock root (row 5g): `provider-state` guards this file, and `provider-account/<provider>/<account>` guards one account while a renewal or unlock probe runs through it, held until that call and every process it started have exited. The same directory holds `account-locks/<provider>/<account>/`: copies of a login renewed elsewhere and waiting to be applied, a scratch home while a renewal runs, and the renewal failure cooldown; it is created only when a renewal or write-back runs and holds no credential outside those copies. | one runtime directory, home-dir-relative | no (created only when a provider account lease/quarantine/write occurs) | absent/inactive |
| 5e | Confinement attestation store state | `~/.local/state/fgos/attestations/` (or `$XDG_STATE_HOME/fgos/attestations`, overridable via `FGOS_CONFINEMENT_ATTESTATION_STORE_PATH`) — host-global security attestation records. Intentionally host-global only (outside all agent write grants) so confined agents can never tamper with their own audit trails, preserving immutable attestation integrity across projects. | one directory, machine-local path | no (created on first confined dispatch attestation) | absent/inactive |
| 5f | Workspace customization folder | `fgos/` at the project root: tracked in the project's own git, written once as a skeleton at onboarding and never edited by fgOS afterwards. Holds the customer's own agent definitions (`fgos/agents/<name>.yaml`), which win over a definition of the same name in the installed set (RUL13 (customer customization lives in one tracked workspace folder)). Read by `--seats @name` (runner decision 0057); the `fgctl init` skeleton is not built yet | directory | no | absent — the installed set alone applies |
| 5g | Lock directories | `<lockRoot>` = `<stateRoot>/locks` (machine-scope lock files: `full-suite`, `provider-account/<provider>/<account>`, `provider-state`, `install`) and `<fgosDir>/locks` (repo-scope lock files: `gateway`, `runner`, `sessions`, `reconcile`, `main-checkout`, `worktree-admin`, `merge-slot--<encodeURIComponent(ref)>` per target ref, `state.hot` and `state.reclaim.lock`, `porting-events.hot` and `porting-events.reclaim.lock` (the state store's hot mutex: the `.hot` record is not a kernel lock file, only the `.reclaim.lock` file is), `activation`, `observe`, and `dispatch-cwd--<dev>-<ino>` keyed by the dispatch directory's identity after realpath; the run locks live in their run: `<workflowRunDir>/locks/advance.lock`, `<runDir>/locks/recovery.lock`), both created by `fgos init` (its lock-directories step, `apps/fgos/src/wiring/init.rs`) (the machine root with mode 0700); `stateRoot` is the single resolution of `docs/platform/holder-lock/spec.md` §11 (`FGOS_STATE_ROOT` pinned by the host, else `FGOS_STATE_HOME`, `XDG_STATE_HOME/fgos`, `HOME/.local/state/fgos`). There is no lock config key: the wait for the processes of a dead previous holder to exit after they are terminated is fixed at 2000 ms. Lock files are never packaged, committed or repaired; `lock-kernel-semantics`, `lock-borrow-vectors` and `lock-holders` report them (row 7) | two directories | no (created by `fgos init`) | none |
| 5h | Terminal-control directory and the `terminal` config key | `<stateRoot>/terminal` (one subdirectory per driver; allocation records and their markers, a cache of what the port opened: deleting it never closes a pane because nobody closes a pane that has no record), created by the terminal allocation store itself, together with every directory under it, with mode 0700 on first use (no `terminal-dir` fix). One config key, `terminal`, whose shape and standard values are `core/config-schema/terminal.schema.yaml` and `core/config-standard/terminal.yaml`; `docs/platform/terminal-control/spec.md` §9 gives each number's source. Project over global over the standard. No new environment variable (`FGOS_HERDR_ANCHOR_PANE` stays, as the input of `attach`). | `<stateRoot>/terminal` present / absent; config key present / absent | yes (computed, not stored) | — |
| 6 | Config staleness | Whether a config file (project-local or global — same computation, tsk-1ri) already has every setting the current default schema defines | up to date / missing one or more default settings | yes (computed, not stored) | — |
| 7 | Doctor check | One named diagnostic `fgos doctor` reports on | not a fixed list — the registry `packages/distribution/contracts/doctor-registry.v1.json` (one entry per row in run order with its owner; Node keeps only the bodies of bridged rows, registered through `src/setup/registrations.mjs` (deleted after bebe5a70f5)'s `registerCheck`); the config-default registry is retired (the release standard under `core/config-standard/` holds every default, so a missing key is filled at read time and no check or fix writes a standard value). Today's registered checks: `outside-instruction-text`, `git-repository-config`, `git-operation-journal`, `git-incidents`, `identity-machine-key`, `identity-ssh-keygen`, `workflow-case-binding-sentinel`, `workflow-case-bindings`, `identity-project-id` (this repository carries one project id in the tracked file `.fgos/project.json`, asked through `fgos identity project --json`; absent only warns and there is no fix, because a fix on every machine would mint one id per clone: `fgos identity project --init` runs once on one machine, the file is committed and the others pull it; an unreadable or invalid file fails), `node-version-and-git`, `cli-version-visible` (tsk-2ej), `project-fgos-launcher` (a release install has one fgos launcher on PATH that runs each project's own activated fgos, see RUL17 (one fgos on PATH runs each project's own activated fgos)), `main-checkout-hook-wired`, `tool-registry-configured`, `root-drift`, `delivered-not-on-trunk` (tsk-1l9), `provider-capacity-state` (reports account lease/quarantine state and never auto-clears), `credential-copies-retained` (login copies still pending for a renewal after a day, and private homes held after repeated staging failures, counted by provider/account and age; read-only, a held home fails, copies waiting for a renewal only warn, and, when the machine-global provider inventory was read, copies of any age in a store directory the account's login store layout no longer reads fail, naming the directory for hand recovery (when the global config cannot be read or is refused by the validator the check fails, says the layout was not checked with the reason, lists copies at any age and promises nothing about a dispatch); interrupted stagings (pending/.tmp-*) are reported too once their writer is gone and they have sat for ten minutes, and the over-limit line names the store; kept homes under a registered backend's temp and private-home roots are scanned, which the orphan reaper check does not do, and one there counts as held at once because nothing retries it; an attempt's private home (marker v2) whose run directory has neither `envelope.json` nor `attempt-intent.json` fails too, naming the attempt and the hand recovery, because no finalize-home step will ever run for it; the check itself never deletes and never prints a value), `lock-kernel-semantics` (for the workspace lock directory and the machine lock root: the holder-lock driver's guarantee through the in-process door, then a two-process probe on that same mount, a description locked here and handed to a child must read held while the child lives and free once it died; prints driver, exclusion, borrow and holders levels, then the state root with its source and the fixed 2000 ms kill wait; kernel with a green probe passes, a missing directory warns until setup creates it, a guarantee of unsupported (a platform with no driver), a network filesystem none, an unresolved state root and an unreachable door fail by name; on Windows the probe runs over a lock-hold helper and the message shows lockfileex), `lock-borrow-vectors` (runs the host's lock-borrow-vectors route: a lock description borrowed by a git child must not leak to any background process git starts; any red vector or a red sibling check fails, unavailable fails, since activation refuses the same result and there is no run-time switch that disables borrowing; runs on Windows with its own pid-handle assertion), `lock-holders` (a read-only pointer: foreign lock holders, predecessor domains still running and hot records that need a person cost about a second to read, so the row passes and names `fgos lock-status`, which reports them as `problems`), `claude-plugin-marketplace` (report only, warns when the plugin is missing; `fgos wire-agents` installs it, RUL111 (fgOS changes a person's own agent config only through the opt-in `fgos wire-agents`)), `invocation-git-write-grants` (warns when an invocation or executor still grants a git add or git commit tool; the runner commits, workers only edit files; read-only, never rewrites user config), `worker-slots-ceiling-usable` (tsk-1oz; `workerSlots.ceiling` is a positive integer, the worker seats per machine; null or a non-positive value fails), `gateway-token-configured` (tsk-4r1), `agent-claims-resolve` (tsk-2t9c; a project's own task-specs only), `agent-type-names-unique` (tsk-397-12; names unique within each tier a project supplies of fgos/agents, domains/*/agents, core/agents, a higher tier replaces a lower one whole, the fgos/agents files checked for shape), `domain-registry-compiled` (every compiled.json file under a project's own domains — the release's own are judged by `npm test`, and the row skips the release source directory — the precompiled form of the registry and workflow YAML the Work lifecycle reads, regenerated by the build:domains npm script; the check reports a missing, unreadable or stale file and domain YAML that cannot be parsed, and a drift test keeps it equal to the YAML), `dispatch-decide-hook-wired` (tsk-60f; also requires the AskUserQuestion decision-question hook and the Bash main-checkout delete guard; each `*-hook-wired` row probes every guard kind through the project shim, so an activated release that does not know a rendered kind fails the row), `codex-hook-wired`, `agy-hook-wired`, `omp-hook-wired`, `pi-hook-wired`, `agent-hooks-not-duplicated` (no hook registration of the project's Claude Code and Codex hook files repeats under one event with the same matcher; an extra copy of an fgOS hook fails and its fix removes it, keeping one, after copying the file beside it; another tool's duplicates only warn and are never edited), `workflow-capabilities-configured` (no core/domain Workflow unit names a tool ability, a capability a kind: tool executor lists in for, whose tool is not present; any other capability is a label whose seats bind through the role, persona and tier tables, and passes), `capability-serves-valid` (I19: every runner.capabilities entry's serves attribute set is well-formed, no two entries declare the identical set, and the review slot is present), `agy-permissions-configured` (tsk-1xm; report only, warns when agy is on PATH without the settings, RUL111 (fgOS changes a person's own agent config only through the opt-in `fgos wire-agents`)), `agy-sub-homes-configured`, `bwrap-available`, `curl-available` (curl runs, because fgctl init downloads a release through it; a missing curl is a warning that only blocks the download paths, never a failure, see RUL15 (fgctl init downloads a checksum-verified release when no source is given)), `compile-cache-tool` (the opt-in local compile cache of `fgos coding test run`: when the global-only `verify.compileCache` is `sccache`, sccache resolves on PATH and prints its version; report only, a missing one warns and never fails, since the run builds without the cache and says why), `operation-prompt-templates-valid` (I04: every operation prompt template of the project tier, `.fgos/prompt-templates`, validates against bounded variables and schema; the release's domain and core templates are judged by `npm test`), `terminal-control` (the terminal-control driver answers through the internal route: driver, declared capabilities and the herdr server incarnation are printed; a missing herdr only warns, a missing layout.geometry capability is information, and a bad FGOS_HERDR_ANCHOR_PANE fails; also validates the terminal section after the merge and prints each value with its source, refusing invalid grace, retention, policy or limits), `terminal-allocations` (a read-only pointer: the count of slots past terminal.allocationGraceMs that never launched and retained panes past their time, from the route's reconcile-scan; `fgos dispatch inspect --terminal` lists each with its pane id; closes nothing), `trust-store-readable`, `non-claude-trust-stores-readable` (herdr-trust-supervisor R3: every executor or invocation declaring a codex-toml or agy/agy-json trustStore reads from a store that is actually readable, using the same reader the live dispatch will use), `confined-pane-accounts` (every confined herdr invocation that binds a private home has an account in the machine-global provider account inventory whose credential files exist, so its pane starts logged in; see RUL65b in the runner spec), `agent-cli-project-trusted` (the project root is trusted in every codex home and agy sub-HOME the configured executors run under, so a headless dispatch does not stop at a "Trust this folder?" prompt until its timeout; reads only a yes/no for the one path, names the exact line a person must add, never edits the CLI's config; not applicable when the root is not a git repository or no codex/agy executor is configured), `seat-binding-dry-bind` (binds every seat of every Workflow unit through the runner's own pattern code, in a fixed headless session with no lease, and fails on a policy refusal such as a missing tier cell or an independence rule the pool cannot meet; no pool, account state, tier caps and shared families are information), `blind-steps-use-proven-pools` (for every Workflow unit declared blind, walks each role's candidates through bind() without dispatching anything and fails when the capability prefer pool can bind an executor whose provider family, transport and confinement backend are not in the table of canary-proven pairs kept in the check's own module; read-only, no model call; not applicable when no unit is blind), `executor-confinement` (dispatch visibility V0 group D: the transport an interactive dispatch needs, a readable folder-trust store so a fresh worktree can be pre-trusted instead of stopping at a dialog, and a second reading of the rule that an executor may only declare bypass permission mode alongside full confinement), `herdr-executor-kinds` (R3: every executor dispatched through a herdr pane names an agent kind herdr can actually start, and none depends on an integration hook herdr reports as outdated -- an installed-but-stale hook is believed by herdr and may report the wrong agent state, while a missing one only degrades detection), `executor-profile-warnings` (executor-policy-dispatch-seams: legacy executor/capability entries hardcoding policy-shaped flags, policy-overrides-as-identity, or account-pool-shaped env, each named with its documented migration target -- informational only, never a hard failure), `active-release-matches-checkout` (read-only Node payload contents against doctor dir working tree, not HEAD or Rust binary freshness; reports changed/missing/extra source files while excluding staged dependencies, skips outside source checkouts and main-owned activation in linked worktrees; use fgos:dev for working-tree code or restage/activate for plain fgos), `rust-host-binary-present` (the host binary and every domain pack binary `entries.packs` names), `rust-host-target-supported`, `legacy-node-payload-present`, `confinement-policies-declared`, `confinement-backend-registry-readable`, `confinement-bwrap-platform`, `confinement-probe-freshness`, `confinement-blind-read` (a blind unit can be enforced: the registered bwrap backend hides peer run state, homes and processes from a worker; reports pass, fail, or backend-unsupported, in which case every blind unit is refused), `confinement-strict-readiness`, `confinement-orphaned-resources-reaped` (M8: no confinement temp resource is left behind by a dead owning process, and no confinement temp root is readable beyond its owner; a home kept for a still-open pane is not orphaned; the fix tightens the root to 0700 and reaps), `confinement-herdr-maturity`, `runner-coordination-orgPolicy-shape`, `observe-dir-writable`, `observe-host-resolvable`, `writer-identity-resolvable` (the writer identity resolves through the Rust host for both the running host and the workspace activation a plain git commit hook uses; each binary is asked directly, so an older activated release shows as a version mismatch), `identity-machine-id` (this machine has an id minted by the Identity component, asked through `fgos identity machine --json`; absent only warns, `fgos doctor --fix` mints it once and never replaces it; an unreadable or invalid file fails), `executor-family-unique` (two agent executors of one provider family fail, naming both), `executor-skills-installed` (every skill an agent executor declares in its supports.skills has a SKILL.md in its runtime's skill directory of the main checkout, chosen by each invocation's CLI (claude: .claude/skills, codex: .agents/skills, omp: .omp/skills, pi: .pi/skills, grok: .grok/skills), every invocation of an executor must have the skill; a missing one fails naming the path and the remedy; a CLI with no known skill directory is reported as not checked), `model-policy-pools` (a tier cell entry model@pool whose pool runner.llmAccounts does not declare warns; not evaluated when no cell names a pool), `llm-accounts-shape` (every problem the runner.llmAccounts reader finds fails: an inventory in the project config, a pool name with an at-sign or another spelling of a family, an account without a credentialStore directory), `llm-accounts-vs-legacy` (when runner.llmAccounts is declared, accounts or login directories that differ from runner.providers, which the lease still reads, warn), `tier-fallback` (a family `runner.tierFallback` lists for a tier that has no `modelPolicies` cell at that tier, or no agent executor, warns: the walk skips it; never fails), `runner-patterns-config` (validates presence, valid checkers, and cumulative checkersByRigor for runner patterns), `runner-generated-paths` (validates runner.generatedPaths source-to-render-target mappings), `run-supervisor-route`, `runtime-socket-dir`, `run-attempts-stuck`, `run-supervisor-config`, `event-store-open-root`, `event-store-machine-id`, `event-store-incidents`, `event-store-legacy-layout` (four rows, one Event Store snapshot per doctor run: open root, machine id, tracked legacy files, and `event-store-incidents`, a read-only pointer that counts unsealed backlog, orphan branch streams, integrity problems and unpublished events and names `fgos events status` (integrity problems fail it, the rest warns); the fetch mappings, unsafe publication refspecs and pinned remote URL are judged by `git-repository-config`, the addon's Event Store exports and the Git floor by `git-component-compatible`), the config rows `config-parse`, `config-schema`, `config-unknown-key`, `config-key-in-wrong-file`, `config-redundant-value`, `config-legacy-shadowed`, `config-format-legacy-json`, `config-global-permissions`, `config-secret-outside-private`, `config-capability-taste-moved`, `config-doc-drift`, `config-comment-missing-doc`, `config-comment-missing-why`, `config-comment-migrated-why`, `config-migrate-backup-stale` (judged in process from the config crate's `doctor-rows.v1.json` by `apps/fgos/src/wiring/doctor/config.rs`; one engine shared with `fgos config check`), `identity-shared-directory` (the shared directory of other machines' sessions read from its cache: passes with the counts, warns on dropped or re-keyed entries), `identity-claims-presence` (read-only pointer: this machine holds claims but runs neither the mailbox-sync nor the watcher-tick timer, the two that publish its presence; warns, never fails, no fix), `mailbox-hook` (a pointer: whether the project opted in to the mailbox rows and, when it did, the record verdict of `fgos mailbox status`; an unreadable or untrusted record fails it), `mailbox-claude-accept` (Claude Code's cross-session input setting, report only, RUL111 (fgOS changes a person's own agent config only through the opt-in `fgos wire-agents`)) `account-probe-timer` (the OS timer that runs `dispatch probe-account --all --record --leg direct`; off while `dispatch.probeAccount.intervalSec` is 0; it has a fix), `scheduler-timer` (the OS timer that runs `fgos watcher tick --dir <project>` every `watcher.activeIntervalSec`; off while `watcher.enabled` is false; its unit carries PATH, HOME and, on Linux, XDG_RUNTIME_DIR, and `KillMode=process` on systemd or `AbandonProcessGroup` on launchd so a head the tick starts outlives the run; the PATH folders of node, herdr and the agent CLIs and the `HERDR_*` variables are taken from the environment that first installed the unit and kept as installed, whichever caller later reads or rewrites it, so after node moves (an nvm upgrade) remove the timer (the `fgos uninstall` timer step) and run `fgos doctor --fix`, which reinstalls it with the current environment; on a platform with no timer scheduler it only warns; it has a fix) and `mailbox-sync-timer` (the OS timer that runs the mailbox sync child; it has a fix), `stranded-timer-units` (an fgOS-marked timer unit whose project directory or binary no longer exists keeps waking a project nobody can turn off; warns naming each, never fails; its fix removes exactly those units, reports only real removals and names failures, and never touches a unit without the fgOS marker), `omp-natives-present` (omp's native addon for its installed version is where omp resolves it; fails only when an executor runs omp; no fix), `semantic-search-model` (the embedding model semantic search uses is complete in the machine model folder `<machineReleaseStore>/models/`; missing or corrupt files warn and are listed, never fail; it has a fix) and `semantic-search-index` (one read-only pointer to `fgos search-space status` for every search space: warns with the number of spaces whose index exists and is not ready, passes with no index yet, never fails; section 6). The registry is open, but this list is not a snapshot — it names every registered check, and a module adding one updates this row in the same change | yes | — |
| 7b | Doctor fix | One named repair `fgos doctor --fix` can run before re-reporting checks | not a fixed list — the same registry file (fixes in run order, each with the rows it repairs; bridged bodies through `registerFix`), independent of the row list (per tsk-2cs). Today's registered fixes: `git-driver-directories`, `git-wal-dir`, `workflow-case-bindings` (only the bindings-directory sentinel; a binding record is settled by the owning case's own hold), `identity-machine-key`, `credential-copies-retained` (re-checks private homes held after repeated staging failures, and any kept home under a registered backend's own root, which nothing else retries, under the account lock, and removes one only when its login is shown applied or obsolete; also removes an interrupted staging (pending/.tmp-*) only after claiming it by rename, when its writer is gone and it is empty, identical to a copy already kept, or shown no newer than the source login under the account lock; never removes on age), `bin-discovery-cache` (tsk-2qc-1), `gateway-token-configured` (tsk-4r1), `confinement-backend-registry-readable`, `confinement-orphaned-resources-reaped` (M8), `lock-dirs` (creates the workspace lock directory and the machine lock root with mode 0700 when missing, and tightens an existing one to 0700, since the first lock taken before setup may have created it with the umask's mode), `project-fgos-launcher`, `dispatch-decide-hook-wired`, `codex-hook-wired`, `agy-hook-wired`, `omp-hook-wired`, `pi-hook-wired`, `agent-hooks-not-duplicated` (removes only fgOS's own extra hook copies, never another tool's), `runtime-socket-dir`, `event-store-lock-dirs` (the Event Store locks directory, mode 0700; the machine id is minted by `identity-machine-id` and the fetch mappings by `git-publication-refspecs`). The config fixes `config-chmod`, `config-copy-to-destination`, `config-move-capability-taste`, `config-move-under-private`, `config-refresh-docs` and `config-remove-redundant` (from the config crate's `doctor-rows.v1.json`) and the timer fixes `scheduler-timer` and `stranded-timer-units` are registered too, as is `semantic-search-model-fetch` (downloads the semantic-search embedding model, about 130 MB, once per machine from `semanticSearch.modelSource`; repairs `semantic-search-model`); no fix writes a person's own agent config (RUL111 (fgOS changes a person's own agent config only through the opt-in `fgos wire-agents`)). No registered fix repairs an incident (RUL109 (doctor answers readiness only; incidents and repo rules live elsewhere)). Same rule as #7: the registry is open, but this list names every registered fix and a module adding one updates this row in the same change | yes | — |
| 7d | Doctor check `runtime-socket-dir` | The run supervisor's runtime socket directory (`$XDG_RUNTIME_DIR/fgos`, else `/tmp/fgos-<uid>`): exists, mode 0700, owned by the user, short enough for a unix socket path. The fix creates it | passed / failed (missing, wrong owner or mode, too long) | yes (computed) | created by the fix |
| 7e | Doctor check `run-attempts-stuck` | A read-only pointer: attempts with no `closed.json` whose attempt lock is free (a running attempt holds it), with an attempt whose release was removed named with what to restore. Nothing is adopted or written here: the next `fgos run` adopts open attempts through the adopt door (`sweepAttempts`, which also removes attempt sockets no supervisor holds), and `fgos dispatch recover` is the manual door | warning with the count; never fails | yes (computed) | — |
| 7f | Doctor check `run-supervisor-route` | The active host binary answers `--protocol 1 --probe` with `result: ok` for each of `fgos internal supervise`, `gate`, `adopt`, `attempt-step`; the `supervise` answer also names the process-containment driver this machine would pick for an attempt (`bwrap-pidns`, `linux-pgroup`, `windows-job`, `macos-tree`), its level and the named escapes (`docs/platform/run-supervisor/spec.md` §14, `docs/platform/process/spec.md` §10) | failed naming the route or the protocol mismatch, or a driver `unsupported`; warning for `best-effort` on Linux (no user namespace), information on macOS; passed with `kernel` | yes (computed) | — |
| 7g | Doctor check `run-supervisor-config` | The config keys `dispatch.gateKillGraceMs` (the SIGTERM to SIGKILL grace of the launch gate, standard value 10000) and `dispatch.cancelWaitMs` (how long a controller stopped by Ctrl-C or SIGTERM waits for its attempts' receipts, standard value 15000), read once through the config door (project over global over standard): value and source (`project`, `global`, `standard`) of each; setup does not write the keys into the global config until every workspace runs a release that knows them | passed with both values; failed when the config door refuses a value (not an integer or below 1000) or the cancel wait is shorter than the grace | yes (computed) | 10000 / 15000 |
| 8 | Output rendering mode | How `fgos doctor` presents its result | enveloped JSON (every other verb's shape, unchanged) / colored plain text (`--pretty`) | yes | enveloped JSON |

#### Behaviors & Operations

##### Install

- **Blocked when:** the installer's machine cannot reach GitHub over the
  network, or does not have Node.js 18+ available.
- **What changes:** the installer's package manager (npm, pnpm, or yarn)
  resolves the forgent GitHub repository, packages it according to the
  distribution file allowlist, and installs the CLI entry point `fgos`
  into the caller's chosen install location (global or
  project-local, per the installer's own install flags), immediately
  executable. The install resolves against whatever ref the installer's own
  command names: a tagged release commit when the command names a tag
  (`README.md`'s recommended path,
  `docs/knowledge/how-to-cut-a-fgos-release-tag/cut-a-fgos-release-tag.md`),
  or the source repository's default branch when it doesn't (the
  bleeding-edge path README also documents) — preparing release metadata is
  scripted by `npm run release:prepare -- <tag>`, but tag-cutting itself stays
  a manual, repo-owner-judgment act (per tsk-jtb). Pushing a `v*` tag then
  triggers the release workflow that builds assets, verifies the external
  consumer path, and publishes the GitHub Release. The
  install runs
  no lifecycle script of its own — there is nothing for a package manager's
  build-script policy (e.g. pnpm's `allowBuilds`) to approve or block, so the
  install succeeds the same way regardless of which of the three package
  managers runs it (per str88-fgos-pnpm-lifecycle).
- **Side effects:** none beyond the local install; no registry account is
  created or touched, and nothing is published to the public npm registry.
- **Afterwards:** the installer has a working `fgos` command. The content
  they received is limited to the distribution file allowlist — the source
  repository's own internal data (its live event log, its own dogfood
  runner configuration, its test suite) is never part of what they receive.
  The installer also receives the end-user documentation subset (how-to
  guides, design-rationale docs, and the read-by-tag index) — every link the
  README's Documentation section points to resolves to a file that is
  actually present in what they installed; contributor/maintainer-only docs
  (decision records, area specs, the product backlog, platform foundations)
  are not part of the install and are not linked from that section — a
  reader who wants those clones the source repository instead.

##### Dev checkout shell helpers

- **Blocked when:** the current location is not inside any git repository —
  sourcing the helper file still succeeds (it only defines functions), but
  calling `fgos` then fails immediately with a clear error
  and a non-zero exit, before anything is invoked.
- **What changes:** once sourced, `fgos` becomes available
  as an ordinary shell command. It resolves the checkout's own root the
  moment it is called — using the current location, not where the file was
  sourced from — then runs that checkout's `fgos` entry point
  with whatever arguments were passed.
- **Side effects:** none — nothing is installed, no file outside the current
  shell session is touched, and no other install mechanism (npm or
  otherwise) is affected.
- **Afterwards:** a contributor working anywhere inside a checkout of this
  repository — the main checkout or a linked git worktree of it — has both
  commands available without a separate install, and without needing to
  remember or type the checkout's own path. Sourcing the file is always the
  contributor's own explicit action; nothing in this repository sources it
  for them.

#### Actors & Access

| Capability | Developer installing fgos elsewhere | forgent maintainer / contributor |
|---|---|---|
| Run the install command | ✓ | ✓ |
| Receive the distribution file allowlist content | ✓ | — (stays in the source repo) |
| Receive the source repo's own internal data (event log, dogfood runner config, tests) | never | n/a — never leaves the source repo |
| Source the dev checkout shell helper file | n/a (nothing to source outside a checkout) | ✓ (opt-in, from their own shell profile) |
| Run `fgos doctor` (read-only diagnostic) | ✓ | ✓ |

#### Business Rules

- **RUL1 (distributed package never includes the source repo's own runtime data).** The distributed package never includes the source repository's own
  runtime data directory or its own dogfood runner configuration — install
  content is always limited to the distribution file allowlist.
- **RUL2 (distribution is a GitHub install, not an npm registry publish).** Distribution happens by installing directly from the GitHub
  repository, not by publishing to the public npm registry — no package
  rename and no registry publish credentials are involved.
- **RUL3 (install never changes init/doctrine/marker-detection behavior).** Installing fgos does not change init/doctrine/marker-detection
  behavior in any way — that behavior belongs entirely to the coexistence
  area and is unchanged by installation.
- **RUL4 (every README Documentation link resolves to a shipped file).** Every link in the README's Documentation section resolves to a
  file that is actually present in the distribution file allowlist — a link
  to content that isn't shipped is a defect, not an acceptable pointer to
  "clone the repo for more" (per str77-79-doc-gap-fixes / ea8b9a8d).
  Contributor/maintainer-only documentation (decision records, area specs,
  the product backlog, platform foundations) is intentionally excluded from
  both the allowlist and that section — it is out of scope for an installed
  end user, not an oversight.
- **RUL5 (dev checkout shell helper is never sourced automatically).** The dev checkout shell helper file is never sourced automatically
  by any install step or other mechanism in this repository — a contributor
  adding it to their own shell profile is always their own explicit,
  separate action.
- **RUL6 (install never runs a lifecycle script).** Installing (from any of npm, pnpm, or yarn) never runs a lifecycle
  script of its own — the contributor hooks setup is always a separate,
  manually-invoked command, never an automatic `prepare`/`postinstall` step
  (per str88-fgos-pnpm-lifecycle). This is what lets every package
  manager's own build-script approval policy stay out of the way entirely,
  rather than needing to be satisfied.
- **RUL7 (setup/doctor cover both bash and zsh).** (Retired with `fgos setup` (12f8a187a), 2026-11-16: doctor reads both shells' rc files through `rc_lines.rs`; nothing writes them.) `fgos setup` and `fgos doctor` both cover bash and zsh — neither
  shell is treated as a lesser case.
- **RUL8 (setup's config update never overwrites a customized setting).** (Retired with `fgos setup` (12f8a187a), 2026-11-16; the fill-missing-only merge belongs to the config door.) `fgos setup`'s config update never overwrites a setting the
  caller already customized, at any nesting depth; array-valued settings
  are never partially merged, only added wholesale when entirely missing.
- **RUL9 (doctor's default path never writes anything).** `fgos doctor`'s default (no `--fix`) path never writes
  anything, under any circumstance, including when a check would
  otherwise need to create a file to check it — a missing config file is
  reported as missing, never created as a side effect of checking.
  `--fix` is the deliberate exception: it runs every registered fix
  (Data Dictionary #7b) before re-reporting checks — reversed from the
  original no-exceptions wording per `tsk-2qz`, which reverses this
  rule and RUL11 (doctor --fix exists and is real, runs every registered fix) together (`docs/history/doctor-fix-gate-bypass/
  CONTEXT.md`).
- **RUL10 (setup never asks for confirmation, acts then reports).** (Retired with `fgos setup` (12f8a187a), 2026-11-16.) `fgos setup` never asks for confirmation before writing to a
  shell profile or the config file — it acts and then reports exactly what
  it changed. Every other verb, and both of these two without
  `--pretty`, still produce the same enveloped-JSON result shape as before
  this feature — `--pretty` only changes how that same result is displayed,
  never what it contains.
- **RUL11 (doctor --fix exists and is real, runs every registered fix).** `fgos doctor --fix` exists and is real: it runs every fix
  registered via `registerFix` (Data Dictionary #7b) against the current
  cwd before re-reporting checks, then returns the same checks shape as
  the no-flag path plus a `fixed` array. The fix list is a registry, not
  a fixed set — a module can register a new one the same way a check is
  registered, independent of it (per tsk-2cs). This
  supersedes the original v1 "does not exist yet, Deferred Idea" wording
  — `tsk-2qz` reverses that decision deliberately, per
  `docs/platform/packaging-distribution/history/distribution-vision.md#3-đối-chiếu-với-quyết-định-đã-chốt-distributionmd` §3's trụ cột 3.
- **RUL12 (setup also runs every registered fix, unconditionally).** (Retired with `fgos setup` (12f8a187a), 2026-11-16.) Legacy `fgos setup` also runs every registered fix (the same
  `runFixes()` `doctor --fix` calls per RUL11 (doctor --fix exists and is real, runs every registered fix)), unconditionally and with no
  confirmation — consistent with RUL10 (setup never asks for confirmation, acts then reports)'s own act-then-report contract for
  this deprecated compatibility verb, not an exception to it. `setup`'s result gains a `fixed` array,
  the same per-entry `{id, changed, message}` shape RUL11 (doctor --fix exists and is real, runs every registered fix) already describes
  for `doctor --fix`'s own (per `tsk-5hi`,
  `docs/history/setup-runs-registered-fixes/CONTEXT.md`).

- **RUL109 (doctor answers readiness only; incidents and repo rules live elsewhere; 2026-11-09).** `fgos doctor` answers one question: can fgOS run correctly on this machine and in this project (install and activation, platform capabilities, config validity, agent CLI wiring, identity keys, the routes the host must answer)? `--fix` repairs readiness only (directories, modes, hooks, the launcher, keys, refspecs, config hygiene, the Workflow bindings sentinel). A live incident (open Git operations, stuck run attempts, foreign lock holders, Event Store backlog, terminal slots, a mailbox record) is read and repaired through its component's own verb, which already runs on the component's normal path; doctor keeps at most one read-only pointer row per component, "N open, run `<verb>`". A pointer row passes with a `warning:` message, never repairs and has no fix; it reads facts a readiness row already read in the same run or costs at most 250 ms, and all pointers together at most one second, otherwise it prints "run `<verb>`" without the count (measured on fg-server2: `mailbox-hook` is the one row over this bound, about 0.6 to 0.9 s, because it asks `fgos mailbox status` and its verdict can fail the row; the Mailbox lane owns reading it more cheaply). Two judgments keep failing because the component's verb cannot leave them to a later look: an unreadable or untrusted mailbox record (`mailbox-hook`), and Event Store integrity problems, skipped peer mirrors and their sync warnings (`event-store-incidents`). A rule about the fgOS repository's own files is never a doctor row: it is a test run by `npm test` and CI, a pre-commit check or the release check (the table in `contracts/setup-doctor-registry.md` section 3 names each owner). In a repository with no fgOS setup, doctor writes nothing (no `.fgos`) and starts no lifecycle child; the rows of the layers still written in Node run in one bounded Node rows bridge until their step moves them. `fgos doctor --strict` therefore stops failing on incidents; readiness rows keep failing it.

- **RUL13 (customer customization lives in one tracked workspace folder; fgOS reads it first and never writes it; specified 2026-10-07; the lookup, the same-tier rule and the doctor check are built (runner decision 0057), the `fgctl init` skeleton and README are not).** A customer project that wants its own agent definitions (persona, role, decision boundary) puts them in `fgos/agents/<name>.yaml` at its project root. It is not `.fgos/`: that folder is runner state, ignored by git (`/.fgos/*`), every merge that stages a change under it is refused (`fgos-write-rejected`), and a fresh worktree has it stripped (ADR0020 (the runner strips .fgos/ from every fresh worktree)). It is not `.agents/` either: that is generated skill output which `fgos setup` (retired in 12f8a187a) and `npm run build:skills` rewrite. The first scope is `agents/` only; `workflows/`, `task-specs/` and `skills/` follow the same layout when a customer needs them, not before.
  - Lookup, by name, first match wins: the workspace folder, then a domain or extension (`domains/<name>/agents/`), then the installed `core/agents`. A higher tier replaces the whole file of a lower one; fields are never merged. Two definitions of one name in the same tier are an error that `fgos doctor` reports, never a silent pick. This replaces the earlier rule that a name is unique across `core/agents` and every domain: a name is unique within a tier and a higher tier shadows a lower one.
  - fgOS creates the folder and a README once, at onboarding (`fgctl init`), and never edits it afterwards; an fgOS upgrade never touches it. The installed tier is located through the release manifest, never through the working directory or PATH.
  - Built: `src/runner/agent-definitions.mjs` (deleted after b9912669cd) is the one lookup (workspace, then `domains/*/agents/`, then `core/agents/`; a project without its own `domains/` or `core/agents/` folder reads the running package's). `fgos workflow start --seats "@name|..."` uses it and pins the text at start. The doctor check `agent-type-names-unique` now means unique within each tier, covers `fgos/agents`, and reports which definition each customization replaces. The unit-level and capability-level `persona:` names still read `core/agents` of the working project at dispatch.
  - A doctor check registers with the feature and reports each customization, which installed definition it shadows, whether it has the shape the loader needs, and a shadowed core name or an override that no longer fits the installed set after an upgrade.
  - Not customizable here: executor, model and provider policy (the config files) and the platform laws. An extension is treated as a domain until an extension loader exists.
  - No component-boundary change: it extends the three-tier discovery convention coordination protocols already use (project, `domains/<name>/`, packaged `core/`) to agent definitions.

- **RUL14 (the lazy-probe unlock rule: moved).** The rule that unlocks an account locked for a dead login with one real call now lives with the provider-capacity rules in `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md#business-rules` (RUL74 (lazy-probe unlock: an account locked for a dead login unlocks itself after one real call that succeeds)), together with the refresh-ahead and write-back rules for a rotating login (RUL75 (a rotating provider login is renewed once at the source, in a copy fgOS holds, and a login renewed inside a private home is written back)). This document keeps only where the state lives (row 5d).
- **RUL15 (`fgctl init` needs no hand-downloaded tarball: it picks its release by a fixed precedence and downloads it checksum-verified; 2026-10-12).** The release `fgctl init` installs comes from the first of these that is set:
  1. `--from <path | URL>` on the command line;
  2. the `FGCTL_FROM=<path | URL>` environment variable (same meaning as the flag, for a non-release build: a `.tar.gz`, a release directory, or a URL);
  3. `FGCTL_VERSION=<tag>`, which downloads exactly that tag's asset (needed for a pre-release, which "latest" never selects);
  4. the release pinned by the project's committed `.fgos/distribution.json` (no network when that release is staged on the machine; otherwise see "The pin records the tag" below);
  5. otherwise the latest GitHub release, found by following `<repo>/releases/latest` to its tag.
  - An explicit source (1-3) beats a pin; the pin then only validates what was fetched (a different digest is refused as a pin mismatch, as for `--from` today). The inputs are read per invocation; nothing is remembered.
  - **The pin records the tag.** When `fgctl init` or `fgctl upgrade` installs from a download (latest or `FGCTL_VERSION`) and writes `.fgos/distribution.json`, it stores the resolved tag in `projectRuntime.releaseVersion` next to the digest (a URL source writes a digest-only pin with a null `releaseVersion`, never the build's own manifest version, which is not a download name; a local source writes no pin and records the release in the activation (`pinOverrideReason`), as the recovery override does, so a committed pin never turns dirty from a local build; `init` never rewrites an existing pin, while `upgrade` from a URL or download rewrites the pin to the upgraded release; `repair` rewrites it for the release it re-publishes and keeps the tag the pin, or failing that the active activation's pin snapshot, already names for that digest, so a repair never turns a tagged pin into a digest-only one). A pin with a tag whose digest is not staged on this machine (a teammate's fresh clone, or a quarantined release) makes a plain `fgctl init` download that tag, checksum-verified; the pin's digest must equal what was fetched, else `pin-mismatch` and nothing is activated. A tag written without the leading `v` (a hand-edited pin, for example `0.2.0`) is read as `v0.2.0`, the form releases are tagged in; if the download still fails, the error names the pinned tag and points to `FGCTL_VERSION` and `FGCTL_FROM` instead of surfacing a bare HTTP error. A digest-only pin (no tag) keeps the old behavior: it needs `--from`, `FGCTL_FROM` or `FGCTL_VERSION` on a machine that has not staged it.
  - **Recovery override.** `fgctl init --from <path> --override-pin <reason>` activates a release that differs from the pin when the pin cannot be activated on this machine (for example a digest-only pin naming a release that is not staged here or has no native addon, on a checkout that lost `.fgos/installation`, where `fgctl upgrade` cannot help because it needs an activation). The release must already be staged in the machine store (`fgctl stage --from <path>` stages one; the override itself never stages or downloads, so `FGCTL_VERSION` or a URL source is refused with `pin-override-needs-from`). Every check of a plain init still runs: the staged manifest's digest against the directory it sits in, preflight (artifact digest, file digests, native addon, host entry), the holder-lock gate and the Git admission (`git-addon-missing`). The override refuses with `pin-override-reason-empty`, `pin-override-without-pin` (nothing to override), `pin-override-unneeded` (the release is the pinned one) or `pin-override-unstaged` (not in `releases/`, which includes a quarantined release). It prints `pin overridden: ...` with both digests and the reason, records the reason as `pinOverrideReason` in `activation.json` (`pinSnapshot` still holds the pin), and never writes `.fgos/distribution.json`; the exact-digest policy and the pin stay as committed. A later `repair` writes an activation without the field; a later `upgrade` from a URL or download does too, while an `upgrade` from a local path records its own reason there (`upgrade from a local build: pin left unchanged`) and still leaves the pin, present or absent, untouched.
  - A download fetches `fgos-<tag>-<target>.tar.gz` and `SHA256SUMS` through the system `curl` with the same flags, timeouts, byte caps and `FGCTL_ASSET_BASE_URL` override as `install.sh`; every URL, and the URL a redirect ended at, must be `https://` or `file://`, or `http://` to a loopback host (127.0.0.0/8, `::1`, `localhost`), with no environment escape hatch; there is no HTTP/TLS library in `fgctl`. The target is detected the way the installers do (`FGCTL_TARGET` overrides; `x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc` are supported, see RUL16 (Windows is a native release target: same assets, an installer and launchers that need no POSIX shell)) and an unsupported target refuses before any request.
  - Verification is mandatory: the asset's own entry in `SHA256SUMS` (file name matched exactly) must equal the downloaded file's SHA-256, otherwise `fgctl init` / `fgctl upgrade` refuses and writes nothing (no staging, no pin, no activation). A URL source must have `SHA256SUMS` in the same directory; a local path is trusted as given. The download lives in a private scratch directory under `${TMPDIR:-/tmp}/fgos-work/` that is removed when the command returns, success or not.
  - The project must be inside a git repository, checked before any request is made (unchanged). `fgctl upgrade` resolves its candidate by `--from <path | URL>` > `FGCTL_FROM` > `FGCTL_VERSION` > the latest GitHub release (it ignores the current pin so a plain `fgctl upgrade` moves to the latest release). `fgctl stage` still takes only `--from <path>`; it does not download.
  - `curl` is an assumed tool (on Windows, the `curl.exe` that ships with Windows 10 and later): the `curl-available` doctor check reports it.
- **RUL16 (Windows is a native release target: same assets, an installer and launchers that need no POSIX shell; 2026-10-13).** fgOS runs from a plain PowerShell or `cmd.exe` session on Windows 10 and later, with no Git Bash and no WSL.
  - **Assets.** A release publishes, per target, `fgos-<tag>-<target>.tar.gz` and `fgctl-<tag>-<target>.tar.gz` for `x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc`, one `SHA256SUMS` covering every asset including the two installers (one entry per file; a name listed twice stops the release), and both installers (`install.sh`, and `install.ps1`, which lives at `scripts/install.ps1` in the repository because the root-file allowlist is closed and is published under the name `install.ps1`). `tar.gz` is the one archive format on every target: Windows 10 and later ship `tar.exe` and `curl.exe`, and the Rust extractor already reads it. The Windows `fgos` tree carries the host as `<release>/bin/fgos.exe` (and `<release>/bin/fgos`, the manifest's entry name) and declares `target: {os: windows, arch: x64}`. The Linux asset is built on `ubuntu-22.04`, and the build fails when a shipped binary needs a glibc symbol newer than `GLIBC_2.35` (`scripts/check-glibc-ceiling.sh`), so a binary never prints a loader error on the oldest supported distribution. A new platform is one row in `scripts/lib/release-targets.mjs`, one in the Rust `host_target` table, one in each installer and one release-workflow matrix entry; macOS is not published.
  - **`install.ps1`.** Same contract as `install.sh`: `FGCTL_VERSION`, `FGCTL_INSTALL_DIR` (default `%LOCALAPPDATA%\fgos\bin`), `FGCTL_ASSET_BASE_URL` (https or `file://`; http only to a loopback host), `FGCTL_TARGET`; the tarball's own `SHA256SUMS` entry must match or nothing is installed; a symlinked `fgctl.exe` is refused; every request is bounded by a timeout. It needs no administrator rights (an elevated session is refused unless `FGCTL_ALLOW_ROOT=1`, as `install.sh` refuses root), never changes `PATH`, and prints the commands that do. Like `install.sh`, with no `FGCTL_VERSION` it installs the latest NON-prerelease, so a pre-release needs `FGCTL_VERSION`.
  - **Workspace launchers.** `fgctl init` and `fgctl repair` write two launchers into `.fgos/installation/bin/`: `fgos` (`sh`; Linux, macOS, Git Bash) and `fgos.cmd` (PowerShell, `cmd.exe`; no `sh` involved), and remove the `fgos-runner` pair an older release wrote. Each reads `activation.json`, refuses with exit 3 unless `status` is `ready`, and runs the active release's entry. A directory on `PATH` holding them makes `fgos` resolve in PowerShell through `PATHEXT`. The post-activation tail (`init`, `doctor --fix`, `doctor`) runs the `.cmd` form on a Windows host. `fgctl verify` checks that the launchers its host needs (the `sh` one everywhere, the batch one too on Windows) exist and equal what this `fgctl` writes; a missing or edited one is reported with `run fgctl repair` and never quarantines the (intact) release. The `sh` launcher reads `activation.json` with shell builtins only: the first `"status"` and the first `"releasePath"` line win, reading stops once both are found, CRLF is accepted, an unreadable file refuses with exit 3, and every name it sets starts with `_fgos_`; `fgctl` replaces each launcher by rename, so a running `fgos` never sees a partial file.
  - **Proof.** Pushing a release tag builds both targets and runs a consumer proof on each. The publish job runs once the assets and suite jobs have finished, and its first steps read this run's jobs and refuse unless every job is `success`, the Windows legs `cross-os (windows-latest) cargo test` and `cross-os (windows-latest) npm test (k/6)`, the macOS leg `cross-os (macos-latest)` and the Windows assets job included (a skipped or unknown job refuses); the Linux and Windows assets and the Linux addon-digest comparison are mandatory. A release candidate (a tag with a pre-release suffix) and a release decide alike: a red Windows job refuses either one, and no asset is dropped. Until 2026-12-21 the Windows suite leg was advisory (owner decision 2026-12-17) and a release candidate shipped from the Linux assets when a Windows job failed. The addon-digest comparison runs once per target, so a Windows failure does not skip the Linux comparison. Publishing exists only in `release.yml`. The Windows proof (`scripts/ci-external-consumer.ps1`, under Windows PowerShell 5.1 and PowerShell 7) installs `fgctl` with `install.ps1`, runs `fgctl init` against a local release server, runs the activated `fgos` from PowerShell and from `cmd.exe`, and checks that a tampered download is refused by both the installer and `fgctl init`.
  - **Not covered.** Windows ARM64 and macOS have no asset. The machine release store stays at `%USERPROFILE%\.local\state\fgos` (`FGOS_STATE_HOME` moves it); relocating it to `%LOCALAPPDATA%` is a separate decision.
  - **The macOS and Windows legs are required (macOS bound 2026-12-20, Windows bound 2026-12-21; both advisory since 2026-12-08).** `.github/workflows/ci.yml` runs `cross-os-macos`, and for Windows `cross-os-windows-cargo` and `cross-os-windows-npm` (a matrix of 6 shards, `npm test -- --shard=k/6`), which run the Rust workspace tests and the Node suite on those systems. No leg has `continue-on-error`: a red leg fails the run, and `release.yml` counts every job among the deciding ones, so it refuses a release like a red Linux job; no other job needs a leg. Binding Windows rolls back by restoring `continue-on-error: true` on the Windows jobs, the `--exclude` list that `cross-os-windows-cargo` once carried and the `is_windows` filter of the release gate in one commit (the commit that bound it is the one to revert). A leg needs `test` and `rust-workspace` and starts after they finish even when one failed (`if: ${{ !cancelled() }}`), so its result is always recorded; this differs from the backlog row's "after the Linux stage passes" and is the recorded decision. `test/repo/ci-workflow-advisory-legs.test.mjs` owns the proof. Promoting a leg to required was the owner's pick once it was green on main: macOS once every workspace crate and the whole Node suite ran green there, Windows once the whole leg ran green on a scratch run and on two successive main runs. **Each leg runs every workspace crate (owner decision 2026-12-16, closed for both legs).** The leg's `cargo test` step runs the whole workspace with `--no-fail-fast`, so a new crate runs by default. A crate whose tests cannot pass on an OS for a cause outside the crate must be named in an `--exclude` (whole crates, never single tests) with the cause and a backlog row in the comment above the step; none is excluded today. macOS first builds the host (`cargo build --locked -p fgos --bin fgos`, which run-supervisor and `fgos` tests start) and then tests the whole workspace; until 2026-12-20 it left out `fgos`, `fgos-mailbox`, `fgos-execution-engine`, `fgos-run-supervisor`, `fgos-distribution` and `fgos-workflow` (rows p-kvujumakn7 and p-6vo5qjaaks), and Windows until 2026-12-21 left out 25 crates that needed the Event Store or Config or had Windows-specific test red (rows p-ffz65fjo6u, p-nmhwjv5ymw, p-255ethjzzt); the lists are closed, kept as history. Tests that cannot run on Windows for a platform reason carry a named gap (`test/cli/helpers/windows-gaps.mjs`, each with a backlog row), never a silent skip. The Windows leg is split into jobs so each stays inside its limit: `cross-os-windows-cargo` builds the host and tests the workspace (step limit 100 minutes), and each `cross-os-windows-npm` shard builds the debug host and the release workspace (step limit 50) and runs one shard of the suite (step limit 60); the `fgctl` files are heavy there because every `init`, `upgrade` and `repair` runs the real runtime tail, and the per-file limits that allow it are in `FILE_TIMEOUT_OVERRIDES_MS` of `scripts/run-tests.mjs`. Changing the shard count means changing the matrix and the `/6` in the run line together. On macOS, the `cargo test` and `npm test` steps carry their own step time limits so a hung test fails the step instead of running to the job limit, and the `npm test` step sets `FGOS_FULL_SUITE_QUEUE: 'off'` because the full-suite queue serialises runs on one machine through the native lock, which macOS lacks, while a CI runner is one job's own machine. The Windows npm shards set the same variable for the same reason: Windows keeps that lock in a helper process the queue does not run.
- **RUL17 (one `fgos` on PATH runs each project's own activated fgos; `doctor --fix` provides it; 2026-10-13).** A release install puts only `fgctl` on PATH and `fgctl init` activates a release per project, so a plain `fgos` used to need an absolute path. `fgos doctor` check `project-fgos-launcher` and its registered fix own the answer, and `fgctl init` already ends by running `doctor --fix`:
  - The fix writes one small launcher named `fgos` (`fgos.cmd` on Windows) into the directory `fgctl` was found in on `PATH`. The launcher walks up from the working directory to the nearest `.fgos/installation/activation.json` and runs, with the same arguments, the release that activation names, so each project runs the release it activated, from any subdirectory, in any shell, interactive or not; it edits no rc file. Outside a project it exits 127 and says to run `fgctl init`.
  - **The launcher executes nothing from the project (2026-11-09).** Everything under `.fgos/installation/` can arrive with a `git clone` (Git keeps the exec bit), so a committed `.fgos/installation/bin/fgos` must never run. The launcher reads only `status` and `artifactDigest` from the activation and runs `<stateRoot>/releases/<artifactDigest>/bin/fgos` (`releases\sha256-<hex>\bin\fgos.exe` on Windows; the `sha256-` spelling is accepted on POSIX too), the release directory `fgctl verify` checks and only `fgctl` fills after verifying the digest. `releasePath` and the workspace shim are not used. A digest that is not `sha256:` and 64 lowercase hex digits, a status other than `ready`, or a release missing from the store is refused with exit 126, naming the activation file, the reason and the fix (`fgctl init`, then `fgctl verify`). The state root follows the one formula of `docs/platform/holder-lock/spec.md` (`FGOS_STATE_ROOT`, `FGOS_STATE_HOME`, `XDG_STATE_HOME/fgos`, `HOME/.local/state/fgos`, `USERPROFILE/.local/state/fgos`, relative `.local/state/fgos`), re-expressed in shell builtins because the launcher is what finds the host; a root that is not absolute (an empty or missing `HOME`, a relative override) is refused with exit 126, because it would resolve inside the project, which can ship its own `releases/`. A project chooses only which installed release runs: a hostile `activation.json` can still pick an older release already verified in the store, a downgrade within trusted bytes, not code execution. The marker line is unchanged, so `fgctl init`, `fgctl upgrade` (both end with `doctor --fix`) or `fgos doctor --fix` in an activated project replaces an older launcher.
  - **A linked worktree runs its main checkout's release (2026-11-26).** When the walk up finds no activation and the nearest `.git` is a file, as in a worktree `fgos worktree create` made with `.fgos` stripped, the `sh` launcher reads that file's absolute `gitdir:` line and the git dir's `commondir` with shell builtins only, takes the main checkout as the parent of a common dir named `.git`, and runs the release named by the main checkout's `.fgos/installation/activation.json` under the same store-only, digest and `status: ready` rules, naming the project on stderr. A relative or missing gitdir, a missing `commondir`, a common dir not named `.git`, a symlink on the path, a main checkout the caller does not own and a main checkout with no activation are refused by name with exit 126, and nothing runs. `fgos.cmd` refuses a linked worktree by name, because cmd builtins cannot check ownership or symlinks. Proof: the linked-worktree tests in `packages/distribution/rust/src/launcher.rs`.
  - The launcher carries a marker line. The check reports `ready`, an out-of-date copy (rewritten by the fix), a foreign `fgos` found first on `PATH` (never overwritten; the check names it), no `fgos` with `fgctl` on `PATH` (the fix writes it), or neither on `PATH` (the check says to add the directory `fgctl` was installed into).
  - A source checkout keeps the sourced shell-integration script and needs no launcher; the check passes there.
  - Proof: `packages/distribution/rust/src/launcher.rs` tests (two projects and a nested one each run their own store release; a committed shim, an out-of-store or malformed digest and a status other than `ready` are refused and never run; the store is found from each state-root input; the `cmd` launcher runs on Windows in the focused Windows job).

- **RUL18 (`fgctl` activates a release only after the holder-lock semantics probe and the borrow vectors are green; 2026-10-16).** Right before `fgctl` publishes the activation file, on every path that activates (`init`, `upgrade`, `repair`), it runs through the `fgos-holder-lock` crate it links itself, never anything under the candidate directory: the driver guarantee plus a two-process semantics probe (a child holds the lock exclusively, the parent must see it held; the child dies, the parent must see it free) for `<workspace>/.fgos/locks` and `<lockRoot>`, and the four borrow vectors with the sibling check. On Linux and macOS a red probe or vector refuses the activation with `lock-kernel-semantics-failed` or `lock-borrow-vectors-failed` and the detail, and nothing is published. The gate runs on Windows too (the `fgctl` binary is its own helper); a platform whose driver reports `unsupported` refuses with `lock-kernel-semantics-failed`. A lock directory on a network filesystem (`none`) is refused by name. There is no flag that turns the gate off; the gate's running time is part of the activation (target under one second). The activation manifest carries no `lockProtocol` field and there is no `lockProtocolFloor`: an old release meets the cutover fences and fails loudly, so a floor would only add a prettier message. Doctor repeats the same two checks after activation (`lock-kernel-semantics`, `lock-borrow-vectors`, row 7). Authority for the port, the levels and the vectors: `docs/platform/holder-lock/spec.md`.
  - **`fgctl`'s own locks are kernel locks (2026-10-16).** The activation lock is the kernel lock `<fgosDir>/locks/activation.lock` (mutex, rank 80, repo scope) and the install lock is the kernel lock `<stateRoot>/locks/install.lock` (mutex, machine scope); neither has a TTL, a pid record or a stale reclaim, and a holder that is killed leaves the lock free at once. The old paths `.fgos/installation/activation.lock` and `<stateRoot>/install.lock` become tombstone directories at the cutover, so an older `fgctl` or `fgos` stops with an error there instead of taking a legacy lock beside the kernel lock.
  - **The main checkout.** `fgctl` checks the main checkout with `probe` (shared, non-blocking, never held) on `<fgosDir>/locks/main-checkout.lock` and nothing else: a held lock refuses `init`, `upgrade` and `repair`; the old `.fgos/main-checkout.lock` (file or tombstone directory) is never read, so there is no ttl, stale or ambiguous answer. 2026-10-17: the v1 read this bullet used to carry went away with the main checkout cutover.
  - **Windows.** The Windows holder-lock driver (`LockFileEx`) takes these locks like the other platforms; there is no fallback to the old lock files, and a platform with no driver refuses.

- **RUL110 (a release ships its `fgctl` and `fgctl upgrade` installs it; 2026-11-09).** A release tree carries the `fgctl` it was built with at `<release>/bin/fgctl` (`<release>/bin/fgctl.exe` on Windows), named by `entries.fgctl` with its digest in `files[]` (`contracts/release-manifest.md` §9). The `fgctl-<version>-<target>.tar.gz` asset `install.sh` and `install.ps1` install is that same file, so both doors install the same bytes. After `fgctl upgrade` has activated a release (a no-op upgrade included), `fgctl` compares its own binary with the release's `fgctl`:
  - equal: nothing is written; it prints `fgctl: up to date with the release (<digest12>)`, the active release's short digest that `fgctl status` and the closing block show;
  - the release names no `fgctl` (built before this rule): nothing is written; it says so;
  - different: it installs the release's bytes only after the release manifest still hashes to the activated artifact digest and the bytes it read match the manifest's digest for `fgctl`; otherwise it refuses with `fgctl-release-unverified` and the binary stays untouched. On Linux and macOS the old bytes are first written durably to `<path>.prev`, then the new bytes are written next to the binary, fsynced and renamed over it, so the path is never missing. Windows cannot rename over a running executable, so the running binary is renamed to `<path>.prev` first and moved back if the install fails. It prints what it replaced and where the old binary is;
  - the running `fgctl` resolves to a file inside the machine release store (a link into the store, or an older release's `fgctl` run by path): it refuses with `fgctl-inside-release-store` and writes nothing there, since a staged release stays sealed as a rollback target;
  - the directory holding `fgctl` is not writable: it refuses with `fgctl-not-writable` and prints the manual command (`install -m 755 <release>/bin/fgctl <path>`). Any refusal exits non-zero after saying the activation itself stands.

  `fgctl init` and `fgctl repair` never replace `fgctl`: `fgctl` is one binary per machine while each project activates its own release, and init follows a project's pin and repair rolls back, so either could install an older `fgctl` than the machine has. An explicit `fgctl upgrade --from <older release>` does install that release's `fgctl`; `<path>.prev` holds the one it replaced. Source: `packages/distribution/rust/src/fgctl_refresh.rs`, `apps/fgctl/src/main.rs`, `scripts/build-rust-distribution.mjs`; proofs `fgctl_refresh::tests`, the A to B case of `test/rust-host/fgctl-upgrade.test.mjs`, `test/rust-host/release-tree.test.mjs`.

- **RUL111 (fgOS changes a person's own agent config only through the opt-in `fgos wire-agents`, and never widens a permission; 2026-11-09).** `fgctl init`, `fgos init` and `fgos doctor --fix` write only into the project and `~/.fgos` (plus fgOS's own install: the release store and the launcher; no verb writes a shell-rc line since `fgos setup` (12f8a187a) was retired). They never write the Claude config dir, `~/.gemini`, `~/.codex`, `~/.omp`, `~/.pi` or `~/.agents`, and never run a `claude` command that changes Claude's state. The doctor rows over that config report only, and leaving it unwired never fails doctor (so `doctor --strict` stays green): `claude-plugin-marketplace` warns and names `fgos wire-agents` when the plugin is missing, and fails only when `claude` cannot answer its plugin listing; `agy-permissions-configured` passes when agy is not on PATH and otherwise warns, never fails; `mailbox-claude-accept` passes on accept, hold or the default and fails only on an unreadable file. `fgos wire-agents` is the one door: it acts only on agent CLIs found on the machine (`claude` that answers `--version`, `agy` on PATH); without `--yes` it prints every change, every command and every file and writes nothing; with `--yes` it copies each existing file to `<file>.pre-wire-agents-<time>` (same directory, same mode, never over an existing copy) before anything writes it, then runs the change and reports each failure with exit 1. Today its one change registers the `fgos-plugins` marketplace and installs the fgOS plugin through the `claude` CLI. A setting that widens what an agent may do (agy `toolPermission: "always-proceed"`, Claude `crossSessionInbound: "accept"`) is never written by any fgOS verb: `wire-agents` shows the file, the value and why, and the person decides. Files a person already has are left as they are; nothing is reverted. Source: `apps/fgos/src/wiring/wire_agents.rs` (the verb), `packages/distribution/rust/src/agent_config.rs` (the plan and the readers behind the doctor rows); owning proofs the tests of those two files, and `test/setup/agent-wiring.test.mjs` for init and `doctor --fix` leaving HOME alone.

#### Lịch sử quyết định

- **2026-12-16 — The release ships without Node: the builder writes manifest version 2 (D-ADR0094 (release manifest v2, one content payload), second step; plan `261124-1026-harden-next-round` phase 5q).** The release tree is the two binaries under `bin/`, `manifest.json` and the content payload `share/fgos` (the files `package.json` declares; `bin`, `src`, the production dependencies and the mutation census left the list, and `package.json` lost `bin` and `engines.node`; `scripts/` stays declared because the Git mutation census scopes its Node scan by that list). Nothing in a release runs Node: `fgctl` stopped asking the Node on PATH for its version, activation stopped asking a release for the native addon (`require_git_addon` retired), and the host lost its legacy lane, its recursion guard and the route fields that served it (`route_kind`, `legacy_payload`, `native_subcommands`); `fgos hook` refuses a kind it does not run by itself, with the text the Node payload used to print. Doctor row `legacy-node-payload-present` became `payload-present`, judged on the payload root of either manifest version. Kept on purpose: the version 1 reader (a rollback or `fgctl repair` may activate an older release) and `git_gate.rs` recognising `node … fgos.mjs` predecessors for one release. The workspace crate `packages/execution/node-addon` stays for now: the release no longer builds or ships it, but the repository's scripts still load it through the dev manifest (`scripts/lib/dev-host-manifest.mjs`), so deleting it waits for the scripts to stop loading it; door `kernel-lock-primitive` keeps its `single_load.rs` debt until then. Rollout: install the new release's own `fgctl` with its install script, then `fgctl upgrade --from <release>`; `fgctl repair` reactivates the previous release. Evidence: `test/rust-host/release-tree.test.mjs` (the staged tree and its version 2 manifest), `packages/distribution/rust/tests/release_files.rs`, `apps/fgctl/tests/git_wal_activation_gate.rs` (upgrade to a version 2 release, `fgctl repair` back to version 1), `apps/fgos/tests/cli_tests.rs` (the host verifies a content payload release), `apps/fgos/tests/mailbox_routes.rs` (an unknown hook kind starts no Node).
- **2026-12-16 — The Node entry and the npm channel are gone; the dev host writes manifest version 2 (D-ADR0094 (release manifest v2, one content payload), third step; plan `261124-1026-harden-next-round`, land point 2).** `bin/fgos.mjs` (deleted after 352bc104c0) is deleted with every test path that ran it: the CLI test helpers (`test/helpers/cli-entry.mjs`) and the parity harness run only the host, the npm `bin.fgos` link and the `cli` script are gone, and the npm pack -> install -g proofs (`test/install-packaging.test.mjs`'s e2e case, `test/setup/doctor-fresh-run.test.mjs`) retired with the channel: installs go through fgctl. The `fgos` shell function (`scripts/fgos-shell-integration.sh`) resolves the activation's release, else the installed `fgos` on PATH; its dev-checkout and project-local npm tiers went with the entry. The dev host manifest (`scripts/lib/dev-host-manifest.mjs`, written by `npm run fgos:dev` and by the test addon stage) is a version 2 release whose content payload root is the checkout (`.`), digested over its `files[]` rows by the same `contentPayloadDigest` the release builder uses; a version 2 manifest carries no addon component, so the addon the repository's scripts still load is described beside it in `native-addon.json`, which only the script-side loader (`scripts/lib/native-door.mjs`) reads. The workspace crate `packages/execution/node-addon` and door `kernel-lock-primitive`'s `single_load.rs` debt stay open as named debt: about fifty scripts and test helpers (the YAML door, the event-store reads, the process facts of `scripts/run-tests.mjs`) still load the addon, and moving each to the host is its own change. Retired proofs and their owners: `test/cli/subcommand-flag-drift.test.mjs` (owner: `test/cli/unknown-flag-rejection.test.mjs`, the host refusing every undeclared flag, and the route-flags-equal-manifest proof in `apps/fgos/src/routing.rs`), `test/cli/hook-native-kinds.test.mjs` (owner: `apps/fgos/src/routing.rs` and `apps/fgos/tests/mailbox_routes.rs`, the host refusing an unknown hook kind), the help-routes direct-node cases (channel removed).
- **2026-12-15 — D-ADR0094 (release manifest v2, one content payload): release manifest schema version 2 carries one content payload and nothing of Node (owner answer Q-E (a), question `q-robkowdwg2`, 2026-12-14).** Before this, the manifest was frozen at version 1, where `components.legacyNode` (the staged Node package and its entry script) was a required field, `components.nativeAddon` carried the addon that package loads and `requires.node` made `fgctl` probe Node. The owner-approved zero-Node outcome of plan `261124-1026-harden-next-round` leaves no Node package to name, and dropping a required field changes what a frozen contract means, so it was asked. Decision: a release without Node declares `schemaVersion: 2`; `components.legacyNode` becomes `components.payload` (`root`, `digest`, no `entry`), and `components.nativeAddon` and `requires.node` are absent. Every manifest carries exactly one payload entry, the one its version names, and code reads it through one accessor (`ReleaseManifest::payload`); the content payload's digest is computed over the `files[]` rows under its root, which the file verifier already proves byte by byte. Version 1 stays readable through the same door, so `fgctl repair` and a rollback to an older activated release keep working. The other direction cannot be made compatible: an `fgctl` released before version 2 requires `components.legacyNode` and stops on a version 2 manifest with `missing field \`legacyNode\``, so the release notes of the first version 2 release tell users to install that release's `fgctl` first. From now on a reader refuses a version it does not know by its version, before reading the shape, and the message names the `fgctl` upgrade. Prior art: `git log -S'validate_legacy_node_invariant'` (6795859576, 2027b85622, 3b3a95fc73) shows the invariant and the entry digest check were added for the Node payload only; no content payload entry existed before; the additive optional fields `nativeAddon` and `entries.fgctl` were the earlier way to grow version 1 and are kept as they are. Rejected: (b) keep version 1 and add an optional payload field beside an optional `legacyNode` (the canonical digest of new manifests changes anyway, an old `fgctl` fails the same way but nothing says the shape changed, and "exactly one payload" would not be a rule of any version); a version 2 manifest that still carries `legacyNode` (two shapes under one number). Sequence: the reader, the verifiers and the host accept version 2 first, while the builder still writes version 1 and stages the Node package; the builder switches in the change that stops staging it. Contract: `contracts/release-manifest.md` section 10. Evidence: `packages/distribution/rust/tests/schema_golden.rs` (version 2 golden, the exactly-one-payload refusals, what an older reader says), `packages/distribution/rust/src/verify.rs` tests (content payload by hash and by stamp), `apps/fgos/tests/cli_tests.rs` (the host verifies a content payload release and refuses a legacy verb by name). Reversal trigger: a release has to ship a second payload root; then the entry becomes a list under a new schema version.
- **2026-12-15 — A release is built once and other machines download it (p-vyzy7isj3z).** No new mechanism: CI builds every target's assets per tag and `fgctl upgrade` already downloads and checksum-verifies them (RUL15 (fgctl init downloads a checksum-verified release when no source is given), RUL110 (a release ships its `fgctl` and `fgctl upgrade` installs it)). A second machine moves to a tagged release with `FGCTL_VERSION=<tag> fgctl upgrade`; a local `cargo build --release` plus `--from` stays only for code without a tag (`docs/how-to/measure-a-real-case.md` section 5).
- **2026-12-14 — D-ADR0088 (HARDEN decision 76(b) narrowed): the agent guard hooks may run natively in the host; the keyword prefilter stays.** Decision 76(b) (plan `261021-1118`, 2026-11-09) gave Codex, agy, omp and pi Claude Code's keyword prefilter and said "no native Rust hook unless a CLI cannot carry it". It was a cost fix, not a rule that verdicts stay in Node: the prefilter cut a non-matching call from 914 ms to 17 ms. The owner-approved zero-Node outcome of plan `261124-1026-harden-next-round` leaves no Node to keep a hook verdict in, so the "no native Rust hook" clause is superseded and the prefilter clause is kept: the delete guard and the decision-question guard become native hook kinds answered by the host (the lane `hook mailbox` and `hook session-rotation` already use), and the prefilter still skips the shim on calls that cannot be refused. The guard fires on about 30% of agent shell calls (9,210 of 31,000 in 22 sessions); a matching call then costs the host's native hook start instead of a Node start through the host. Settled by agent decision D-R4 inside the approved goal (`plans/261124-1026-harden-next-round/reports/phase-00-recount.md` §6), reported to the owner, not asked; it closes program question Q1 of hand-off `p-kmjpeyui2e`. Reversal trigger: a CLI that cannot carry the prefilter, or a native hook start slower than the Node one it replaced.

- **2026-12-05 — Agent shell tools in fgOS-wired projects run a pinned bash; a CLI that cannot pin gets a trap check (ds-4pvvm7mrig; section 6.5).** fgOS pins each CLI's shell tool through the project file it already writes and never changes a person's login shell or global config; only a CLI that cannot pin gets a trap check. The pinned shell is bash, and tracked scripts name `sh` or `bash` by shebang; the shebang check runs in `npm test` and shellcheck runs in CI only. The pin is an absolute bash path resolved on the machine when fgOS writes it, and doctor fails loudly when that bash is missing; the agent rule writes for the 3.2 floor. Pins: Claude Code `env.CLAUDE_CODE_SHELL` (`.claude/settings.local.json`), pi `shellPath` (`.pi/settings.json`); doctor row `agent-shell-pinned`. Fallback (codex, agy): zsh trap check in the delete guard; omp's plain tool is an embedded engine and is left alone. Rejected: writing `SHELL` for codex (its default comes from `pw_shell`) and counting omp's `shellPath` as a pin (it does not reach the plain tool). Reversal trigger (P7): a CLI gains a project setting for its tool interpreter, or a pinned CLI stops honouring its key; then pin it through that setting and drop its fallback row in the same change. Open: PowerShell-only Windows CLIs (p-ffz65fjo6u).

- **2026-12-01 — Other tools' instruction text is found, cut and handed to ACE to hold (ds-2la64d7syu; section 9.1).** Any text in a file a CLI reads whole that fgOS did not render is outside text, known tool or not; capture moves it out unchanged and the composer selects it (`q-ih7l4xeldo` = A). The scan, capture and check are this component's; the store and labels are the Agent Context Engine's. This reverses "fgOS-owned text only" (2026-11-22) and gives the block read of AGENTS.md in `detect_harnesses` (coexistence) one owner: the outside-text scan.

- **2026-11-29 — `fgctl upgrade --from <local path>` keeps the committed pin (ds-ikrebviq4h).** A local build is not a release another machine can fetch, so rewriting the tracked `.fgos/distribution.json` from it only dirtied the main checkout. The upgrade now writes no pin, activates the local release and records the reason `upgrade from a local build: pin left unchanged` as `pinOverrideReason`, the field the recovery override uses; `pin_drift` / `pin_note` already print that reason beside the drift. A URL or tagged source still writes the pin.

- **2026-11-26 — The rule store, composition and the `when:` key registry belong to the Agent Context Engine; packaging-distribution loses the registry and the composer (supersedes the 2026-10-17 entry on RUL102 (one owner for composing agent instructions), which stays as written).** The earlier entry kept composition with the Agent Context Engine only as a seed that lived in the retired Node `src/setup/instruction-registry.mjs` and `src/setup/instruction-composition.mjs` (last at `67a65c32a`), to move to its own module when the first budget or tiering slice landed, and said a successor decision would be recorded when the component was registered. The component is now registered, so this entry replaces that arrangement. Three owners, each stated by its content. The Agent Context Engine owns the rule store (the one place every fgOS-owned rule unit lives), composition (kind order, authority, specificity, override, refine, law protection, conflict and dependency checks) and the registry of `when:` keys. The agent start context component owns selecting rules for a start, budgets and reading plans, and reads one checked effective set from the engine. Packaging-distribution owns writing host files, the projection ledger and the block markers; it selects no rule and composes nothing. Packaging-distribution therefore loses the instruction registry and the composer: both Node modules and their tests are deleted, and its projection step asks the engine's door for the compiled effective set and renders from it. Dependency order: the engine knows no agent and no host file, selection reads the engine, packaging-distribution delivers what selection returns. Rejected: keeping the registry and composer in packaging-distribution beside the engine (two composers and two orderings of the same rules, the failure the 2026-10-17 entry set out to prevent). Contract: `docs/platform/packaging-distribution/contracts/instruction-composition-and-projection.md` §2 now names the three owners.

- **2026-11-24 — The `fgos` host links pkm and a static ONNX Runtime; the locate model is a machine cache fetched by a doctor fix (documentation build step 1, landed in efb1f5af3).** The `fgos` host binary links pkm `v0.7.0` and ONNX Runtime statically (owner, 2026-11-22: no runtime library in a release, no doctor row for `libonnxruntime`). pyke's prebuilt static ONNX Runtime needs glibc 2.38, above the release ceiling of 2.35, so fgOS builds ONNX Runtime 1.31.1 itself on Ubuntu 22.04 and publishes it as the asset `ort-static-1.31.1-linux-x64-glibc2.35` with a pinned sha256 (`.github/workflows/ort-static.yml`, `scripts/ort-static.mjs`). pkm is private, so building fgOS from source needs read access to `vantt/pkm` (`PKM_READ_TOKEN` in CI, `gh auth setup-git` on a dev machine); outside contributors cannot build until that changes. The embedding model goes to `<machineReleaseStore>/models/`, one copy per machine instead of one per project and linked worktree, fetched by a fix of `fgos doctor --fix` from a configured model source; two rows report it and the project's locate index (section 6; since 2026-12-15 the fix is `semantic-search-model-fetch`, the key `semanticSearch.modelSource` and the rows `semantic-search-model` and `semantic-search-index`, owned by semantic-search, which holds the pkm pin). This is option (a) of the locate plan's question Q1 (`plans/261122-2217-docos-pkm-locate-door/plan.md`), built in its phase 1; the other options were linking Microsoft's shared ONNX Runtime (a library in the release and a doctor row) and raising the glibc ceiling (drops Ubuntu 22.04).

- **2026-11-24 — The dead Rust copy of the agy sub-HOME finder is deleted (component-authority door row `execution doctor judgments`).** `find_agy_sub_homes`, `check_agy_sub_homes_configured` and their helpers and tests are gone from `packages/distribution/rust/src/agent_config.rs` (last commit touching them: c9395bf8b). The host judges row `agy-sub-homes-configured` over `fgos-execution` `checks.rs`, whose tests own the behaviour; only the copy's own tests called the deleted code. The row no longer carries debt, and the name fails the door check if a file brings it back.

- **2026-11-24 — The Node agent hook table and the Node shell-rc detector are deleted; Rust is the only owner of both (component-authority door rows `agent-hook-table`, `delete-guard-keyword-list` and `shell-rc-fgos-lines`).** `src/setup/agent-hooks.mjs` (last commit 871a77074) is gone: `packages/distribution/rust/src/agent_hooks.rs` is the one hook table and the one owner of the delete-guard prefilter keyword list, which it pins to `packages/distribution/contracts/delete-guard-prefilter.v1.json`. Workspace hook rows are installed through `fgos doctor --fix --only <fix-id>`, the door the live mailbox harnesses now call; `fgos wire-agents` still cannot install a workspace's hook rows and its help text no longer names settings the verb never writes (the survivor for a person's agent config is `packages/distribution/rust/src/agent_config.rs` with `apps/fgos/src/wiring/wire_agents.rs`). `src/setup/shell-rc.mjs` (last commit 12f8a187a) is gone: `packages/distribution/rust/src/rc_lines.rs` detects the rc files and fgOS's own `source` lines read-only, `fgos uninstall` and doctor name the profiles, and the repository session-start hook prints no shell-profile line. The mailbox behaviour addenda v7e, v7h, v7i, v7j, v7k and v7m were measured on hook bytes that no longer exist and are retired; v7n stays as its measured record, no longer compared with a rebuild, and backlog `p-irt4weqipe` owns the re-measurement. Rejected: keeping the Node table beside the Rust one (a twin; decision 2 of `docs/platform/component-authority/spec.md`). Guard: the three door rows named above in `packages/component-authority/model/doors/`.

- **2026-11-21 — Pinned MSVC toolchain for reproducible windows-msvc addon link.** The reproducibility claim for `x86_64-pc-windows-msvc` holds for one pinned toolchain (full version 14.52.37025 is pinned). Windows addon builds diverge across runner images (evidence: runner images 20261103.629 (MSVC 14.51) and 20261111.635 (MSVC 14.52), byte-identical builds on one image in CI 44883964974). When a runner image drops the pinned toolset or SDK, both Windows jobs fail by name, and someone changes the one value `MSVC_TOOLSET_VERSION` or `WINDOWS_SDK_VERSION` in `.github/workflows/release-assets.yml` (the `env` block at the top).

- **2026-11-16 — `fgos setup` (12f8a187a) is retired and the packaging layer is Rust (program step S4; owner answers Q3 = (a), all four verbs move with one bounded bridge, and Q2 = (b), Node stays required until S6).** `fgos wire-agents`, `fgos uninstall`, `fgos init` and `fgos doctor` run in the host. The agent hook table for five CLIs, the person's agent-config readers, the launcher, the managed timers, the shell-rc reader, the coexistence manifest and the skill-stamp reader have one Rust owner in `fgos-distribution`. Doctor has one registry (`doctor-registry.v1.json`) and one engine; rows of layers that S5, S6a, S6b and S7 still own in Node are judged by the one Node rows bridge, an exact-set list in the registry that each of those steps shrinks and S7 deletes (with `init`'s Work-store step). `fgos setup` answers "unknown verb" (the contract's 30-day window ended 2026-10-18); what only it did ends with it: no product verb wires `core.hooksPath` (the fgOS source checkout uses `npm run setup:hooks`, and the row `main-checkout-hook-wired` names it), no command copies fgOS skills into a project (Claude gets them from the plugin `wire-agents` installs), the retired runner-config conversion ends, and no shell-rc source line is written (existing lines keep working and `uninstall` names them); the row `shell-integration-sourced` is gone. `fgos uninstall` refuses `/`, `$HOME` and any directory containing `$HOME` as a precondition (exit 2). `--flag=value` is refused everywhere. Evidence: `plans/261115-1501-rust-verb-migration-s4/` reports.

- **2026-11-15 — `fgos doctor` runs in the Rust host over one registry; rows of layers still written in Node run in one bounded Node child (program step S4, owner answer Q3 = (a)).** The registry (`packages/distribution/contracts/doctor-registry.v1.json`) is the one source of every row and fix, in order, with description, owner and the rows a fix repairs; `fgos-distribution::doctor` is the one engine (status, fix attribution, `ok`, `next`, `--strict`, `--pretty`). A row or fix whose layer Node still owns is judged by its Node body through the rows bridge (`src/setup/doctor-bridge.mjs` (deleted after bebe5a70f5), `doctor-bridge.v1.json`) until the step that owns the layer moves it. RUL109 (doctor answers readiness only) and contract section 3 therefore say "starts no lifecycle child" in place of "starts no child process": the doctor still writes nothing and starts no Event Store trigger in a repository with no fgOS setup, but the Node rows run in one child.

- **2026-11-15 — The YAML door writes: one writer of YAML text, the crate's `emit`, reached from Node as `writeFrontmatter` (owner approval of the YAML write door plan and backlog row `p-eqhfqpz3gy`; closes "Rejected: a YAML writer in this change" of the 2026-11-14 entry below, which stays as written; supersedes nothing).** Before this, five places built YAML frontmatter by string concatenation: `src/report/knowledge-projection.mjs` (`generated: true`), `src/report/decision-index.mjs`, `renderAnswerFile` in `src/workflow/case-runtime.mjs`, `scripts/knowledge-canary.mjs` and `scripts/project-agents.mjs`. Each decided its own quoting; the agent projection wrote a `description` holding `: ` unquoted, so the committed `.claude/agents/council-*.md` frontmatter was invalid YAML. Decision: crate `fgos-yaml-doc` `emit` renders a new document (a `set` of the whole value on an empty document, same renderers as `set` for new subtrees, re-parse check kept); the addon exposes it as `yaml.emit` (`yaml` marker 2); Node has one writer, `writeFrontmatter(meta, body, file)` in `src/util/yaml.mjs`, which reads its own output back through `readFrontmatter` and refuses a mismatch. The Node surface is frontmatter only. A string holding a hidden (bidi or zero-width) character, or U+2028/U+2029, is never written plain; double quotes escape it as `\uXXXX`. All five writers call `writeFrontmatter`; none holds a fence literal. The shipped standalone `core/skills/distill/scripts/distill.mjs` writer stays on its own path (`oneDoor: standalone`, 2026-10-20): it runs in user projects without the addon. Rejected: a parse-back check beside each hand writer (quoting stays hand-written in five places); a second printer in the crate (a shape-B re-render, against the 2026-10-22 shape-A decision in `docs/platform/yaml-document/spec.md`); a general Node `stringifyYaml` (no caller). Evidence: the lead reports of the seven implementation phases (`plans/reports/lead-261115-*-yaml-write-door-p0[1-7].md`); the edit golden fixture grew from 98 to 116 cases (empty-document writes, quoting, hidden characters); `doc-registry --check` and `decision-index --check` stay byte-identical; a malformed round file in a gate inbox is refused by name instead of written into an answer view. Guard: the `write a YAML frontmatter fence` row of the `doors` table in `docs/architecture-manifest.json` (retired; last commit 00dddf7ae); its limit is fence literals only, in the scanned roots and extensions only, so a writer that builds a block without a fence literal, or lives outside them, is not caught.
- **2026-11-14 — A document's frontmatter block is read only through the YAML door; the hand-written frontmatter helper is gone (owner approval of the one-door debt plan, 2026-11-14, from the door census; supersedes the "kept on their own paths" clause for src/report/frontmatter.mjs in the 2026-10-16 entry below, itself reached by RUL108 (every YAML parse goes through the native door: one Rust parser behind `src/util/yaml.mjs`)).** Before this, src/report/frontmatter.mjs cut and parsed frontmatter by hand over a flat schema, and three more files carried their own `---` cut regex (`skill-wrappers.mjs`, `instruction-registry.mjs`, `git-spawn-match.mjs`): a second authority for what YAML means, kept in 2026-10 because the helper paired a parser with a writer and replacing only the parser would have made the pair asymmetric. Its only writer, scripts/knowledge-migration.mjs, was a finished one-shot (it ran live and landed), so the asymmetry is gone with it. Decision: `readFrontmatter(text, file)` in `src/util/yaml.mjs` is the one cut and parse (`{ meta, body, block }`; a refused block throws a `YamlParseError` naming the file); the helper, the migration script and its classifier are deleted; no flat subset survives (the door keeps dates as strings and types only booleans, null and numbers, so the flat parser's only gain was tolerating invalid YAML). Nine documents under `docs/` held invalid frontmatter (an unquoted scalar containing `: ` or a leading backtick) and are now quoted with the same text. Scanning callers report a refused block by file name and never read it as "no frontmatter": `fgos docs-index` and `fgos authoritative-match` refuse, `fgos knowledge status` raises the `doc-frontmatter-refused` lint. Scripts that read frontmatter from a checkout stage the addon in their main-only entry (`ensureAddonForScript`). Shipped standalone skill scripts (`distill.mjs`, `instruction-audit.mjs`) stay on their own cut: they run in user projects without the addon (the `oneDoor: standalone` decision of 2026-10-20). Rejected: keeping a flat subset parser beside the door (tolerates invalid YAML, a second meaning of frontmatter); a YAML writer in this change (nothing writes frontmatter through the door's reader; the question is on the plan's idea list for the owner). Guard: the `read a YAML frontmatter block` row of the `doors` table in `docs/architecture-manifest.json` (retired; last commit 00dddf7ae).

- **2026-11-12 — Packaging hardening closes: first contact, safe install and uninstall, correct releases, fast re-runs (owner decision 80 of the HARDEN plan; RUL104 ("better, not bigger": hardening adds no feature, layer or mechanism) and design principle 1 (one door)).** Before this, the 2026-11-09 audit against the packaging standard (`plans/reports/audit-261109-1533-fgos-packaging-distribution.md`) found 42 MUST rules failing and 31 partial: install reached no first value (`fgctl init` ended silent with five failing checks, the first `fgos run` failed with the cause only in a log), the release standard routed to the owner's CLIs and pools, neither binary answered `--version` or a useful `--help`, nothing reversed a release install, downloads accepted `http://`, the plugin version had drifted, a release did not need the test suite, and the pin drifted unseen. Owner choices of 2026-11-09 (decision 80): Q1 (a) release defaults route only to agent CLIs found on the machine, owner routing moves to the machine's config, no agent means a clear error with the fix; Q3 (a) `fgctl uninstall` removes what fgOS installed and keeps config and data, `--purge` also removes the release store; Q4/5 (a) keep exact-digest pins, doctor warns on drift, the pin moves at each official release, no arm64 or macOS build until a real machine needs one; Q2 (a) and the two urgent items (the launcher executes only a verified release, the root walk never takes the home directory's `~/.fgos` as a project) landed earlier by their own leads (RUL111 (fgOS changes a person's own agent config only through the opt-in `fgos wire-agents`, and never widens a permission)). Landed as twelve phases in the standard's order, closing 28 of the 42 MUST failures and 13 of the 31 partials; the 14 failures still open each name the owner idea or choice that would close them (`verification/packaging-checklist.md`). Settled facts are in 2 (entry points), 3.2 (the npm channel is retired), 6 (the `fgctl init` closing block and doctor `ok`/`next`), 6.1 (uninstall), 6.2 (command surface and exit codes), 6.3 (pin drift) and 6.4 (release defaults). Deviations kept on purpose: `fgos` usage errors exit 4, not the standard's 2, because 2 is `precondition` in the one exit-code map (Q-A); `fgos doctor` exits 0 whatever the checks say (Q-B); the plugin version follows the product and sorts below the installed 1.2.0, so the plugin is reinstalled once (Q-C); `fgctl init` takes no `--yes` because it never prompts; `lto = "thin"` was measured (build 2.35 times slower, start-up unchanged) and not taken. Two things found beyond the plan and fixed in their own changes: an upgrade from a JSON-era release (`v0.2.0-rc.5` and earlier) failed on the config the old release wrote, so `fgos init` now settles a legacy config through the Config door's own steps and keeps the gateway token (the doctor fix order puts `copy-to-destination` before `create-machine-files`); and two doctor rows failed `ok` on a clean machine with no claude, codex or agy, so they skip a CLI that is not installed. Source: `plans/261109-1617-harden-packaging-distribution/plan.md` and the phase reports named in `plans/reports/closing-261112-1817-harden-packaging-distribution.md`.
- **2026-11-13 — The doctor surface and the setup arms (HARDEN T9 P10; owner decision 81 Q1, RUL104 ("better, not bigger") and design principle 1 (one door)).** `fgos doctor` probes each distinct hook-shim call once per run (five hook rows shared 14 identical probes before, 6 after) and asks `claude` its three plugin questions together; the rows, their ids (110) and their conditions are unchanged. Measured in process on one machine at load 1.1 to 1.3, three interleaved runs: median 2052 ms before, 1450 ms after. Three rows stop judging another component's state and show that component's answer: `run-attempts-stuck` (the run supervisor's adopt probe), `confinement-orphaned-resources-reaped` (confinement's own judgement and removal), `identity-shared-directory` (the identity crate's). One reader answers "which release is active" for doctor (`readActivationFile`, `src/util/host-bin-path.mjs`). The mailbox sync timer names the project shim or the host of the activated release, never a checkout script, a project-local install or the PATH, and refuses a project path, binary or remote holding `%` or a control character. `fgos setup` (12f8a187a) and `fgos wire-agents` are one use case each; `fgos preflight` is retired (`npm run check:before-merge` for this repository). The version record (`cli-version-visible`) lives in `src/setup` and knows no verbs, so `src/setup` imports nothing from `src/cli`. The doctor row `agent-claims-resolve` is retired and `agent-type-names-unique` judges the project's own tiers only, because a project supplies no domain doctrine (decision 79 Q4).
- **2026-11-12 — One verdict per hook kind, and agy no longer fails open (HARDEN T9 P06).** Each hook kind (dispatch-decide, decision question) has one verdict function behind one payload normalizer (`src/runner/hook.mjs`, retired; last at `76b541552d`) for the Claude and agy formats. The project is `CLAUDE_PROJECT_DIR`, agy's workspace root, else the hook's start directory; a payload `cwd` is never read. A config refusal blocks in both formats, an empty or unparseable payload allows in both, and a project directory that does not exist blocks. Before, the agy branch caught every error and allowed the call, so an unusable config let agy dispatch past the guard.
- **2026-11-09 — The skill render writes only what fgOS owns and refuses what it cannot prove it wrote (owner decision 79 of the HARDEN plan; RUL104 ("better, not bigger": hardening adds no feature, layer or mechanism) and design principle 1 (one door)).** Before this, `npm run build:skills` rewrote every `ak-*` directory under `.claude/skills` in this repository (and `fgos setup` (12f8a187a) did the same in any project that used fgOS) because the wrapper step took its names from whatever sat under `.agents/skills`; the script also died after it had written when the addon was not staged; the render never removed a file whose source was gone; its copy leaves followed symbolic links; ownership of a generated file was a substring test; and about 590 lines of a Gemini package generator, 87 tests of it and of skills deleted on 2026-10-01, and one script whose engine had gone stayed in the tree. Owner decision 79 settled the forks: delete the Gemini generator (Q1); probe before dropping the `.claude` reference copies and drop them if a seat needs none (Q2; the probe passed, see the contract); write only into a directory that is absent or carries fgOS's generated marker and refuse a same-name one by name (Q3 b); read domain doctrine only from the running fgOS payload, with no project extension (Q4 a); a worktree gets every foreign git-ignored skill directory of the main checkout with no kit named, copied cheaply only if safe (Q5; the hardlink probe says it is not); one `listDomainDirs` as the list of domains (Q7 a); the target shapes approved and each phase self-landed (Q8 a). Decision made: one owned-name door, one render door that computes first, one anchored stamp, one link-refusing copy leaf, and deletion of everything the layer carried without a caller. Rules and proofs: `contracts/skill-package-distribution.md` section 3.1; domain data and doctrine: `docs/platform/domainization/architecture/domainization.md` section 14; measurements and what moved where: `plans/reports/closing-261109-1752-harden-t8-skill-domain.md`.
- **2026-11-09 — fgOS writes a person's own agent config only through `fgos wire-agents` (RUL111 (fgOS changes a person's own agent config only through the opt-in `fgos wire-agents`, and never widens a permission)).** Before this, `doctor --fix` (and so `fgctl init`'s tail and legacy `setup`) wrote `toolPermission: "always-proceed"` with a deny list into `~/.gemini/antigravity-cli/settings.json` even when agy was not installed, wrote `crossSessionInbound: "accept"` into the Claude user settings when the mailbox was on, and ran `claude plugin marketplace add`/`install` when `claude` was present, all without a backup or a line of output. The packaging audit of 2026-11-09 found it on a clean HOME (`plans/reports/audit-261109-1533-fgos-packaging-distribution.md`, F10). Owner decision 80 Q2 (a): fgOS never writes the person's global agent config on its own; global wiring is one named opt-in command that acts only on agents present, prints what it changes, backs up first, and never widens a permission. The name `wire-agents` follows the verb-noun form of `resync-worktree` and `recheck-blocked` and the doctor's own word for agent setup (`*-hook-wired`); a sub-verb of `fgos agents` was not taken because that verb is a read-only persona listing. The three fixes were removed from the registry, and `mergeConfigDefaults` (the setup config-merge module), whose last caller was the agy writer, was deleted with its test. The mailbox spec already said not to set `crossSessionInbound: accept` globally (`docs/platform/agent-mailbox/spec.md` section 7.2), so the plan shows it with that warning instead of suggesting it. Files already written on the owner's three machines stay as they are.

- **2026-11-09 — A release ships its `fgctl` and `fgctl upgrade` installs it (RUL110 (a release ships its `fgctl` and `fgctl upgrade` installs it)).** Before this, `fgctl` was installed once by `install.sh` and nothing ever replaced it: a release upgrade activated new `fgos` bytes and left the machine's `fgctl` as it was. On 2026-11-09 fg-server2's `~/.local/bin/fgctl` was found to be the 2026-11-08 build, without `fgctl init --override-pin`, while the active release already had it; it was swapped by hand (the old binary kept as `fgctl.bak-261108`). Owner decision 79(iii) (2026-11-09): `fgctl` ships in the release payload and `fgctl upgrade` replaces itself atomically, keeping the previous binary. Prior art: `git log -S'fgctl'` on the release builder and the manifest found no earlier self-update; the manifest's `components.runner` (path plus digest) was never written by the builder, and the host binary is named by `entries.fgos` with its digest in `files[]`, so `fgctl` takes the same shape (`entries.fgctl`), verified by the existing `verify_release_files` door, and is written through the existing durable-file door (`replace_durably_with_mode`). The fgctl release asset is now taken from the release tree, not from `target/release`, so it can never differ from the bytes an upgrade installs. Not done: `fgctl init` and `fgctl repair` do not replace `fgctl` (a project's pin or a rollback could install an older one); no doctor row reports the `fgctl` version.

- **2026-11-09 — The delete guard's prefilter reaches every CLI, from one keyword list.** The guard costs about 170 ms (one node start) on each shell call, and only Claude Code's command skipped it for a call that could not be refused. The owner chose to give Codex, agy, omp and pi the same prefilter wherever the hook format allows: a `/bin/sh -c` wrapper for Codex and agy (the user's `$SHELL` may not be POSIX; the delete guard has no process-topology need, unlike the mailbox rows), a regular expression in the generated omp and pi extension. The list had to become a superset of the guard's refusals: the earlier Claude Code list (`rm `, `xargs`, `clean`, `-delete`) skipped `eval "$X"`, `bash -c "$X"`, `echo x | sh` and a quoted `'rm'`, which the guard refuses in a main checkout. `rm` and `sh` match only at the start of a word because they sit inside `permission_mode` and `Bash`, which every payload carries. A command name spelled with quote splits (`r''m`) is the one form the list does not see. A machine picks the new commands up with `fgos doctor --fix` after a release that contains them; commands of the earlier form are recognised as ours and replaced in place.

- **2026-11-09 — Doctor answers readiness only (RUL109 (doctor answers readiness only; incidents and repo rules live elsewhere)).** Before this, `fgos doctor` ran 147 rows in 45 s on the owner's server: 21 judged the fgOS repository's own files (one, the end-user docs index, took 19.7 s and rebuilt the whole history), 20 were live incident readers, four were dead, and in a non-fgOS repository it left `.fgos/{logs,observe,locks}` behind and started an `events` child that logged a fault telling the user to run the deprecated `fgos setup` (retired in 12f8a187a). Owner decision 65 (2026-11-06): the shape is readiness only (1a: repo rows move to `npm test`, CI, pre-commit or the release check, and the two history-derived indexes check only what the checkout has; 2b: one read-only pointer row per component, warn and never fail, never repair; 3a: Git gets `fgos git status|recover`, and the same pattern serves terminal slots and Workflow case bindings). Moved: nine repo rows to the tests that own them (docs and decision index fixpoints, README install tag, identity ids, convention conformance, instruction projections, Git mutation census) and the changelog row to `scripts/prepare-release.mjs`; ten knowledge rows and the doc-registry fix to `fgos knowledge status` (`findings`) and `fgos doc-registry --check`; the Git sweep rows and the `git-land-recovery` fix to `fgos git status|recover`; the packaged-definition rows to `test/setup/packaged-definitions.test.mjs`, doctor judging only project-tier definitions; the run-supervisor, lock, Event Store, terminal and mailbox incident judgments to one pointer row each over `fgos dispatch recover`, `fgos lock-status`, `fgos events status`, `fgos dispatch inspect --terminal` and `fgos mailbox status`. Deleted: twelve rows whose condition another proof already owns (`dependencies-installed` among them: it judged a user project's own packages and fgOS declares no runtime dependency). Two choices were taken inside the frame: Git recovery on onboarding runs in `fgos init` (its last, fail-safe step), not as a new `fgctl` tail step, because `fgctl` never updates itself and an older one would never run it, and would fail an older release on rollback; terminal slots get a read section of `fgos dispatch inspect`, not a new verb, since the scan only observes and closing stays with adopt. Pointer rows that warn make `doctor --strict` pass over open incidents; the component verbs still exit non-zero where they did. Source: `plans/261106-1216-doctor-readiness-only/`, owner decision 65 in `plans/261021-1118-harden-low-layers-bottom-up/plan.md`, the audit `plans/reports/audit-261106-1202-doctor-roles.md`. Evidence: 109 rows after the last phase, no registered fix repairs an incident, `test/setup/checks-doctor-config.test.mjs` proves a non-fgOS repository is left untouched. What remains: the Work data-drift rows and the Work pointer (owned by the Work lane), and T5's seat-row cut.

- **2026-11-09 — `fgctl init --override-pin <reason>` for recovery (RUL15 (fgctl init downloads a checksum-verified release when no source is given)).** After the main checkout of this repository lost its ignored paths, `fgctl init` could not re-activate: the committed digest-only pin named a three-week-old release without the native addon, `--from` with any other release was refused as `pin-mismatch`, and `fgctl upgrade` needs an existing activation, so the restore needed a temporary hand edit of the tracked pin. Owner chose option 1 of the four in `plans/reports/lead-261108-2257-harden-wipe-rule-pin-runbook.md`: an explicit, recorded override on `init` that activates only an already staged release and runs every verification, leaving the pin and the exact-digest policy unchanged (not: dropping the pin, bumping it at every landing, or a runbook-only workaround). Runbook: `docs/how-to/recover-main-checkout-after-ignored-files-wipe.md`.

- **2026-10-23 — Terminal setup loses a row and a fix.** The doctor row `terminal-config` is part of `terminal-control`, and the `terminal-dir` fix is gone: the allocation store creates `<stateRoot>/terminal` and everything under it with mode 0700 itself, so a repair that only recreated what the owner of the directory already creates was a second door. Source: `docs/platform/terminal-control/spec.md` §15 and the T2 arbitration `plans/reports/council-261023-0402-harden-t2-arbitration.md`.
- **2026-10-23 — Every YAML parse goes through the native door (RUL108 (every YAML parse goes through the native door: one Rust parser behind src/util/yaml.mjs); supersedes RUL101 (fgOS has no npm runtime dependency; every YAML parse goes through one vendored js-yaml 5.4.3 behind src/util/yaml.mjs)).** Before this, a vendored, hash-pinned js-yaml 5.4.3 bundle was the Node parser because a bare checkout had no `npm install`, while the Rust side already read YAML through `fgos-yaml-doc`: two authorities for what YAML means. Decision: the one-door rule of RUL101 (every YAML parse goes through one vendored js-yaml) stays and the implementation behind the door becomes Rust, as the YAML Document spec (section 10) signed on 2026-10-22 says. `src/util/third-party/js-yaml.mjs` (deleted in c38a2f686) and its hash test are deleted in the same change; the upgrade-procedure paragraph of RUL101 (every YAML parse goes through one vendored js-yaml) no longer applies (the parser's own record is `packages/yaml-doc/upgrade-record.md`, RUL107 (a third-party crate under a component contract is pinned exactly with an upgrade record and acceptance tests)). Consequence, stated plainly: a process that cannot load the addon (a bare checkout without a staged addon, a channel that does not ship it) fails every YAML read with the door's named error; scripts that read YAML from a checkout stage the addon first (`ensureAddonForScript`), and a focused `node --test` needs the staged environment `npm test` builds. Evidence: the 136 golden cases of `packages/yaml-doc/contracts/fixtures/parse.v1.json` (every case of the old Node test lives there); a parity run of the old door against the new over 1414 tracked YAML and frontmatter documents found 1396 equal, 18 rejected by both, 0 different; `test/util/yaml.test.mjs` is the one Node wiring proof. Rejected: keeping js-yaml beside the crate (two authorities), a JSON projection plus a spawned process (owner 2026-10-22: 3 to 40 ms per call against 12 microseconds). Reversal condition: if the addon cannot be loaded on a channel the product must support, the fix is to ship the addon there, never a JavaScript parser.

- **2026-10-23 — Third-party crates under a component contract are pinned exactly, with an upgrade record and acceptance tests (RUL107 (a third-party crate that a component's contract rests on is pinned exactly and has an upgrade record and acceptance tests)).** Before this, the YAML parser had a record and the validator crate was about to be the second case; the convention was in neither spec. Decision: the rule above. Evidence: `jsonschema` =0.60.0 reproduced three defects under the product's serde_json feature set that the default-feature evaluation did not show (an `unreachable!` on an out-of-range number, quadratic `pattern` compile time, wrong object comparison under `preserve_order`), each now guarded and covered by a test that fails when upstream fixes it (`packages/config/upgrade-record.md`, `packages/config/rust/tests/validator_acceptance.rs`). Rejected: an unwritten convention (the next crate's author would not know the bar).

- **2026-10-21 — The npm channel's `fgos init` points to `fgctl init`.** Before this, a project onboarded with `npm install -g github:vantt/forgent` plus `fgos init`; that route needs Git through the native addon, which only an activated release ships ("until M10" in the old message). Git keeps one door, so the npm channel gets no addon-less Git read path: in a project no `fgctl init` has activated, `fgos init` refuses with `git-addon-unavailable: addon not shipped on this channel: onboard this project with fgctl init` and writes nothing. `test/setup/doctor-fresh-run.test.mjs` (deleted after 352bc104c0) and `test/install-packaging.test.mjs` prove that refusal; the doctor state of an onboarded project is proven by the `fgctl init` tests (real runtime tail).

- **2026-10-18 — Terminal-control enters setup and doctor.** `fgos setup` (retired in 12f8a187a) adds the `terminal` config section and creates `<stateRoot>/terminal` (0700); `fgos doctor` replaces `herdr-available` with `terminal-control`, `terminal-config` and `terminal-allocations`. Reasons: the herdr check now asks the port what the driver can do instead of running `herdr --version` on its own (one door); the new settings must be visible to doctor with their source or they are guesses (L5). Prior art read: the `herdr-available` check and `FGOS_HERDR_ANCHOR_PANE` diagnosis are kept inside `terminal-control`; `lock` is the precedent for a top-level section registered by a component. Decisions: (1) a missing herdr is a warning, not a failure, because direct mode does not use a terminal; (2) the doctor floor of 40x8 for `minCols`/`minRows` is the measured one from the measurement report; (3) the setting names reach the route and the failed-pane retention through `src/terminal-control/config.mjs`, so a value doctor accepts is the value a round uses; explicit values only are sent, the Rust core keeps its defaults.

- **2026-10-16 — The activation, install and observe locks join holder-lock.** `fgctl`'s activation lock, the machine install lock and the observe store lock become kernel locks at `<fgosDir>/locks/activation.lock`, `<stateRoot>/locks/install.lock` and `<fgosDir>/locks/observe.lock`; the observe lock waits 5 s with no TTL and writes the shard snapshot under the lock. Their legacy paths (`.fgos/installation/activation.lock`, `<stateRoot>/install.lock`, `.fgos/observe/.lock`) become tombstone directories. Windows `fgctl init|upgrade|repair` refused with `lock-driver-unavailable` until the Windows driver landed (2026-10-17, `docs/platform/holder-lock/spec.md` §8.1). (The `lock-fences` check and fix that covered these rows were removed on 2026-10-22.) Details: RUL18 (startup reap only takes claims the runner itself made, never a human or session holder) above and `docs/platform/holder-lock/spec.md` §15.

- **2026-10-16 — Holder-lock enters setup, doctor and the activation gate (RUL18 (`fgctl` activates a release only after the holder-lock semantics probe and the borrow vectors are green)).** The cold locks of the runner (gateway, runner, sessions, advance, reconcile, recovery, full-suite, provider account and state, dispatch cwd) move from pid/TTL files to kernel locks on open file descriptions (`docs/platform/holder-lock/spec.md`). Owner decisions of 2026-10-16: a stop-everything cutover with fences instead of a two-protocol transition, so no marker and no protocol floor in the manifest; Windows reports `unsupported` for these locks rather than falling back to the old files; macOS runs the `flock` driver at once, gated at activation by the vectors and the probe. In this spec: six doctor checks (`lock-kernel-semantics`, `lock-borrow-vectors`, `lock-holders`, `lock-fences`, `lock-predecessor-kill-wait`, `state-root`; three remain since 2026-10-22) and the `lock-fences` fix replace `provider-capacity-lock-stale`, whose ledger is no longer a mutex; `fgos setup` (12f8a187a) creates `<lockRoot>` and `<fgosDir>/locks` and registered the config key `lock.predecessorKillWaitMs` (removed on 2026-10-22; the wait is fixed at 2000 ms). Plan: `plans/261016-1104-holder-lock-kernel-lock-foundation/plan.md`.


- **2026-10-12 — `fgctl init` downloads by default (RUL15 (fgctl init downloads a checksum-verified release when no source is given)).** Before this, a plain `fgctl init` in a project with no pin failed with "`--from <source>` is required", so a first install meant downloading the release tarball by hand. Owner decision: no source and no pin means the latest GitHub release; `FGCTL_VERSION` selects an exact tag; `FGCTL_FROM` and `--from` select a non-release build; checksum verification is mandatory; the transport is the system `curl` rather than a new HTTP crate (same behavior and override as `install.sh`, no TLS stack to carry in `fgctl`). Prior art: `fgctl init --from` (the release-asset door, kept unchanged and now equivalent to `FGCTL_FROM`), `install.sh`'s `FGCTL_VERSION`/`FGCTL_ASSET_BASE_URL`/`FGCTL_TARGET` (reused, not redefined). Same day, follow-up: the pin now records the tag, so a pinned workspace whose release is not staged on this machine downloads it instead of needing a source; only a digest-only legacy pin still needs `FGCTL_FROM`/`FGCTL_VERSION`/`--from`, because a digest names no download. Follow-up (2026-10-14): `fgctl upgrade` uses the same verified download pipeline (`--from` > `FGCTL_FROM` > `FGCTL_VERSION` > latest GitHub release) and records the downloaded tag in `.fgos/distribution.json`, so an upgraded project's pin keeps a downloadable `releaseVersion` for teammates instead of reverting to digest-only.
- **2026-10-13 — Windows is a native release target (RUL16 (Windows is a native release target: same assets, an installer and launchers that need no POSIX shell)).** Owner decision: the level is "native, complete" (PowerShell and `cmd.exe`, no Git Bash, no WSL), with `tar.gz` kept as the single archive format and macOS left out of scope. Prior art, reused: the Windows CI hardening track made the Rust workspace build and the release-tree staging work on Windows (the `fgos.exe` entry, colon-free release store directory names, drive-letter-safe archive validation), and an earlier change wrote `.cmd` launchers on Windows that ran the `sh` shims through a `sh` on `PATH`; that required Git for Windows, so it is replaced by launchers that read `activation.json` themselves. Missing before: a Windows release asset, `install.ps1`, a Windows consumer proof, and any check that the launchers exist. Also in this change: the Linux asset moves from `ubuntu-latest` (binaries then needed glibc 2.39 and printed a loader warning on Ubuntu 22.04, glibc 2.35) to `ubuntu-22.04`, with a CI gate on the glibc symbol versions.
- **2026-10-16 — fgOS has no npm runtime dependency; YAML is read through one vendored parser (RUL101 (fgOS has no npm runtime dependency; every YAML parse goes through one vendored js-yaml 5.4.3 behind src/util/yaml.mjs)).** **Superseded on 2026-10-23 by RUL108 (every YAML parse goes through the native door): the one-door rule stays, the parser behind the door is now the Rust crate, the vendored file, its hash test and the upgrade procedure below are gone; the text below is kept as history.** Before this, `yaml` was the one production dependency. An installed release carried it (the release builder stages declared production dependencies), but a checkout, linked worktree or unpacked copy without `npm install` did not, so every module importing it failed to load there, and the doctor and setup paths grew their own YAML readers and "not evaluated" branches to keep loading. Decision: `package.json#dependencies` stays empty; the only YAML parser is `src/util/third-party/js-yaml.mjs`, the ESM bundle from the js-yaml 5.4.3 tarball, unmodified except a header and the dropped source-map comment line, and every parse goes through `src/util/yaml.mjs` (`parseYaml(text, { filename })`: zero documents give `null`, more than one throws, `maxAliases` 100, js-yaml's default core schema). An architecture test fails on any other import of `yaml`, `js-yaml` or the third-party file. Rejected: keeping `yaml` and making doctor tolerate its absence (what the workarounds did, and the cause of the divergence); a hand-rolled parser (a second authority for what YAML means); `vendor/` or `dist/` as the location (the repository's scout-block hook refuses those path segments, so agents could not read or review the file); 5.4.2 (a block-indentation mis-parse fixed in 5.4.3) and 5.5.0 (one day old at the time). Readers that used to skip silently now report a parse failure as a named problem with file, line and column; pinned persona text that the strict parser rejects renders through a private legacy projection so older runs resume with the same text (its removal is tracked in the backlog). Evidence: commits `8ef1baf1c` (door and vendored file), `838b044e5` (call sites), `b75c01a3f` (release and dev-host staging), `6013ca389` (dependency dropped), `f96eece77`, `b7eeb4bb6` and `26b3338a7` (readers use the parser), `f705b9c8c` (doctor checks `compiled.json`); a parity run of the old parser against the door over every tracked YAML and frontmatter document found 828 documents, 0 differences, 13 rejected by both; a cold `fgos` start costs 2 to 3 ms more (97 to 99 ms for `version`, 109 to 110 ms for `dispatch decide`); the full suite ran 7850 tests with 0 failures with release binaries present; `test/util/yaml.test.mjs` pins the vendored bytes by hash. Kept on their own paths (the src/report/frontmatter.mjs part is superseded on 2026-11-14, see the first entry of this section): src/report/frontmatter.mjs pairs `parseFrontmatter` with `renderFrontmatter` over a deliberately flat schema, so replacing only the parser would make the pair asymmetric; `distill.mjs` carries a minimal YAML reader because portable skills ship without `src/`; `domains/*/compiled.json` stays a generated projection because parsing domain YAML at import would put every verb, hook and `doctor` at the mercy of one YAML typo (doctor now checks its freshness instead). Upgrade procedure: in an empty scratch directory run `npm pack js-yaml@<version> --ignore-scripts`; compare the tarball's sha512 with `npm view js-yaml@<version> dist.integrity`; extract the `.mjs` bundle from the tarball without executing anything in it (build the path so the hook-refused segment does not appear in the command); confirm it has no import or require; diff it against the current bundle and read every changed line; re-run the parity comparison against the previous parser over the tracked YAML; replace the third-party file with the new bundle under a fresh header (source, version, integrity, license, hash); update the hash constant in `test/util/yaml.test.mjs`. js-yaml advisories are watched through the backlog, since `npm audit` no longer covers the file.
- **2026-10-17 — Instruction composition belongs to the Agent Context Engine; packaging-distribution delivers (RUL102 (one owner for composing agent instructions: the Agent Context Engine composes and selects rules, packaging-distribution only discovers, installs, renders per host and repairs)).** Before this, two documents gave the same authority to two components: `docs/platform/packaging-distribution/contracts/instruction-composition-and-projection.md` §2 named packaging-distribution owner of the composition engine and registry shape, while `docs/platform/proposals/documentation-system-unification.md` §4.7.2-4.7.3 put the Instruction Composer in the Agent Context Engine and said packaging-distribution "does not decide semantic composition". Left as is, a future Agent Context Engine would be built beside `src/setup/instruction-composition.mjs`, giving two composers and two orderings of the same rules. Owner decision: composing and selecting rules (kind order, override, conflict, per-task selection, per-host budget, progressive disclosure) has one owner, the Agent Context Engine; packaging-distribution keeps delivery (source discovery and install, per-host render adapters, projection ledger, doctor repair). Two delivery moments follow: static delivery, where packaging-distribution asks the engine for each host's effective set when sources change or at setup/install/upgrade and renders it to files; and per-task delivery, where the runner asks the engine for a context packet that goes into the worker brief, with no file written. The engine knows no host or file. Rejected: packaging-distribution keeping composition and also absorbing budgets and per-task selection (it would grow a content-deciding role inside an install/delivery component). Weight guard: no new component now; the existing code in the retired Node `src/setup/instruction-registry.mjs` and `src/setup/instruction-composition.mjs` (last at `67a65c32a`) is the engine's seed and moves to its own module only when the first budget/tiering slice lands, in the same change, never kept in two places. Evidence and reasoning: `plans/reports/research-261016-1118-agent-code-quality-guardrails.md` sections 2d and 6.

#### Edge Cases Settled

- The reproducible addon digest check for `x86_64-pc-windows-msvc` holds for
  one pinned toolchain (full version 14.44.35207 is pinned; 14.52.37025 was serviced in place from link.exe 14.52.37029 to 14.52.37032 between runner images 20261207.335 and 20261213.340, which alone made the shipped and independent addons differ, in the Rich header and the derived PE fields). When a runner image drops the pinned toolset or SDK,
  both Windows jobs fail by name, and someone changes the one value
  `MSVC_TOOLSET_VERSION` or `WINDOWS_SDK_VERSION` in
  `.github/workflows/release-assets.yml` (the `env` block at the top).

- A package marked as not intended for public registry publication can still
  be installed directly from its GitHub repository — that restriction only
  blocks publishing to a public registry, not this installation path.
- The CLI entry point `fgos` is executable immediately after install.
- Calling `fgos` (via the dev checkout shell helper) from
  inside a linked git worktree of this repository always runs the MAIN
  checkout's entry point, never that worktree's own local copy — accepted
  as-is for this mechanism, not treated as a defect.
- A package manager whose own policy blocks lifecycle scripts for
  git-hosted dependencies (e.g. pnpm 10+'s `allowBuilds`) never blocks
  installing this package, because this package's install never declares a
  lifecycle script in the first place (per str88-fgos-pnpm-lifecycle) —
  there is nothing for that policy to approve or refuse.
- `fgos doctor --fix` run a second time with nothing new to do reports that
  plainly rather than silently repeating (or silently no-oping without
  saying so).
- `fgos doctor`'s `config-not-stale` check on a machine where `fgos init`
  was never run reports "not configured yet", not an error and not a
  silently-created file.
- A release tree staged for `fgctl` (`scripts/build-rust-distribution.mjs`)
  carries the legacy-node payload TOGETHER WITH its production dependencies
  (the package's `dependencies` and theirs), copied next to the sources, so
  every verb runs from the installed release alone. Before this, the staged
  tree held no dependencies and any verb that loads one (`fgos workflow`,
  found when dogfooding a project that had run `fgctl init`) failed with a
  missing-package error while `fgos version` and `fgos doctor` still passed.
  A dependency that is not installed when the tree is built fails the build
  instead of thinning the payload; two installed copies of one name are
  refused. The external-consumer CI step runs a dependency-loading verb for
  this reason, because `version` never imports one.
- An agent in a project with no `bin/` (only the installed `fgos`) finds how
  to run anything from `fgos --help --json` and `fgos <verb> [<sub>] --help
  --json`. The host answers every help form itself, from the verb manifest
  generated from `COMMAND_REGISTRY` (`packages/host-runtime/contracts/command-manifest.json`,
  embedded by `apps/fgos/src/help.rs`), with no Node process: help is not a
  route, and the route table carries no `--help` or `-h` selector; every other
  leading option has no route and exits 4. An exact `--help`/`-h` token anywhere
  after a verb, native verbs included, prints that verb's manifest entry
  instead of running it. `node bin/fgos.mjs --help` renders nothing: it forwards
  to the host, or exits 4 with a pointer to the installed `fgos` when no host
  is found. `fgos version` lists verbs only.

#### Open Gaps

(none — coverage is full for the mechanisms this feature adds. `fgos doctor
--fix` now exists for real, per RUL11 (doctor --fix exists and is real, runs every registered fix) above — its own further extension
(which checks eventually get a registered fix) is ordinary registry growth,
tracked per-module, not a gap in this spec.)

Specified by RUL13 (customer customization lives in one tracked workspace folder) but not built yet: the `fgctl init` skeleton and README, and routing the unit-level and capability-level `persona:` names through the same three-tier lookup (only `--seats @name` uses it today; those names are still read from `core/agents` of the working project in `renderPersonaSection`, `src/runner/dispatch/assignment.mjs`). How an extension declares its root is undefined: no extension loader exists, only the domain layer. (retired; last at `85760c6f2`)

#### Visuals

Not applicable — no screen; this is a command-line install flow.

#### Pointers (implementation)

- `repo/package.json` — `version` and `files`: the entries the release
  builder stages as the source payload. There is no npm install channel:
  installs go through fgctl.
- `repo/README.md` — `## Install` section states the exact command for users.
- `repo/test/install-packaging.test.mjs` — the `files` declaration ships the
  rendered skills and never the per-machine hook files. Its npm pack ->
  install -g proof retired with the npm channel.
- `docs/platform/coexistence/spec.md` — what happens after install, at `fgos init` time.
- `repo/scripts/fgos-shell-integration.sh` — the dev checkout shell helper;
  defines the `fgos` shell function, resolving the checkout
  root from the `.git`/gitdir/commondir layout on disk without a Git child
  (worktree-aware, so linked worktrees resolve the main checkout).
- `repo/test/scripts/fgos-shell-integration.test.mjs` — real-git-checkout
  proof: repo-root resolution, linked-worktree resolution, and the
  no-git-repo error path, for both functions.
- `repo/README.md` — "Dev shell helpers" note under `## Install` links the
  helper file with one-line sourcing instructions; the "Contributing" note
  documents the manual `npm run setup:hooks` command.
- `repo/package.json` — `scripts["setup:hooks"]` runs the same command the
  automatic `prepare` script used to run; `scripts.prepare` no longer
  exists.
- `repo/scripts/install-git-hooks.mjs` — the contributor hooks setup logic
  itself, unchanged; only its trigger moved from automatic to manual.
- `repo/test/scripts/install-git-hooks.test.mjs` — includes the regression
  case asserting `package.json` has no `prepare` key and does have
  `setup:hooks`.
- `repo/apps/fgos/src/wiring/wire_agents.rs` — the opt-in `fgos wire-agents`: the
  only code that changes a person's own agent config (RUL111 (fgOS changes a person's own agent config only through the opt-in `fgos wire-agents`)).
- `repo/packages/distribution/rust/src/rc_lines.rs` — bash/zsh rc-file detection
  only (`fgos uninstall` names the fgOS lines it never edits; the writer is gone).
- `repo/packages/distribution/contracts/doctor-registry.v1.json`,
  `repo/packages/distribution/rust/src/doctor.rs`,
  `repo/apps/fgos/src/wiring/doctor/` — `fgos doctor`'s registry, engine and
  row adapters (Data Dictionary #7); `repo/src/setup/doctor-bridge.mjs` and
  `repo/src/setup/registrations.mjs` hold the bodies of bridged rows.
- `repo/apps/fgos/src/wiring/{init,uninstall,wire_agents}.rs` — the other
  packaging verbs in the host.
- `repo/src/cli/command-registry.mjs` — the `doctor`, `init`, `uninstall` and
  `wire-agents` manifest entries (`native: true`).
- `repo/packages/component-authority/model/` — layer registration for the
  `src/setup/*.mjs` files that remain.
- `repo/test/setup/*.test.mjs` — unit and real-CLI proof for all of the
  above.
