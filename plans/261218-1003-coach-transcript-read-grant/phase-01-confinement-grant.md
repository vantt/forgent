# Phase 1: Transcript grant in the confinement resolver

Capability: `code:implement`. Wave 1. Depends on nothing. Serves criteria 1 and 2. Implements the owner's answer A
(q-njdhpfyb64): read-only binds of this project's Claude transcript directories, no login file, no other project, and
one writable drafts directory under the private store.

## Inputs

- `plan.md` of this plan (Outcome, Prior art, Risks).
- `docs/platform/agent-confinement/spec.md` §9.3 (machine-private roots, login stores), §9.4 (toolchain cache: binds
  placed after every mask), §9.6 (`head-cargo-target`: a session-only resource keyed by the head).
- `packages/execution/engine/src/confinement/policy/resolver.rs`: `resolve_confinement_resources`,
  `head_cargo_target_resource`, `launch_program_bind_backs`, `ensure_real_dir`, `MachineRootsInput.login_stores`.
- `packages/execution/engine/src/confinement/policy/workspace_paths.rs`: `MAILBOX_RECORD_RESOURCE` and
  `PEER_SESSIONS_RESOURCE` (named grants beside `workspace-paths`).
- `packages/observe/rust/src/sources/claude_transcripts.rs`: `project_transcript_dirs`, `encode_project_dir`.
- `packages/observe/rust/src/private_detail.rs`: `PRIVATE_STORE`, `ignore_itself`.
- `packages/execution/contracts/confinement-policy/policy.v1.json` (resource names) and `resources.v1.json` (golden
  vectors, e.g. the `mailbox-record` cases).
- `packages/execution/engine/tests/confinement_policy.rs` (the `head-cargo-target` cases) and
  `confinement_driver.rs` (behaviour probes in a real bwrap).

## Files it may write (footprint)

`packages/execution/engine/src/confinement/policy/resolver.rs`,
`packages/execution/engine/src/confinement/policy/workspace_paths.rs`,
`packages/execution/engine/tests/confinement_policy.rs`, `packages/execution/engine/tests/confinement_driver.rs`,
`packages/execution/contracts/confinement-policy/policy.v1.json`,
`packages/execution/contracts/confinement-policy/resources.v1.json`,
`packages/observe/rust/src/sources/claude_transcripts.rs`, `packages/observe/rust/src/private_detail.rs`,
`docs/platform/agent-confinement/spec.md`.

## Steps

1. **Names.** In `workspace_paths.rs` add `pub const PROJECT_TRANSCRIPTS_RESOURCE: &str = "project-transcripts"` with
   a doc line beside the mailbox and peer constants; add it to `policy.v1.json` beside `peerSessionsResource`. In
   `claude_transcripts.rs` make `project_transcript_dirs` `pub` and add
   `pub const TRANSCRIPT_CONFIG_DIRS_ENV: &str = "FGOS_TRANSCRIPT_CONFIG_DIRS"` (the Claude config directories whose
   transcripts a confined reader may scan, joined with `:`).
2. **Drafts door.** In `private_detail.rs` add `pub fn ensure_private_dir(fgos_dir: &Path, name: &str) -> io::Result<PathBuf>`:
   `name` must match `^[a-z0-9-]+$`; it creates `.fgos/observe/private/` and `ignore_itself` there first, then
   `private/<name>` mode 0700, refusing a symlink at any step. One door for "a private directory that ignores itself".
3. **Resolver.** Add `project_transcripts_resources(input, machine_private, confinement_roots)` and call it right after
   `head_cargo_target_resource`, only when `grant_of(&input.grants, PROJECT_TRANSCRIPTS_RESOURCE)` is present:
   - access must be `read`; field `drafts` must be a plain name (else `confinement-grant-invalid`).
   - Config directories: every entry of `input.login_stores` that holds a real `projects/` directory, and
     `<home_dir>/.claude` when it does; deduplicated after real-path resolution.
   - For each, `project_transcript_dirs(config_dir, project_root)` (project root = parent of `context.fgos_dir`); each
     result real-path resolved, required to be a direct child of `<config_dir>/projects`, then one read-only `mount`
     on its own path (`project-transcripts:<name>`). Nothing else of the store is bound.
   - The drafts directory from `ensure_private_dir(fgos_dir, drafts)`, refused if it falls inside a machine-private or
     confinement root, bound `read-write` (`project-transcripts:drafts`).
   - Env on the resource: `FGOS_TRANSCRIPT_CONFIG_DIRS=<config dirs that yielded a bind, ':'-joined>`.
   Zero transcript directories is not an error (a new project has none); a drafts directory that cannot be made is.
4. **Golden vectors.** Add cases to `resources.v1.json`: grant with two stores (one with this project and another
   project, one without `projects/`), grant with a bad drafts name, a symlinked `observe` directory, no grant.
5. **Policy tests** in `confinement_policy.rs` (named `project_transcripts_*`): binds only this project's and its
   worktrees' directories, all read-only, after every machine-private mask; drafts read-write with `.gitignore`
   holding `*`; env set; no grant, nothing; bad drafts name and symlink refused.
6. **Driver probe** in `confinement_driver.rs` (`project_transcripts_probe`, same gating as the existing probes): a
   fixture login store under a masked root with `.credentials.json` and `projects/<enc>/t.jsonl`; inside bwrap,
   `t.jsonl` reads, `.credentials.json` does not, a write into `projects/<enc>/` fails, a write into the drafts
   directory succeeds.
7. **Spec.** Add §9.9 "Transcript của project cho coach — `project-transcripts`" to the confinement spec: what is
   bound, what is not, the order after the masks, the env, the drafts door, that only a persona row grants it
   (pointer to session-host spec), and the decision line (owner answer A, q-njdhpfyb64, 2026-12-18). Add the probe
   to §11.3.

## Verify

```bash
cargo test -p fgos-execution-engine --test confinement_policy project_transcripts
cargo test -p fgos-execution-engine --test confinement_driver project_transcripts
cargo test -p fgos-observe --lib private_detail
fgos coding test run --base <branch point>
```

Pass: every command exits 0. If the driver probe cannot start bwrap inside the seat, it reports the skip by name and
the lead runs it on the host in the closing gate's selection.

## Rollback

`git revert` of this phase's commit. The resource is unreachable until phase 2 puts the grant on a persona row.
