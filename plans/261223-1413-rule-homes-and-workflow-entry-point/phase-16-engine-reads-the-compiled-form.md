# Phase 16: The engine reads a compiled form

Capability: code:implement

Runs after phase 13. "Compile" here makes a data file from YAML. It builds no Rust and needs no release of fgOS.

## Inputs

- Decision 9 of `plan.md`; `catalog.rs` and the validators in `packages/workflow/rust/src/definition/`; `coding_routes` in `supervision.rs`.
- `scripts/build-domain-registry.mjs` (today's compile, a plain copy of the YAML) and its tests; `CompiledRegistry` in
  `apps/fgos/src/wiring/backlog_door.rs`, which reads the key `registry` of the same file.

What the code does today:

- The engine parses every YAML file of the main checkout, then of the release, on each load. One bad file refuses all of them. The
  workflows inside `domains/coding/compiled.json` are read by no engine code. Council and marketing have no compiled file.
- `domains/coding/compiled.json` equals the YAML, and a test keeps it so.

## Files it may write

The footprint of phase 16 in `plan.md`.

## Steps

1. `fgos workflow compile [--check] [--dir <root>]`, in Rust: read `registry.yaml` and the workflows of every domain under the root, and
   `core/workflows/` when a project has one; run every load check (guide, `proof`, roles, route table, ids defined twice); write one
   `compiled.json` for each domain, and `core/compiled.json` for core, only when all pass. A failure writes nothing and names every bad file. `--check` writes nothing and
   fails when a file is missing or behind its source.
2. The file keeps today's keys and contract version, so the running release still reads `registry` from it. It adds, for each workflow, its
   source path, the digest of its source and, for a packaged one, its directory (personas are found from it). A domain without a
   `registry.yaml` gets a file without that key; the backlog door already answers "no such domain" for it.
3. `catalog.rs`: load from the compiled files only, project before release as now. A workflow this binary cannot read stays in the catalog by id with
   its reason: starting it is refused with that reason, the route table still loads, and `records.rs` gives its items a named hold, never "stopped at
   ceiling". A file without source digests, which is today's file, counts as not compiled. YAML that is not compiled is refused by name with
   the command to run. `--units <file>` is not a catalog load and does not change; `context_engine/values.rs` still lists ids from the YAML.
4. Loosening. `compile` compares with the form in force: the main checkout's file, also from a linked worktree, else the release's. It prints what
   changed. When an activity loses a proof kind, gains `effects: writes`, is removed while it owed a proof, or its role stops being a read-only
   one, or a `must` row is removed, it refuses unless `--loosened-by <question id>` names an owner question answered `Approve` whose ref is the plan or the
   workflow. The file keeps a list for each workflow, `{activity, change, question}`. A later compile on the same branch reads that list from the worktree's
   own file and does not ask again, and `--check` accepts it. A branch behind main refreshes first; the refusal says so. The first
   compile of a project reports loosenings against the release and refuses none, because its YAML is in force today.
5. Delete `scripts/build-domain-registry.mjs`, its npm script and test; `domain-dirs.mjs` loses only what that script used. The repository test
   that the file is in step calls `compile --check`. Tests that write a workflow in a fixture compile it through one shared helper.
6. Doctor: a missing compiled file is a failed row and `--fix` compiles it, as after an upgrade; a file behind its source is a warning
   that names the command, never repaired, because putting an edit in force is a choice. `fgos setup` compiles a project's own workflows once.
7. Tests on sample roots: an edited YAML changes nothing until compile; a failed compile leaves the old bytes; one unreadable workflow does not stop
   another, and its item gets the named hold; each kind of loosening is refused without an approved question, and a second compile after an approved one passes; the running release's reader of `registry` reads the new file.
8. Compile the three shipped domains, extend `package.json` where a file ships by name, and update the workflow and packaging specs, the manifest and
   `quality-standard.md`, and the line of `domains/council/AGENTS.md` that says council has no compiled file.

## Verify

`cargo test -p fgos-workflow -p fgos-work-item`, `cargo test -p fgos --test all workflow_verbs`, `cargo test -p fgos --test supervision_verbs`,
`node --test test/setup/packaged-definitions.test.mjs test/scripts/domain-dirs.test.mjs test/cli/fgos-manifest.test.mjs test/cli/fgos-workflow.test.mjs test/cli/fgos-case-doors.test.mjs`, then
`fgos coding test run --base <commit before this phase>`. Green except rendered copies.

## Rollback

Revert the phase commit: the YAML is still there and the old engine reads it.
