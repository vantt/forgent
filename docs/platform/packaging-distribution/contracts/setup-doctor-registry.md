# Contract: Setup Doctor Registry

```txt
Document type: Contract
Audience: Maintainer, implementation agent, reviewer
Purpose: Define the doctor/fix registry contract used by packaging-distribution (the retired `fgos setup` is a history line in section 4)
Design status: Draft
Implementation status: Implemented
Canonical: Yes, after review
Owner: Platform documentation
Source type: Promoted from docs/specs/distribution.md and src/setup/**
Last reviewed: 2026-11-16
Related:
- packages/distribution/contracts/doctor-registry.v1.json
- packages/distribution/rust/src/doctor.rs
- apps/fgos/src/wiring/doctor/
- test/setup/doctor-registry.test.mjs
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

The doctor/fix registry is the extension point for environment readiness: whether fgOS can run correctly on this machine and in this project (RUL109 of the spec). It is not an incident console and not a linter of the fgOS repository; section 3 says where those judgments live. Modules register checks and fixes instead of adding one-off repair logic. Config defaults are not registered: the standard (`core/config-standard`) holds every default and the schemas (`core/config-schema`) every shape rule, read through the config door.

There is no `fgos setup` (12f8a187a) verb (retired, section 4). `fgctl init` is the one-command workspace onboarding orchestrator; after activation it invokes active local `fgos init`, `fgos doctor --fix`, and `fgos doctor --json`; the last result is the closing block on stdout: `Ready` and one runnable next step with exit 0 when `ok`, otherwise a numbered list of the failing checks with their fixes and exit 2, the table's `precondition` (the release stays activated). `fgos init` also gives the project and the machine their header-only `config.yaml`. `fgos init` also creates and trusts the repository's Git WAL (the call the `git-wal-dir` fix makes, so a fresh project's first doctor finds the journal ready) and then recovers interrupted Git operations as its last, fail-safe steps, through the function `fgos git recover` runs. Legacy shell/global integration remains compatibility behavior under the explicit deprecated fallback window: 30 calendar days after preview release publication, unless a later release decision replaces that policy.

## 2. Registry Types

The registry itself is one contract file, `packages/distribution/contracts/doctor-registry.v1.json`: every row and every fix in the order doctor runs them, with its description, its `owner` (`rust:<component>`) and, for a fix, the rows it `repairs`. The Rust doctor engine (`packages/distribution/rust/src/doctor.rs`) runs it in the host, and the host has one in-process adapter per row and fix; doctor starts no Node.

| Body registry (Node, bridged rows only) | Function | Meaning |
| --- | --- | --- |
| Check | `registerCheck` | The body of a row the registry gives to `bridge:<step>`, keyed by its id. |
| Fix | `registerFix` | The body of a fix the registry gives to `bridge:<step>`. |

The `store` section's standard values (`seal.intervalSec`, `sync.intervalSec`, `remote`) live in `core/config-standard/store.yaml` with its shape in `core/config-schema/store.schema.yaml`; `fgos-config` (`packages/config/rust/src/store.rs`) reads them, and `packages/config/rust/tests/store_section.rs` pins its defaults to the standard. A malformed value fails every Store doctor row with `store-config: invalid <key>`. The `store.remote` default (`origin`) is the standard's; the `git-repository-config` check diagnoses obsolete exact legacy mappings on the configured remote and on historical `origin`, and the `git-publication-refspecs` fix repairs them.

A fix repairs the row with its own id; the registry's `repairs` names the rows it repairs when their ids differ (the Git WAL fix repairs `git-operation-journal`, the fetch-mapping fix `git-repository-config`, a config fix the config rows whose contract row names it). The `git-common-dir-identity` fix lists its own row and both of those, so `fgos doctor --fix --only git-common-dir-identity` judges all three; it changes the identity record only when the identity row fails for a reason it can repair, and like every Git fix it may also prepare the driver directories.

The registries are independent. A module may register only a check, only a fix, or both. The rows over the config files (`config-*`, and `gateway-token-configured` for the machine files) are judged in process by the host's doctor (`apps/fgos/src/wiring/doctor/config.rs`) from the config crate's `doctor-rows.v1.json` contract.

## 3. Doctor Contract

`fgos doctor`:

- runs registered checks;
- reports each row as `{id, description, passed, status, message, fix?, detail?, elapsedMs}`; `elapsedMs` is the whole milliseconds the row took where it ran (the host for a native row, the Node rows bridge for a bridged one; the first row of a group that shares a fact pays for reading it), and 0 for a row whose owner could not judge it; `detail` is an optional JSON value that holds the facts behind the row's one-sentence `message` (for example the versions and floor behind a compatibility failure) and appears only in `fgos doctor --json`;
- gives each row a `status`: `fail` when `passed` is false, `warn` for a passing row whose message opens with `warning:`, `skip` for a row that says `status: 'skip'` itself (nothing to judge here, with its reason in the message), otherwise `ok`. `passed` stays for existing readers and is false exactly when `status` is `fail`;
- gives each failing row a `fix`: the command that repairs it (`fgos doctor --fix` when a registered fix repairs that row, or the row's own command), or `null` when only a person can repair it and the message says how. A skipping row may carry the `fix` that would make it apply (a row result names its own command `fixCommand`; the report calls it `fix`);
- reports at the top level `ok` (no row has status `fail`) and `next[]` (the failing rows' fix commands, each once, in registry order), so an agent loops `fgos doctor --fix`, then `fgos doctor --json`, until `ok` without reading the exit code, which stays 0 (`--strict` exits 1 when `ok` is false);
- does not write files by default, and in a repository with no fgOS setup writes nothing at all (no `.fgos`) and starts no lifecycle child (the Store trigger); the rows of the layers still written in Node run in the one bounded Node rows bridge until the step that owns each layer moves them (`bridge:<step>` in the registry);
- should tell the user what command or fix path applies when a check fails; in a project with no ready activation record a failing row points to `fgctl init` (activation comes first), not to `fgos doctor --fix`;
- answers readiness only. A live incident is read and repaired through its component's own verb; doctor keeps at most one read-only pointer row for it (below).

`--fix` runs readiness fixes only: no registered fix repairs an incident. `--fix --only <fix-id>` (repeatable) runs just the named fixes and then judges only the rows the named fixes repair (each fix's `repairs`, group-expanded; for a hook fix that is its own id), so `checks`, `ok`, `--strict` and `next` follow from those rows and an owner none of them belongs to is never called; without `--only` every row is judged.

### Scope

Every registry row names one `scope`, and a row without one is refused when the registry is read. The report carries it on each row.

| Scope | The row judges | Examples |
| --- | --- | --- |
| `release` | What a release itself can break: host binary, activation, routes, hooks, state layout, the capabilities and Workflow units it ships, config shape and migration | `rust-host-binary-present`, `run-supervisor-route`, `git-operation-journal`, `seat-binding-dry-bind`, `confinement-blind-read`, `config-schema` |
| `machine` | This machine's environment and incident pointers, which no release repairs | `bwrap-available`, `provider-capacity-state`, `credential-copies-retained`, the scheduler timer, `git-incidents`, `config-global-permissions` |
| `project` | The project's own definitions and data | `tier-fallback`, `executor-confinement`, `config-comment-missing-why` |

`fgos doctor` reports every row whatever its scope, and its `ok`, `next` and `--strict` are unchanged. The scope only decides what stops a release: the closing step of `fgctl init`, `upgrade` and `repair` (so a release run's apply step) fails with exit 2 only when a `release` row fails. A failing `machine` or `project` row is named in one `Note:` line of the closing block. A group (the `config` group) names one scope and may override it per row with `rowScopes`, keyed by the group contract's row id. Only a report row that says `machine` or `project` is exempt: a row with no scope (a doctor older than the field) or a scope this release does not know counts as `release`, so an older or newer doctor keeps the stricter behaviour. A new row picks its scope by asking whether a release can make it fail.

### Pointer rows

A pointer row reads one component's incident count and names the verb that shows and settles it ("N open; run `<verb>`"). It passes with a `warning:` message, writes nothing and has no fix. It reads facts a readiness row already read in the same run (`createDoctorRun().once`) or costs at most 250 ms, and all pointers together at most one second; a dearer count is left out and the row prints "run `<verb>`". `mailbox-hook` is the measured exception (about 0.6 to 0.9 s on fg-server2): it asks `fgos mailbox status` for the record verdict because that verdict can fail the row. Doctor `--strict` therefore stays green over open incidents.

| Pointer row | Names | Fails when |
| --- | --- | --- |
| `backlog-print` | `fgos backlog print` | never |
| `git-incidents` | `fgos git status`, `fgos git recover` | never |
| `store-incidents` | `fgos store status` | never |
| `lock-holders` | `fgos lock-status` | never |
| `machine-pressure-readable` | `fgos presence measure` | never |
| `run-attempts-stuck` | the next `fgos run` (adopts), `fgos dispatch recover` | never |
| `session-rotation-orphans` | the lineage's next `fgos session rotate` or `session answered` (resolves a proven-dead executor) | never |
| `terminal-allocations` | `fgos dispatch inspect --terminal` | never |
| `mailbox-hook` | `fgos mailbox status` | the record is unreadable or untrusted |
| `session-keep-declared` | `fgos dispatch probe-session <executorId>` (never run by doctor: it starts a seat) | never |
| `observe-write-health` | `fgos metrics query --kind fgos.observe.health` | never |
| `workflow-case-bindings` | `fgos workflow status <case>` (the owning case's `advance` hold settles a record) | never |
| `observe-friction-migrated` | `fgos friction migrate --to-records` | never |
| `semantic-search-index` | `fgos search-space status` (one row for the index of every search space; it counts the spaces whose index exists and is not ready, and passes when the project has no index yet) | never |
| `choice-model-configured` | the `choose` verb (the model that answers it is off until its two secrets resolve; the row names the unresolved ones and passes either way) | never |

The two failing exceptions are owner decision 65 (2b) cases: a person must look at them before anything else is trusted. The Work data-drift rows and the `workflow-case-bindings` row are not yet in this form; the Work lane owns that change.

### Owning proofs and verbs outside doctor

Rules about the fgOS repository's own files are not doctor rows: doctor answers
whether fgOS can run on this machine and in this project, and a repo-rule
failure says nothing about that. Each lives in the test that owns it, run by
`npm test` and CI:

| Judgment | Owning proof |
| --- | --- |
| The committed end-user docs index lists exactly the docs on disk | `test/scripts/doc-health.test.mjs` |
| The committed decisions index is a fixpoint of its generator | `test/scripts/doc-health.test.mjs` |
| No repeated backlog id, `D-ADR` title clash or decision file number | `test/scripts/doc-health.test.mjs` (body: `scripts/identity-ids-unique.mjs`) |
| The install tag `README.md` pins exists | `test/scripts/doc-health.test.mjs` |
| The tracked instruction projections are current (regenerated by `npm run build:skills`) | `test/setup/instruction-projections.test.mjs` |
| The checkout has no Git spawn outside the driver | `test/setup/git-mutation-census.test.mjs` |
| The source repository conforms to the packaged naming and placement rules | `test/scripts/convention-conformance.test.mjs` (body: `scripts/convention-conformance.mjs`) |
| `CHANGELOG.md` has entries to release | `scripts/prepare-release.mjs`, `test/scripts/prepare-release.test.mjs` |
| The definitions a release ships (task specs, domain registry, agent types, operation prompt templates, workflow operations) are valid | `test/setup/packaged-definitions.test.mjs`; doctor judges only the tiers a project supplies |
| Host and Node agree on which run directories are admissible | the shared run-layout fixture: `packages/execution/engine/tests/assignment.rs` (`the_assignment_tree_lists_run_directories_and_stops_at_every_barrier`, `the_node_era_corpus_is_listed_and_found_by_run_id_as_node_did`), `packages/run-result/rust/tests/layout_fixture.rs`, and the Observe crate's `metrics coverage` accounting |

A project refreshes its end-user docs index and decisions index with
`fgos docs-index` and `fgos decision-index`; doctor no longer regenerates them.
The knowledge registry lints are read with `fgos knowledge status` (`findings`).

`active-release-matches-checkout` compares a source checkout's Node payload
working-tree bytes with its own activated manifest, using the release builder's
source enumeration. It reports changed, missing and extra source files, excludes
staged production dependencies, and does not certify Rust host freshness.
Outside source checkouts, without activation, with a same-checkout development
manifest, or in a linked worktree whose activation belongs to main, it reports
a reasoned skip. Unsafe paths and unreadable inputs fail this check rather than
throwing out the whole doctor run. It is read-only, with no registered fix:
`npm run fgos:dev -- <verb>` runs working-tree code; build/stage/upgrade updates
plain `fgos`. Diagnosis never changes the activation implicitly.
Inside a release run (`FGOS_RELEASE_STAGED_CHECK`, set on apply, probe and
rollback) the trunk may have moved since the payload was staged: a difference
that the manifest's `sourceRevision`, a commit `HEAD` contains, explains is not
drift. A payload that differs from that commit still fails.

`activation-matches-pin` compares the activation's `artifactDigest` with the
committed `.fgos/distribution.json` pin and warns, never fails or repairs, when
they differ: a machine may run ahead of the pin on purpose, and the warning shows
the override reason (`fgctl init --override-pin`) or `none`. The line is
`active <digest12> != pin <digest12> (override: <reason|none>)`, the same one
`fgctl status` and `fgctl verify` print, and `pin_drift` in
`packages/distribution/rust/src/init.rs` and the row are tested against one
golden (`packages/distribution/rust/tests/goldens/pin-drift-cases.json`). It
skips without a pin or an activation. The pin moves at each official release
(`docs/knowledge/how-to-cut-a-fgos-release-tag/cut-a-fgos-release-tag.md`).

`fgos doctor --fix`:

- runs every registered fix;
- reports fix results;
- then reports checks.

## 4. Retired fgos setup

`fgos setup` (12f8a187a) was retired on 2026-11-16 (program step S4): it answers "unknown verb" (exit 4) like any unknown verb, and `fgos setup --help` and `fgos setup --pretty` do too. The condition this section used to carry, the 30-day preview fallback window, ended on 2026-10-18. With the verb went the shell-rc source line it wrote, the retired runner-config conversion, its copy of the release's skills into a project, and the doctor row `shell-integration-sourced`. Onboard a project with `fgctl init`; repair it with `fgos doctor --fix`. Existing rc lines keep working (the integration script still ships) and `fgos uninstall` names them. History: packaging spec "Lịch sử quyết định", 2026-11-16.

## 5. Config Merge Contract

Config merge is fill-missing-only:

- customized values are not overwritten;
- nested object defaults fill missing keys;
- arrays are added wholesale only when missing;
- project config wins over global config for matching keys;
- missing global config is not an error.

## 6. Ownership Boundary

Doctor/fix paths may repair environment readiness only; an incident is repaired by its component's own verb (RUL109). They must not silently select a different runtime identity when a workspace activation is present. Runtime selection belongs to `fgctl` and workspace activation records.

## 7. Implementation Evidence

| Claim | Evidence |
| --- | --- |
| One registry lists every row and fix with its owner, and the host has exactly one adapter per entry | `packages/distribution/contracts/doctor-registry.v1.json`, `apps/fgos/src/wiring/doctor/mod.rs` (exact-set test) and `test/setup/doctor-registry.test.mjs` |
| The engine derives status, `ok`, `next`, fix sequencing and `--strict` | `packages/distribution/rust/src/doctor.rs` unit tests |
| Doctor default path is read-only and starts no lifecycle child | `apps/fgos/tests/cli_tests.rs` |
| Doctor fix runs registered fixes in registry order, then judges the rows | `packages/distribution/rust/src/doctor.rs` unit tests |
| Doctor starts no Node child, with or without Node on PATH | `apps/fgos/tests/cli_tests.rs` (`doctor_starts_no_node_child`, `doctor_without_node_judges_every_row_in_the_host_and_names_no_node`) |
| Project config overrides global config | `src/config/global-config.mjs` (deleted in 38361f01d), `test/config/global-config.test.mjs` (deleted in 38361f01d) |

## 8. Open Follow-Up

The exact list of registered checks/fixes changes over time. This contract should avoid carrying a stale giant list; generated registry reports or verification docs should carry snapshots when needed.

## Registered inventory

The registry file `packages/distribution/contracts/doctor-registry.v1.json` is the inventory of record (rows and fixes in run order, each with its owner); the lists below are a snapshot checked against it by `test/setup/doctor-registry.test.mjs`, and the legacy distribution Data Dictionary is a historical projection.

The registry has 130 checks and 35 fixes, all judged and run by the host.


Today's registered checks: `allocator-policy`, `config-old-store-section`, `outside-instruction-text`, `activation-matches-pin`, `active-release-matches-checkout`, `agent-cli-project-trusted`, `agent-hooks-not-duplicated` (a warning that passes when only another tool's hook is repeated; fails for an extra copy of an fgOS hook, which its fix removes), `agent-shell-pinned`, `agent-type-names-unique`, `agy-hook-wired`, `agy-permissions-configured`, `agy-sub-homes-configured`, `blind-steps-use-proven-pools`, `bwrap-available`, `capability-serves-valid`, `claude-plugin-marketplace`, `cli-version-visible`, `codex-hook-wired`, `compile-cache-tool` (report only: when the global-only verify.compileCache is not off and a check of the project asks for the cache with --compile-cache, sccache resolves on PATH and prints its version; a missing one warns, never fails, since fgos coding test run then builds without the cache and says why), `choice-model-configured`, `config-capability-taste-moved`, `config-comment-migrated-why`, `config-comment-missing-doc`, `config-comment-missing-why`, `config-doc-drift`, `config-empty-provider-accounts`, `config-format-legacy-json`, `config-global-permissions`, `config-key-in-wrong-file`, `config-legacy-shadowed`, `config-migrate-backup-stale`, `config-parse`, `config-redundant-value`, `config-schema`, `config-secret-outside-private`, `config-unknown-key`, `confined-pane-accounts`, `confinement-backend-registry-readable`, `confinement-blind-read`, `confinement-bwrap-platform`, `confinement-herdr-maturity`, `confinement-orphaned-resources-reaped`, `confinement-policies-declared`, `confinement-probe-freshness`, `confinement-strict-readiness`, `credential-copies-retained`, `curl-available`, `dispatch-decide-hook-wired`, `semantic-search-index`, `semantic-search-model`, `store-incidents`, `store-legacy-layout`, `store-machine-id`, `store-open-root`, `executor-confinement`, `executor-family-unique`, `executor-profile-warnings`, `executor-skills-installed`, `gateway-token-configured`, `git-common-dir-identity` (fails when a name the store or the git journal recorded for the Git common directory no longer names it, as after a renumbered disk; judged on Linux only), `git-component-compatible`, `git-incidents`, `git-operation-journal`, `git-repository-config`, `herdr-executor-kinds`, `identity-machine-id`, `identity-machine-key`, `identity-claims-presence`, `identity-project-id`, `identity-shared-directory`, `identity-ssh-keygen`, `invocation-git-write-grants`, `payload-present`, `llm-accounts-default-login-home`, `llm-accounts-shape`, `lock-borrow-vectors`, `lock-holders`, `lock-kernel-semantics`, `backlog-print` (a pointer: warns, never fails, when the last backlog print is older than three intervals, a file is left alone or a row is not copied), `machine-pressure-readable` (a pointer: on Linux warns, never fails, when the pressure files cannot be read or the last measurement is older than 10 minutes), `mailbox-claude-accept`, `mailbox-hook`, `main-checkout-hook-wired`, `model-policy-pools`, `models-served-by-cli`, `node-version-and-git`, `non-claude-trust-stores-readable`, `observe-dir-writable`, `observe-friction-migrated`, `observe-host-resolvable`, `observe-write-health`, `omp-hook-wired`, `omp-natives-present`, `operation-prompt-templates-valid`, `pi-hook-wired`, `project-fgos-launcher`, `provider-capacity-state`, `run-attempts-stuck`, `run-supervisor-config`, `run-supervisor-route`, `runner-generated-paths`, `runner-patterns-config`, `runtime-socket-dir`, `rust-host-binary-present`, `rust-host-target-supported`, `seat-binding-dry-bind`, `session-keep-declared`, `session-rotation-orphans`, `shell-rc-source-lines-live` (warns when a shell rc file sources an fgOS integration script that no longer exists), `stranded-timer-units` (a warning, never a failure: an fgOS-marked timer unit on this machine whose project directory or binary no longer exists; unmarked units are never touched; it has a fix), `supervision-pace`, `supervisor-events-unhandled`, `systemd-user-scope`, `terminal-allocations`, `terminal-control`, `test-runner-tool`, `strace-available`, `tier-fallback`, `tool-registry-configured`, `trust-store-readable`, `machine-daemon` (whether the machine daemon pulses this project; it has a fix), `machine-daemon-linger` (Linux: warns when lingering is off; no fix), `machine-daemon-projects` (warns about listed projects that are gone or have no active release; its fix removes the first kind), `message-bus` (warns when a confirmed machine cannot be heard: the process is down, finds no tailscale or never reached it; no fix), `worker-slots-ceiling-usable`, `workflow-capabilities-configured`, `workflow-case-binding-sentinel`, `workflow-case-bindings`, `writer-identity-resolvable`, `workflow-compiled`. This list changes with the corresponding registrations`.
Today's registered fixes: `config-copy-old-store-section`, `agent-hooks-not-duplicated`, `agy-hook-wired`, `bin-discovery-cache`, `codex-hook-wired`, `config-chmod`, `config-copy-to-destination`, `config-move-capability-taste`, `config-move-under-private`, `config-refresh-docs`, `config-remove-empty-provider-accounts`, `config-remove-redundant`, `confinement-backend-registry-readable`, `confinement-orphaned-resources-reaped`, `credential-copies-retained`, `dispatch-decide-hook-wired`, `semantic-search-model-fetch`, `store-lock-dirs`, `gateway-token-configured`, `git-common-dir-identity`, `git-driver-directories`, `git-publication-refspecs`, `git-wal-dir`, `identity-machine-id`, `identity-machine-key`, `lock-dirs`, `omp-hook-wired`, `pi-hook-wired`, `project-fgos-launcher`, `runtime-socket-dir`, `stranded-timer-units`, `machine-daemon`, `machine-daemon-projects`, `workflow-case-binding-sentinel`, `workflow-compiled`. This list changes with the corresponding registrations.

No registered fix writes a person's own agent config (the Claude config dir, `~/.gemini`, `~/.codex`, `~/.omp`, `~/.pi`, `~/.agents`) or runs a `claude` command that changes Claude's state; the rows over that config (`claude-plugin-marketplace`, `agy-permissions-configured`, `mailbox-claude-accept`) only report (a missing plugin or setting warns, never fails) and name the opt-in `fgos wire-agents` (`apps/fgos/src/wiring/wire_agents.rs`), which acts only on agents present, prints every file, backs each one up as `<file>.pre-wire-agents-<time>` before writing, and never writes a permission that widens what an agent may do (packaging spec RUL111 (fgOS changes a person's own agent config only through the opt-in `fgos wire-agents`)).

The Git checks share one ABI/floor row, `git-component-compatible`, which also prints the repository layout and measured durability as information. `git-repository-config` judges the repository's transport settings and the Store mirror fetch mappings together. `git-operation-journal` judges readiness only: it refuses an unreadable or incomplete scan and a WAL error, and fails `git-fence-missing` (next step: `fgctl upgrade` for the active release) when a WAL exists without the controller activation fence. `git-incidents` is a read-only pointer that never fails and has no fix: it counts pending Git operations, native locks and a merge in progress and names `fgos git status` (which also reads worktree findings and retained Land candidates) and `fgos git recover` (which settles interrupted operations); it adds a retention warning when finished chains pile up. `git-wal-dir` initializes the trusted WAL directories; `git-driver-directories` creates or tightens only the current user’s designated fgOS root and empty driver hooks directory, canonicalizing a symlinked state root, rejecting symlinked hooks/foreign owners and leaving parents untouched; existing root chmod additionally requires canonical basename `fgos` or the driver’s own floor-record marker; Git doctor refusals name the mode/owner cause and this registered fix. The `git-publication-refspecs` fix reads the canonical Git RepositoryConfig mapping for the effective `store.remote` (project over global, default `origin`), installs missing wildcard mirror mappings and replaces the obsolete exact legacy line using RepositoryConfig under repo-config 80, preserving user configuration and recording the effective remote URL. `store` registers `store.remote` with default `origin`; obsolete exact origin mappings are also repaired when a different remote is configured. Reserved legacy-suffix mirrors are reported for manual cleanup. A missing addon makes the checks fail and fixes report a refusal without aborting unrelated setup fixes. The durability line of `git-component-compatible` reports the process-crash/fsync contract without certifying stable media.

`git-repository-config` reports repository-local transport settings that Publication/Remote refuse, using Rust’s scope-based admission policy. For actions/checkout credentials, use `persist-credentials: false`, remove the repo-local `http.<url>.extraheader`, and configure a trusted global credential helper or `GIT_CONFIG_GLOBAL`-level setting. The check is read-only, reports keys without credential values, and has no automatic credential migration.

## Retained Distribution Source Detail

Distribution rules and recorded decisions are retained below; the area specification is `docs/platform/packaging-distribution/spec.md`.

##### Contributor hooks setup

- **Blocked when:** never — this is an explicit command a contributor runs
  themselves; it always runs when invoked.
- **What changes:** running the setup command wires up this repository's
  pre-commit hook for the person who just cloned it. It is never triggered
  automatically by any package manager's install step (per str88-fgos-pnpm-lifecycle)
  — a contributor runs it once, by hand, after cloning.
- **Side effects:** none beyond the local git config change; nothing is
  installed and no network access happens.
- **Afterwards:** the contributor's local clone has the pre-commit hook
  wired up, identically to what used to happen automatically. Someone who
  never runs this command simply does not get the local hook — this is a
  one-time manual step for contributors, not a requirement for installing
  or running `fgos` itself.
- In fgOS source checkouts, the hook refuses newly staged root files that the
  Convention `root-file` rules (`packages/convention/contracts/convention.rules.v1.json`)
  do not admit, asking the activated host in one `convention classify` call,
  including linked worktrees and `fgw/*` branches; with no host, or a host that
  predates the root rules, a new root file is refused. Existing root
  modifications/deletions remain permitted. Root rule changes must land
  separately on main before root additions use them; the index cannot authorize
  itself. Merge commits skip this root guard; the `.fgos` deletion and worker
  guards accept only a staged entry equal to the merge parent's where that
  parent changed it since the merge base, and no other data-loss guard is
  skipped. `main-checkout-hook-wired` diagnoses wiring from RepositoryConfig's report (`wired`), and applies only to a project whose `.githooks/pre-commit` is fgOS's own guard; its remedy is `npm run setup:hooks`.
- In fgOS source checkouts, the hook sends newly staged, copied, or renamed
  Markdown files directly under `plans/reports/` and `plans/journals/` to the
  native Convention checker, along with new/copied/renamed paths under `docs/`.
  Native block-posture documentation violations refuse the commit; naming
  violations warn. Unavailable, old, or failed hosts warn and pass-skip. Nested
  evidence and per-plan `reports/` directories remain outside the naming scope.

##### Setup

> **Retired 2026-11-16.** `fgos setup` (12f8a187a) no longer exists (section 4). The scenario below is kept as the history of what it did; the doctor's fixes and `fgctl init` now carry the parts that survive (lock directories, config files, hooks). The shell-rc source line, the skill copy into a project and the runner-config conversion ended with it.

- **Blocked when:** never — running `fgos setup` (retired in 12f8a187a) always attempts its work;
  a shell profile that does not exist is simply skipped rather than
  refused.
- **What changes:** for every shell profile the caller actually has (bash's
  and/or zsh's, whichever exist), the shell helper's source line is added
  if not already present — never duplicated on a repeat run. Each of the local project config file and the global config file (`~/.fgos/config.yaml`, row 5b) is created as a header-only file when neither it nor a legacy `config.json` exists (`init` of the Config component); `fgos setup` (12f8a187a) writes no default into either, because the standard supplies every value, and a file that exists is left untouched. The lock directories of row 5g are created when missing:
  `<lockRoot>` and `<fgosDir>/locks`, both mode 0700, an existing one tightened to it (the `lock-dirs` fix);
  `<stateRoot>/terminal` is not set up here: the
  terminal allocation store creates it with mode 0700 on first use.
  The release's skills are copied into the project's `.agents/skills` and
  their `.claude/skills` wrappers regenerated, except that a project file is
  kept as it is when it is tracked with uncommitted changes since HEAD, or
  when its skill's `SKILL.md` declares a newer `version` than the release's
  copy; untracked and clean tracked files are still refreshed. Each kept
  file is named in the setup output (a failed check line). A checkout that
  is the release's own source regenerates its wrappers without this guard.
- **Side effects:** the caller's own shell profile file(s), local project
  config file, global config file (`~/.fgos/config.yaml`), and the two lock
  directories may be created or modified; nothing outside the caller's own
  environment is touched, and no network access happens.
- **Afterwards:** the caller sees exactly what changed — which profile
  file(s) gained the source line (or already had it), which project config
  settings were newly added (or that none were needed), and which global
  config settings were newly added (or that none were needed, or that the
  global file was just created). Nothing is done silently; running `fgos
  setup` again when everything is already current reports that plainly,
  without repeating any change.

##### Doctor

- **Blocked when:** never — `fgos doctor` always runs every check and
  reports the result; it never fails the invocation itself, only reports
  individual checks as passing or not. Exit stays 0 because `fgctl
  init|upgrade|repair` run it as their tail and mark the install degraded on
  a non-zero exit; `--strict` is the opt-in that exits 1 when any check fails.
- **What changes:** nothing — this is a read-only diagnostic. It never
  writes a config file, never modifies a shell profile, and never installs
  anything, even when a check reports a problem (`config-not-stale`
  failing on a missing config file reports that plainly rather than
  creating one).
- **Side effects:** none.
- **Afterwards:** the caller sees each named check (Data Dictionary #7) and
  whether it passed, including enough detail to know what to do next (e.g.
  which config settings are missing, or the command that repairs them,
  `fgos doctor --fix`).
