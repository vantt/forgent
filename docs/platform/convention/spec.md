# Convention Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent, tool author
Purpose: Define the executable source of truth for fgOS names and repository-relative placement
Design status: Accepted
Canonical: Yes
Owner: Convention component
Source: packages/convention/rust
Contracts: packages/convention/contracts/
Last reviewed: 2026-12-14
Related:
- docs/platform/component-boundary.md
- docs/platform/host-invocation-routing/contracts/operation-catalog.md
- docs/platform/work-state/contracts/cli-io-contract.md
Implementation: Implemented
Provenance: Existing convention specification and its Related references; metadata completed for this scope
Writer type: Original writer attribution not recorded; retained source provenance
Canonical for: The stated document scope; source implementation limits remain explicit
Use this when: Define the executable source of truth for fgOS names and repository-relative placement
Do not use this for: Authority beyond the declared scope or implementation truth without the cited verification
Supersedes: The mapped source location; source provenance is retained
Superseded by: None recorded
```

## 1. Purpose and admission rule

Convention owns executable rules that **generate**, **resolve**, or **check** a name or repository-relative path. A proposed rule enters this component only when it can be expressed as one of those deterministic operations and backed by golden cases for generation or resolution plus checking.

Convention is not a general utility package. It does not own generic formatting, string helpers, content inspection, link or anchor checks, cross-file graph checks, or stateful allocation. A deterministic format used by a state owner may become a later convention kind; allocation and uniqueness remain with that state owner.

The first implementation exposes one native Rust operation, `convention.query`, through:

- `fgos convention name`
- `fgos convention path`
- `fgos convention check`
- `fgos convention classify`

The CLI presenter owns the public `fgos.v1` envelope. The component returns typed outcomes and named provider errors.

## 2. Ownership boundary

### Owns

- Versioned rule data in `packages/convention/contracts/convention.rules.v1.json`.
- Versioned request/outcome contract and golden cases in `packages/convention/contracts/`.
- Deterministic generation of canonical names and paths for registered kinds.
- Pure checking of caller-supplied repository-relative paths.
- Bounded filesystem enumeration for `check --all` under rule-declared scopes.
- Pure path classification for rule shapes supported by schema v1.
- The declaration of the build directories fgOS creates (section 3.4).

### Must not own

- `.fgos` storage-root resolution; `src/runner/paths.mjs` (deleted after b9912669cd) remains its owner until Rust owns those callers.
- Fixed artifacts inside a run directory, including `report-<N>.md`; Execution/run-result owns them.
- Stateful id or sequence allocation, including decision ids.
- Plan-directory creation or naming behavior of external `ak plan create`; Convention checks compatible output but does not replace that tool.
- AgentKit/ClaudeKit `## Naming` prompt blocks or any external kit implementation.
- Document body, frontmatter, metadata, links, anchors, duplicate prose, or cross-file graph health; the documentation check (`fgos doc check`) owns those body/graph concerns.
- Project-overlay discovery or loading while Q13 remains open.

No source trait or `apps/fgos/src/wiring/` module is required: Convention reads no work-state, run-result, or other component state.

## 3. Rule model

`convention.rules.v1.json` is the only source for kind names, templates, accepted compatibility forms, locations, scopes, postures, and violation codes. Rust embeds it with `include_str!`. Node clients, hooks, doctor checks, and agent instructions must not duplicate templates, kinds, or directories.

Every rule has a stable `id`, one `kind`, exactly one `shape`, a `posture`, and a `scope`:

- `shape`: `name-template | placement-glob`; any other value fails rule loading with `invalid-rule-shape`.
- `posture`: `block | warn`.
- `scope`: rule-owned repository-relative path patterns used by `check --all` and callers that filter changed paths.
- Optional documentation-reservation flags: `canonical`, `metadataExempt`, `generated`, and `requiredMetadataFields`.
- A `warn` rule may carry a per-rule `cutoff` commit. The cutoff is not global.

A kind belongs to exactly one shape.

### 3.1 `name-template`

A name template recognizes and generates one repository artifact name. The initial kinds are:

| Kind | Canonical generated name | Canonical location | Accepted compatibility forms |
|---|---|---|---|
| `report` | `{type}-{YYMMDD-HHMM}-{slug}.md` | `plans/reports/` | Canonical form with optional `-report` suffix before `.md`; an external `GH-<n>` type prefix is accepted by `check` |
| `plan` | `{YYMMDD-HHMM}-{slug}` | direct child directory of `plans/`, containing `plan.md` and `phase-NN-<name>.md` | Directory names emitted by `ak plan create` that satisfy the timestamp and slug rules |
| `discussion` | `{id}-{slug}/DISCUSSION.md` | `plans/discussions/` (a directory per discussion: `DISCUSSION.md`, optional `QUESTIONS.md`) | none. The placement of `plans/discussions/ds-<id>-<topic>/` is owned by kind `discussion` itself |
| `backlog-item` | `{id}-{slug}.md` | `plans/backlog/` and `plans/backlog-archive/` | `legacy-backlog-name`: `STR<digits>[one lowercase letter]-<slug>.md` and `p-<8 hex>-<slug>.md`. It applies under both roots because legacy names in `plans/backlog/` predate the cutoff and the work-item door mints only `p-<10 base32>` ids |
| `journal` | `journal-{YYMMDD-HHMM}-{slug}.md` | `plans/journals/` | Existing external-tool form `{YYYY-MM-DD}-{slug}.md`; `docs/journals/` is reported as informational `wrong-location`, not migrated by this plan |

Canonical generation never emits a compatibility form.

`type` is an open vocabulary, not an enum. Canonical input must normalize to lowercase ASCII segments separated by single `-`; the compatibility checker additionally accepts the external `GH-<n>` form. The parser identifies the timestamp structurally rather than maintaining a type list.

A slug is normalized by lowercasing ASCII, replacing each run outside `[a-z0-9]` with `-`, collapsing repeated `-`, and trimming leading/trailing `-`. No transliteration or Unicode-normalization dependency is added. Empty output is `invalid-slug`.

### 3.2 Documentation placement rules

Schema v1 installs the cutover documentation placement policy as path-only rules. A kind may have multiple placement rows, all with the same shape. A placement rule contains:

- a slash-separated repository-relative glob;
- named single-segment placeholders written `<name>`, also within a segment such as `<name>-rollout-plan.md`;
- `*` for one path segment and `**` for zero or more complete path segments;
- `cardinality: singleton | collection`;
- `scope`, `posture`, and the optional documentation flags above.

Literal segments outrank placeholders, placeholders outrank `*`, and `*` outranks `**`. If equal-specificity rules match the same path, rule loading fails as ambiguous rather than depending on declaration order.

The packaged rows implement the constitution’s minimum placements. Its one-or-more `**` is encoded as `**/<file>` in Convention’s zero-or-more grammar; literal collection-index refinements preserve the constitution’s README ownership under Convention’s literal-first specificity.

`forbidden: true` emits `forbidden-placement` with the rule’s `posture`. Retired specs, architect and decision roots block every new path regardless of extension; the more specific generated `docs/decisions/index.md` row stays admitted as the generated decision-index exception. A forbidden catch-all rejects unplaced platform files; specific constitution rows admit valid paths. `system/` and `areas/` containers remain forbidden. No body or metadata inspection occurs here.

The repository root has its own placement rows. Kind `root-file` holds one `singleton` row per file admitted at the root (`.gitattributes`, `.gitignore`, `AGENTS.md`, `CHANGELOG.md`, `CLAUDE.md`, `Cargo.lock`, `Cargo.toml`, `LICENSE`, `README.md`, `clippy.toml`, `install.sh`, `package-lock.json`, `package.json`, `rust-toolchain.toml`, `rustfmt.toml`), and kind `unplaced-root` is a forbidden `block` catch-all with glob `<file>`, a single segment, so it never reaches a nested path and every literal root row outranks it. Root rows carry an empty `scope`: `check --all` walks the filesystem, where a linked worktree's `.git` file and ignored local files sit at the root, so the root is judged only for explicit paths, the newly staged root files of a commit (section 4.3). This list is the only one; the pre-commit hook keeps none.

### 3.3 Project overlay reservation — Q13 open

A future project overlay may add rules or replace packaged rules by matching `id`; an overlay rule will use the same versioned rule schema, and project entries will win over packaged entries with the same `id`. Global/project precedence must follow Packaging-Distribution, and introducing an overlay file or config key must register setup merge and doctor checks.

The overlay's location and filename are intentionally undecided (Q13). Plan B must not discover, load, merge, or enforce an overlay. Repositories outside the fgOS source tree therefore receive no packaged fgOS-specific document rules in this plan. Implementation requiring an overlay location stops at the owner gate.

### 3.4 Build directories

`buildDirectories` is a section of its own in the rules file, beside `identifiers`; it is not a rule shape, so `check` and `classify` do not see it. It declares the build directories fgOS creates, so that the code that creates one and the cleanup that frees it read one declaration. Each entry has:

- `kind`: unique in the section;
- `root`: the name of the directory the path is below (`checkout`, `worktrees`, `worktree`). Convention never resolves it; the caller does;
- `path`: relative and `/`-separated, never absolute and never with `..`; only the last segment may hold one `{name}` placeholder;
- `properties`: a map of strings that Convention stores and returns and never reads or branches on. A consumer gives a property its meaning (`budgetKey` names the config key of the cache's size budget).

The section holds no size, no free space and no list of directories that exist: those are asked of the operating system by the component that owns the data. A value that must differ per project is configuration, not convention. Directories an agent invents are not declared. Rust callers use `build_directory` and `packaged_rules().build_directories`; the loader refuses a malformed entry with `invalid-rule`. The one exception to the one-door rule of section 7 is the scripts that build the host (`buildDirectoryPath` in `scripts/lib/git-addon-stage.mjs`): they run before a host exists and read this section of the contract file.

The `lane` kind is a worktree's build directories: `worktree_build_directories` answers the two names (`<name>` and `gate-<name>`) of a checkout under the project's worktrees directory, putting a digest of the path in front for a checkout outside it or one named like a `head-` or `gate-` directory. The `seat` kind remains only so cleanup can find the shared directory it replaced.

The `branch-point` kind is the persistent directory, one per environment variable name, that the run of a verify at the merge base names; `branch-point-checkout` and `branch-point-cold-checkout` are the fixed checkout path of that run and the one of a run that cannot use it. The `gate-seat` kind is the directory, one per seat and variable, of a gate seat other than the first one's cargo directory, which stays the `release` one (`gate_seat_directory`). A name that is no environment variable name has no directory.

## 4. Operations

All path output uses `/`, is relative to the caller-provided `--dir`, and rejects absolute paths or `..` traversal.

### 4.1 `name`

```text
fgos convention name --kind report|plan|journal [--type <type>] --slug <slug>
  [--at <RFC3339>] [--dir <root>]
```

For compatibility, `--type report|plan|journal` may select the kind when `--kind` is absent; for `report`, a separate report type remains required. The typed request contract removes that CLI ambiguity before entering the provider.

Successful `data`:

```json
{"kind":"report","name":"report-261006-1415-harness-audit.md","at":"2026-10-06T14:15:00+07:00","offset":"+07:00"}
```

### 4.2 `path`

Accepts the same naming inputs plus optional `--plan <plan-dir>`. Successful `data` is `{kind, path}`. A report without `--plan` resolves under `plans/reports/`. `--plan` resolves under `plans/<plan-dir>/reports/`. The per-plan reports location is a generation option only; it is outside the phase-05 hook/doctor scope.

### 4.3 `check`

```text
fgos convention check [--dir <root>] [--all | -- <path>...]
```

For explicit paths, checking is a pure string operation and does not read the filesystem. Paths follow `--`, so names beginning with `-` are data. `--all` enumerates only rule-declared scopes beneath `--dir`, does not follow directory symlinks, and ignores unrelated paths.

Successful `data`:

```json
{"checked":1,"violations":[{"path":"plans/reports/report-261006-x.md","code":"pattern-mismatch","message":"report name is missing a valid YYMMDD-HHMM timestamp"}]}
```

Violations are a successful completed outcome and exit 0. Hook and doctor callers apply posture. Invalid command input is a named provider error and exits 1 through the current host presenter.

A basename that identifies a registered kind at a noncanonical location reports `wrong-location`. An unrelated path outside every rule is ignored by `check`; `classify` reports `unknown-kind` for the same path.

Enforcement scope for the initial `report`, `plan`, and `journal` rules is deliberately narrow:

- in pre-commit, Convention check runs inside the documentation gate of [doc-checks](../documentation/subcomponents/doc-checks/spec.md#65-the-commit-gate): it receives every added, copied, modified or renamed path under `docs/` and every such Markdown file directly under `plans/reports/` and `plans/journals/`, in one host call;
- nested evidence, per-plan `reports/` directories, fixed names such as `acceptance.md`, and non-Markdown files remain outside the plan/report naming scope; retired-root path refusal has no extension exemption;
- the root-file guard of the same hook asks `classify`, not `check`, about the newly staged root paths (added, copied, renamed) in one host call, and admits only kind `root-file`. `check` answers no violation both for an admitted file and for a host whose embedded rules predate the root rows; `classify` tells them apart (`unknown-kind`). Any other answer, a host error or no host refuses the commit; a merge skips this guard, and a commit that adds a root file may not also change the root rows;
- report, plan and journal naming retain `posture: warn`; documentation placement refusals carry `posture: block` and refuse the commit of the staged documentation paths;
- old files remain visible as counts/examples, while the per-rule cutoff distinguishes newly introduced violations.

### 4.4 `classify`

```text
fgos convention classify [--dir <root>] -- <path>...
```

This operation classifies only `placement-glob` rules; `name-template` kinds are checked through `check` and never receive an invented cardinality. It does not read the filesystem or document body. It takes one or more paths and always answers `{classifications: [...]}`, one entry per path in request order. A match is `{path, kind, cardinality, scope, canonical, metadataExempt, generated}`; the three booleans are the matching rule's reserved document flags (false when the rule does not set them), so a caller such as doc-health learns the document's exemptions from the same one door, for every document it needs in one call. A path with no placement match is answered in its own entry as `{path, error: "unknown-kind", message}`; a malformed path refuses the whole call with `invalid-path`, as `check` does. The packaged documentation kinds and the synthetic schema fixtures are both classified through the same path-only implementation.

## 5. Time rule

An explicit `--at` must be RFC3339 with an offset. Its civil date and time are formatted in that supplied offset; equivalent instants with different offsets may therefore produce different names intentionally.

Without `--at`, the provider uses the process-local civil time and returns its numeric offset. Unix obtains the local offset with `localtime_r` in the Convention provider; the RFC 3339 offset parsing and formatting are the shared host-runtime civil-time functions; unsupported platforms fall back to UTC and return `+00:00`. Callers and tests inject time/offset into pure operations.

Timestamp fields are calendar-validated, including month/day/leap-year and hour/minute bounds. A shape match with an impossible timestamp is `invalid-timestamp`, not merely `pattern-mismatch`.

## 6. Stable errors

| Code | Meaning |
|---|---|
| `invalid-kind` | Requested kind is absent or unsupported. |
| `invalid-type` | Report type cannot be normalized or violates the type shape. |
| `invalid-slug` | Slug is empty after normalization (including a slug that is only an id); the refusal names `--slug`. |
| `missing-id` | A discussion or backlog slug carries no id, neither as `--type` nor as a leading id in the slug; the refusal says to pass the id. |
| `invalid-at` | `--at` is not valid RFC3339 with an offset. |
| `invalid-plan-dir` | `--plan` is not a valid plan-directory name. |
| `invalid-rule-shape` | Rule data uses a shape outside the schema-v1 enum. |
| `pattern-mismatch` | A scoped artifact name does not match an accepted form. |
| `invalid-timestamp` | A syntactically located timestamp is not a valid civil date/time. |
| `wrong-location` | A recognized kind is outside an accepted location. |
| `forbidden-placement` | A path matches a forbidden placement row; its native violation includes block/warn posture. |
| `unknown-kind` | `classify` cannot map a path to any rule; in the many-path answer it is that path's entry, not a refusal of the call. |

Messages are diagnostic text; consumers branch on code or process exit category, never message substrings.

## 7. Routing and host contract

- Operation id: `convention.query`.
- Owning component: `convention`.
- Effect: `Read`.
- Idempotency: `Safe`.
- Allowed host kinds: `cli`, `remote`.
- Streaming: none.
- Request/outcome contracts: `convention.query.request@1.0.0` and `convention.query.outcome@1.0.0`.
- Public successful presentation: one `fgos.v1` envelope.

`convention.query` satisfies the validating `<component>.<object-type>` operation-id grammar used by the current catalog; the catalog's reparse test remains the executable gate.

The Rust host is the single implementation. A Node caller uses `invokeHost`; it does not reproduce kinds, patterns, directories, or validation. The client recognizes an old host only from the exact trimmed diagnostic `fgos: unknown verb "convention". Usage: fgos <command> [args...]` with validation exit 4 (or, if the host later exposes a structured verb list, an explicit absence there), never from broad stderr substrings. It maps that case to `host-version-mismatch`.

Every call uses a 5-second process timeout so a stuck host cannot hang a commit or doctor run. Caller behavior distinguishes native blocking placement violations from naming warnings:

| Result | Hook | Doctor |
|---|---|---|
| success with violations | refuse native block-posture documentation violations; otherwise print naming warnings and continue | native block posture fails; naming violations retain pre/post-cutoff handling; include counts and up to three examples |
| `host-unavailable` | print one warning; skip | `passed: true` with pass-skip reason |
| `host-version-mismatch` | print one warning; skip | `passed: true` with pass-skip reason |
| `host-exec-error`, including provider exit 1 | print one warning with the category; skip | `passed: true` with pass-skip reason and category |
| `host-invalid-envelope` | print one warning with the category; skip | `passed: true` with pass-skip reason and category |
| timeout | categorize as `host-exec-error`, print one warning; skip | `passed: true` with timeout pass-skip reason |

No host failure or client-load failure causes phase-05 hook/doctor to enforce a guessed local fallback. Provider input errors remain visible as `host-exec-error`; callers do not reinterpret stderr text as a convention violation.

## 8. Extensions

An extension may invoke the user-installed `fgos convention ... --json` command or not use Convention. It must not assume `FGOS_HOST_BIN`:

- `apps/fgos/src/legacy_exec.rs` sets `FGOS_HOST_BIN` only for the legacy Node payload;
- external process providers inherit the host environment and configured manifest environment, but the supervisor does not inject `FGOS_HOST_BIN`;
- `host.callback` is accepted as manifest vocabulary, but no reverse request channel is implemented by the external adapter/frame path.

Therefore `fgos.component.v1` does not currently provide provider-to-host callbacks. Adding a callback channel or injecting a host binary into providers is separate host-runtime work with explicit capability and recursion design.

`ExternalWasm` is design-only: current Rust packages/apps and Cargo manifests contain no WASM provider implementation, and preserved intent HI-I018 leaves WASM future.

## 9. Initial golden vectors

The contract fixture is authoritative; this list records the required behavioral boundary.

The paths are illustrative values, not files in the repository:

```text
operation  input                                                                        expected
name       report, type `report`, slug `harness-audit`, at `2026-10-06T14:15:00+07:00`  report-261006-1415-harness-audit.md
path       same, no plan                                                                plans/reports/report-261006-1415-harness-audit.md
path       same, plan `261006-1415-fgos-convention-component`                           plans/261006-1415-fgos-convention-component/reports/report-261006-1415-harness-audit.md
check      plans/reports/harness-audit-261006.md                                        pattern-mismatch
check      plans/reports/report-261006-x.md                                             pattern-mismatch
check      plans/reports/report-261399-2561-x.md                                        invalid-timestamp
check      plans/report-261006-1415-x.md                                                wrong-location
check      plans/reports/report-261006-1415-x.md                                        no violation
check      plans/261006-1415-fgos-convention-component/plan.md                          no violation
classify   synthetic singleton and collection placement paths                           matching kind/cardinality/scope
classify   unmatched synthetic path                                                     unknown-kind
```

Golden data must include every kind × supported operation success, every stable error, an explicit non-`+07:00` offset, `placement-glob` match/non-match for singleton/collection, and rejection of an unknown `shape`. Synthetic placement rules must not encode a real fgOS document kind.

## 10. Doctor and release behavior

Conformance of this source repository is a repository test, not a doctor row: `test/scripts/convention-conformance.test.mjs` runs `scripts/convention-conformance.mjs`, which calls the thin client with `--all` against the repository root. Any `block`-posture violation fails regardless of path age; a `warn`-posture violation fails only for a path introduced after the rule cutoff; a host that cannot answer fails by name.

- Native `block`-posture violations: `passed: false` regardless of cutoff or path age.
- Pre-cutoff `warn`-posture naming violations: `passed: true` with counts and at most three examples.
- Any violation introduced after its rule's per-rule cutoff: `passed: false`, including for initial `warn` rules.
- Missing/old host: `passed: true` with a pass-skip reason; never a guessed local implementation.
- The pre-commit hook preserves naming warnings but refuses native documentation violations carrying block posture. A missing host skips the check with a warning; in an activated workspace a host error or an old host refuses the commit ([doc-checks 6.5](../documentation/subcomponents/doc-checks/spec.md#65-the-commit-gate)). Doctor fails for native block posture without applying the historical naming cutoff.
- Phase 05 applies packaged internal rules only in the fgOS source repository. Overlay-aware project behavior is deferred with Q13 because Plan B does not load overlays.

The release containing the native verb must be staged and activated before plain `fgos` can enforce it. Merging source alone does not refresh an activated release.

## 11. Deferred candidates

| Candidate | Disposition | Reason |
|---|---|---|
| `branchNameFor` / `fgw/<id>` | Later candidate | Deterministic generation/checking, but no demonstrated cross-language drift yet. |
| `nextFreeDecisionId` | Never allocate here; formatting may be reconsidered | Allocation depends on repository state and belongs to the decision-state writer. |
| `scripts/next-doc-id.mjs` (deleted in 2d38cd92b) | Never allocate here; formatting may be reconsidered | Scans mutable state to choose the next number. |
| Run-directory artifact names | Not Convention | Execution/run-result contract owns fixed artifact identity. |

Review deterministic id formatting only after evidence of drift between owners or after the Rust host owns the corresponding writer.

## 12. Resolved questions and evidence

| Question | Resolution | Evidence |
|---|---|---|
| Q1 provider callback | No implemented reverse callback channel; `host.callback` is linker vocabulary only. | `packages/host-runtime/rust/src/providers/external_process/registry.rs` (`DEFAULT_KNOWN_CAPABILITIES`); `adapter.rs` (`EncodedMessage`, one request then outcome); `bound_invocation_supervisor.rs` (`invoke_with_cancellation`); host-routing intent HI-I014. |
| Q2 WASM | Design-only/future. | `docs/platform/host-invocation-routing/intent-preservation-ledger.md` HI-I018; no Rust/Cargo match for `ExternalWasm` or `wasm`. |
| Q3 extension host access | Extensions invoke user-visible `fgos`; `FGOS_HOST_BIN` is not a provider contract. | `apps/fgos/src/legacy_exec.rs` (`FGOS_HOST_BIN` injection); external supervisor `Command` environment setup. |
| Q4 composition | Built-in provider registered in catalog, static composition provider table, invocation service, CLI projector; no wiring source. | `packages/host-runtime/rust/src/catalog.rs`; `apps/fgos/src/main.rs`; `apps/fgos/src/cli_projector.rs`. |
| Q5 later generators | Branch naming may qualify later; stateful number allocation never belongs here. | `src/runner/worktree.mjs (deleted after b9912669cd)::branchNameFor`; `src/runner/merge.mjs::nextFreeDecisionId`; `scripts/next-doc-id.mjs` (deleted in 2d38cd92b). |
| Q6 journal | Canonical `plans/journals/` with canonical `journal-YYMMDD-HHMM-slug.md`; accept external `YYYY-MM-DD-slug.md`; do not move journals. | Existing two writers/locations and red-team correction in the approved plan. |
| Q7 report type | Open, shape-checked vocabulary; accept external `GH-<n>` and `-report` compatibility forms. | Existing report inventory and red-team correction. |
| Q8 slug | ASCII normalization without transliteration; empty is `invalid-slug`. | Rust standard-library boundary; no Unicode dependency needed. |
| Q9 timezone | Process-local civil time; explicit `--at` keeps its own offset; unsupported local-offset platforms use UTC. | Current external naming tools use local civil time; shared host-runtime helper prevents another algorithm copy. |
| Q10 package layout | `packages/convention/{contracts,rust/{src,tests}}`, Node client in `src/convention/` (deleted after b9912669cd). | Existing `packages/observe/` layout. |
| Q11 old host | Thin client maps the exact `unknown verb \"convention\"` validation diagnostic to `host-version-mismatch`; broad stderr matching is forbidden. | Current host rejects unknown selectors; current `invokeHost` mismatch handling is too broad and subcommand-specific. |
| Q12 missing host | Hook/doctor warn or pass-skip; never block. Amended 2026-11-22 (documentation gate: a host error in an activated workspace refuses) and 2026-12-14 (root-file guard: a new root file with no host to judge it is refused, section 13). | Hook availability must not make repository commits impossible. |
| Q13 project overlay location | **Open and reserved only.** Plan B does not build overlay discovery/loading. | Owner instruction 2026-10-10; setup/doctor registration cannot be designed until location/config form is chosen. |

## 13. Decision history

### 2026-12-29 — A worktree's build directories are named by Convention

One function names them so the cage, the provisioning step, the host, the verify and cleanup cannot drift apart; the shared `seat` directory lost its budget and is nothing anything builds in.

### 2026-10-06 — One Rust authority for executable conventions

Convention is a platform-core component with versioned rule data and golden cases. Native Rust is the only implementation; language-specific callers use the CLI/host boundary.

### 2026-10-06 — Compatibility without migration

Canonical generation uses the selected report/plan/journal forms. Checking accepts forms that active external tools still emit. Existing report and journal trees are not renamed or consolidated. Initial enforcement is warning-only and narrowly scoped.

### 2026-10-07 — Reserve document placement without taking document health

Schema v1 reserves `placement-glob`, cardinality, classification, per-kind posture/scope, and documentation flags. No real documentation kind, body check, metadata check, or link check ships in Plan B.

### 2026-10-10 — Keep project overlay location open

The merge-by-rule-id semantic is reserved, but overlay location, setup merge, doctor discovery, loading, and enforcement remain unimplemented until Q13 is explicitly decided.

### 2026-10-10 — Implementation record

| Delivery | Commit |
|---|---|
| Approved component contract | `6c82c8df0`, corrected by `a471977f7` |
| Shared host-runtime civil time | `15fa94988` |
| Native Convention component and golden contracts | `e6372acc6` |
| Native route, catalog, and generated command routes | `7e5861303` |
| Thin Node host client | `8185b0fb0` |
| Doctor cutoff enforcement and warning-only pre-commit integration | `d02e2b879`, `302a607cf` |
| Always-loaded contributor guidance | `461e12d12` |
| Status, caller notes, verification evidence, and changelog | `docs(convention): record implemented Convention contracts` |

### 2026-11-22 — `classify` takes many paths and answers one shape

`fgos convention classify -- <path>...` classifies every path in one call and always answers `{classifications: [...]}`, an entry per path; a path no rule matches is an `unknown-kind` entry, a malformed path still refuses the call. The single-object answer for one path is gone: its only caller, doc-health, moved in the same change, so the documentation gate makes one classify call for all staged documents that need it (doc-checks 6.5). The library function for one path stays the golden behaviour source; one golden case covers the many-path answer and one its refusal.

### 2026-11-22 — The pre-commit call moves into the documentation gate

Following the owner's commit-gate answer of 2026-11-06 ([doc-checks 6.5](../documentation/subcomponents/doc-checks/spec.md#65-the-commit-gate)), the hook no longer calls Convention on its own: doc-health runs Convention check once over the staged documentation paths, now including modified ones, together with the body rules. Block posture still refuses and warn posture still warns; a host error in an activated workspace now refuses instead of pass-skipping.

### 2026-12-14 — The repository-root list moves into the rules

The list of files admitted at the repository root left `.githooks/pre-commit` (`ROOT_FILE_ALLOWLIST`) and became the `root-file` and `unplaced-root` placement rows (section 3.2); the hook's name check and its parse of its own JavaScript source went with it (L10). The root guard asks `classify` for the newly staged root paths and admits only `root-file`, because the rules are embedded in the activated host: after this lands and before a release carrying the rows is activated, `check` would answer no violation and open the guard, while `classify` answers `unknown-kind` and the guard stays shut. The guard fails closed with no host, unlike the documentation gate's skip, so it is never weaker than the hook's own list was; only commits that add a root file call the host. Root rows have an empty `scope`, so `check --all` never scans a root. The separate-landing rule stays, now comparing the root rows of the staged rules file with HEAD's. Widening the hook to send every staged path to Convention was considered and left as an idea. Plan: `plans/261021-1656-convention-second-wave/`.

## 14. Caller migration

- Keep `resolveRepoRoot`, `resolveMainCheckoutRoot`, `resolveFgosDir`,
  `resolveLogsDir`, `resolveSkillRoot`, `resolveTaskSpecPath`, and
  `resolveContentRoot` in `src/runner/paths.mjs` (deleted after b9912669cd). They resolve storage and
  execution roots rather than documentation conventions. Move one only when
  its caller is host-owned; do not add a process spawn to a hot path.
- The source pre-commit hook and the repository conformance test now call
  Convention through the thin Node client.
- No current JavaScript source generates report names from a duplicated
  template. `scripts/measure-verify-cost.mjs` (deleted in c59e306753) writes a fixed historical name;
  `scripts/measure-p08-performance.mjs` (deleted after 352bc104c0, with the Node entry it
  timed) targeted an archived plan path. None moves in this change.
- External `ak plan create` and ak/ck hooks remain external callers. Checking
  accepts the forms they currently emit.
- Stateful id allocation and `branchNameFor` remain deferred candidates.
  Convention does not allocate uniqueness.

## 15. Verification record

Observed on 2026-10-10 from the implementation worktree:

| Acceptance surface | Evidence |
|---|---|
| 1. Canonical report name | Native CLI returned `report-261006-1415-harness-audit.md` for the pinned `+07:00` instant. |
| 2. Canonical report paths | Native CLI returned both the central `plans/reports/` path and the requested per-plan generation path byte-for-byte. |
| 3. Check outcomes | Six explicit paths produced the four named violations and no findings for the two accepted paths. |
| 4. Golden contracts | `cargo test --workspace` passed 325 tests across 49 suites; Convention tests load cases from `packages/convention/contracts/`. |
| 5. Native route | Command-route export check passed; 14 command-route tests passed with `convention` native-owned by `packages/convention/rust`. |
| 6. Data-driven host dispatch | No hard-coded `selector == "metrics"` branch remains in `apps/fgos/src/main.rs`. |
| 7. Shared civil time | Civil conversion is implemented only in `fgos-host-runtime`; Convention, Observe, Distribution, and the host presenter import it. |
| 8. Doctor | Live JSON output contained `convention-conformance`, passing with 91 pre-cutoff and 0 post-cutoff violations across 277 scoped files. |
| 9. Thin Node caller | No `RegExp`, six-digit date pattern, or `YYMMDD` rule copy exists in `src/convention/` (deleted after b9912669cd) or the hook. |
| 10. Always-loaded guidance | `AGENTS.md` contains exactly one physical line mentioning `fgos convention`. |
| 11. Release note | `CHANGELOG.md` has one Convention entry under `[Unreleased]`, including doctor cutoff and warning-only hook behavior. |

`doc-current-path-missing` still reports one unrelated pre-existing knowledge
document path; none of the Convention documents is named in that finding.

Final `npm test` exercised 7,057 tests: 6,983 passed, 8 skipped, 65 todo,
and one unrelated live-Herdr gateway test failed with
`reason: confinement-mismatch`. The same test failed identically in all three
post-implementation full-suite runs; no Convention path appears in its stack.

## Documentation body validation

Convention owns path naming and placement. The documentation check, `fgos doc check` (the Rust host verb; the Node script doc-health.mjs was deleted in the plan `plans/261127-1003-h2-step2-core-write-door/plan.md`, phase 14), owns body health in three rules, all strict. Links: checks every local link and anchor in platform Markdown, including Related and clickable historical-source references, with no status or history exemptions; code spans and fences remain literal. Metadata: every platform Markdown file that `fgos convention classify` does not report as `metadataExempt` carries the governance baseline header directly under its H1 with every field. Dead references: in a document that classify reports as `canonical`, outside the kinds `history`, `decision` and `verification` that record past state, every backticked repo-root path exists at HEAD unless the same line pins a commit sha; fenced blocks, patterns and `<placeholders>` are not references. The check asks Convention for the classifications it needs, so path kind and exemption stay in this one rule file. It also runs the verb reference and rule-claim owner rules, takes a list of paths and runs Convention check on them ([doc-checks](../documentation/subcomponents/doc-checks/spec.md)). Its enforcing doors are the live repository self-check in `test/scripts/doc-health.test.mjs`, run by the normal test suite, and the pre-commit documentation gate, which calls `fgos doc check --staged` for the staged documents. The Rust suites of the documentation crate own the rules; the live case and the hook cases are the wiring proofs. This checker adds no configuration key, environment variable, external tool or new doctor registry id.
