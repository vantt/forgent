# Contract: Command Route Descriptor

```txt
Document type: Contract
Audience: Human reviewer, architect, maintainer, implementation agent
Purpose: Define per-selector native versus legacy CLI routing and repair ownership
Design status: Draft
Canonical: Yes, after review
Owner: Host invocation
Last reviewed: 2026-09-18
Related:
- docs/platform/host-invocation-routing/architecture/legacy-cli-transition.md
- docs/platform/host-invocation-routing/verification/compatibility-harness.md
Implementation: Current partial
Provenance: `docs/platform/host-invocation-routing/contracts/command-route-descriptor.md` at `947dc310396071a4d530216d5c06d05993d63bf5`
Writer type: Original writer attribution not recorded; retained source provenance
Canonical for: The stated document scope; source implementation limits remain explicit
Use this when: Define per-selector native versus legacy CLI routing and repair ownership
Do not use this for: Authority beyond the declared scope or implementation truth without the cited verification
Supersedes: The mapped source location; source provenance is retained
Superseded by: None recorded
```

Correction — checked route snapshot (2026-11-17, recounted at the close of S4, from the generated table): `packages/host-runtime/contracts/command-routes.json` has 78 selectors: 60 `legacy-cli` and eighteen native (`config`, `convention`, `doctor`, `events`, `friction`, `gate-bypass`, `gateway`, `git`, `identity`, `init`, `lock`, `lock-status`, `mailbox`, `metrics`, `session`, `uninstall`, `version`, `wire-agents`). `setup` is retired and has no route; `doctor`, `init`, `uninstall` and `wire-agents` are native. The Node rows bridge is no selector and no route: it is one `doctor-bridge.mjs` child the host starts for the doctor rows and the Work store step of `init` that layers S5-S7 still own in Node, and S7 retires it. This recount supersedes the one below, which stays as dated history.

Earlier correction — checked route snapshot (2026-11-15, recounted when S3 merged main, from the generated table): `packages/host-runtime/contracts/command-routes.json` has 79 selectors: 65 `legacy-cli` and fourteen native (`config`, `convention`, `events`, `friction`, `gate-bypass`, `gateway`, `git`, `identity`, `lock`, `lock-status`, `mailbox`, `metrics`, `session`, `version`). The two help selectors (`--help`, `-h`) are gone: the host answers help before it reads the table, so help is not a route. (`preflight` was retired on 2026-11-13.) This recount supersedes current-count wording; dated proof records remain historical.

## 1. Contract

Every selector has exactly one generated `CommandRouteDescriptor`.

Minimum fields:

| Field | Rule |
| --- | --- |
| `selector` | Canonical command/subcommand selector. |
| `pack` | Optional: the domain pack the verb belongs to (`coding`). A route with `pack` names no `operation_id` and no flag lists: the host runs the binary the verified release ships for the pack (`entries.packs`), and checks the pack's verbs, sub-verbs and flags against the pack's manifest, `domains/<pack>/pack.yaml` (contract `packages/host-runtime/contracts/domain-pack.v1.json`), not against this table. `owner_path` is that manifest. |
| `operation_id` | Required on every route except `hook` and a `pack` route: the native operation the verb runs. `hook` names none; the host runs its kinds before the composition root and refuses any other kind itself (`apps/fgos/src/routing.rs`). Since 2026-12-16 there is no `legacy-cli` route and no `route_kind`, `legacy_payload` or `native_subcommands` field: a release ships no Node payload (`contracts/legacy-payload.md`). |
| `owner_path` | Canonical implementation boundary to edit. |
| `compatibility_tests` | Named parity/vector suites required for repair. |
| `subcommands`, `subcommand_flags`, `accepted_flags` | Native routes and native sub-verbs only: the flags each native sub-verb (or the whole verb) accepts: `dir`, `json`, `help`, the route's `retired_flags`, then the manifest parameters of that verb or sub-verb, in that order (a test in `apps/fgos/src/routing.rs` keeps the copy equal); the host rejects any other flag by name. |
| `store` | Required on every route: what the verb needs of the project store, `none`, `open`, `read` or `require` (one registry value, read by the Node shell and the host). |
| `mutates_store` | Optional: `true` for the whole verb, or the invocation shapes (`next`, `recover --action`) that write the store. |
| `store_child` | Optional: `true` or the invocation shapes (`seal`, `sync --opportunistic=true`) that are the Store's own child process and so never start the lifecycle trigger. |
| `storeless` | Optional: `true` or the invocation shapes (`locate`, `check`) that open no store whatever `store` says for the verb, so they take no store admission and run from a linked worktree without `.fgos/` (`doc locate`, `check`, `ticket`). |
| `retired_flags` | Optional: flags the verb no longer takes; its handler refuses each with its own migration hint instead of the generic unknown-flag text. |

## 2. Rules

- `command-routes.json` and `command-manifest.json` are the one hand-edited source, owned by `host-runtime`: a change that adds, removes or re-lanes a verb edits both. The legacy payload entry `bin/fgos.mjs` (deleted after 352bc104c0) only reads them, to name the verbs in its refusals. No generator writes either file.
- A `pack` route fails closed: a release that ships no binary for the pack refuses `pack-not-shipped`; a verb, sub-verb or flag the pack's manifest does not declare is refused by name before the pack runs. The host enters the same doors as for a native verb (project root, store admission, writer identity), then runs the pack with the rest of argv, `--dir <root>` when the caller named none, `FGOS_HOST_BIN` set to itself and the state root pinned.
- Help is not a route. `fgos --help`, `-h` and `<verb> --help` are answered by the host from `command-manifest.json` before the table is read.
- The shape lists of `store`, `mutates_store` and `store_child` are matched by the host and by the Node shell over the shared rows of `test/rust-host/fixtures/store-declaration-vectors.json`.
- A descriptor may not name both routes as active.
- A selector in one file and not the other fails the host's tests (`apps/fgos/src/help.rs`, `routing.rs`).
- The flag lists and store fields are checked by tests beside `routing.rs`, never regenerated.
- `scripts/explain-command-route.mjs <selector>` should read the same artifact used by routing.

## 3. Implementation Alignment

| Design claim | Implementation status | Evidence | Gap / next action |
| --- | --- | --- | --- |
| Descriptor exists for every selector. | `current partial` | [../../../../packages/host-runtime/contracts/command-routes.json](../../../../packages/host-runtime/contracts/command-routes.json), [../../../../test/rust-host/command-routes.test.mjs](../../../../test/rust-host/command-routes.test.mjs) | Current snapshot has 80 selectors: 72 `legacy-cli`, eight native, no help routes. Keep drift tests current as selectors move. |
| `legacy-cli` preserves provider-owned argv. | `implemented preview` | [../../../../apps/fgos/src/main.rs](../../../../apps/fgos/src/main.rs), [../../../../apps/fgos/src/legacy_exec.rs](../../../../apps/fgos/src/legacy_exec.rs), [../verification/r1-rust-host-proof.md](../verification/r1-rust-host-proof.md) | Full compatibility-vector cleanup remains future, but manifest-owned legacy CLI lane is proven for preview. |

## 4. Related Files

| Relationship | File |
| --- | --- |
| legacy transition | [../architecture/legacy-cli-transition.md](../architecture/legacy-cli-transition.md) |
| compatibility harness | [../verification/compatibility-harness.md](../verification/compatibility-harness.md) |
| legacy payload | [legacy-payload.md](legacy-payload.md) |
