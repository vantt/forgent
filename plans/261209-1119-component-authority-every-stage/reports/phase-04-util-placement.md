# Phase 4 report: src/util placement

Base for `authority check --diff`: `d7982ffa54` (merge-base with main).

| file | final owner | new path | hexagon exception | note |
|---|---|---|---|---|
| agent-skill-dirs.mjs | deleted | - | - | no importer; the Rust twin `SKILL_ROOTS` in `packages/execution/checkout/src/provision.rs` stays |
| format-bytes.mjs, format-duration.mjs | deleted | - | - | imported only by their own tests; both tests deleted, the behaviour is removed (no owner needed) |
| capped-jsonl-log.mjs | observe | src/observe/ | none (infra = observe default) | its old exception line dropped |
| domain-compile.mjs | domain-registry-loader | src/state/ | infra (carried over) | row `paths` gain the file |
| domain-dirs.mjs | convention | src/convention/ | kernel | convention default is domain |
| fgos-file-registry.mjs | convention | src/convention/ | kernel | convention default is domain |
| format-lock-duration.mjs | holder-lock | src/holder-lock/ | kernel | holder-lock default is infra |
| git-paths.mjs | git | src/git/ | kernel | git default is infra |
| host-bin.mjs, host-bin-path.mjs, payload-root.mjs, spawn-detached-fgos.mjs | process | src/native/ | none (infra = process default) | old exception lines dropped |
| identity-mint.mjs, session-identity.mjs | identity | src/identity/ | infra (carried over) | identity default is kernel |
| release-binary-path.mjs, release-targets.mjs | packaging-distribution | src/setup/ | kernel | default is infra |
| start-context.mjs | session-host | src/session-host/ | none (infra) | old exception line dropped |
| yaml.mjs | config | src/config/ | infra (carried over) | config default is kernel |
| normalize-path.mjs, slug.mjs, unique-tmp-tag.mjs | platform-foundations (stays) | src/util/ | none | cross-cutting T0 leaves |
| refuse-symlink.mjs | platform-foundations (stays) | src/util/ | infra | T0 leaf; importers are scripts and every tier |
| store-error.mjs | platform-foundations (stays) | src/util/ | none | planned move to work-state refused: `src/runner/worktree.mjs` (T2-workspace) imports it, work-state is T8, so the move adds an upward stack and ring edge (`--all` rose from 588 to 590). A no-import error class every tier throws is a cross-cutting T0 leaf (decision P4). |

Differences from the plan's move table: `store-error.mjs` stays (above); `platform-foundations` keeps five files, not four.

## Model changes
Through `fgos authority declare --kind component --update`: `paths` of `platform-foundations` (five files, not `src/util/`) and
`domain-registry-loader`; `exceptions` of convention, holder-lock, git, identity, packaging-distribution, config,
domain-registry-loader and platform-foundations. A moved exception line is new to the check, which demands a backlog row in
its reason: each names `p-3kjg52xfaa` as the row that records the placement. Door rows (`allowed` paths of seven doors) and
`contracts.yaml` / `doctor-registry.v1.json` / `slice-kinds.yaml` path text were rewritten to the new paths. The declare door
re-rendered the ownership views in `docs/platform/README.md`, `architecture-map.md` and `component-boundary.md`.

## Measures
`authority check --all --json`: ok, 0 problems, 588 violations (base 588; by rule hexagon 156 + 424, ring 8, stack 0).
No file with no owner or two owners. Violation lines change only by path (importer to renamed target).
