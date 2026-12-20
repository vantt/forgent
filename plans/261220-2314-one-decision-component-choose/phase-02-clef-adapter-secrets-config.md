# Phase 2: Clef adapter, secrets seam, config and live eval

Capability: `code:implement`. Acceptance criteria 2 and 7 (builds the eval) of `plan.md`.

## Inputs

- `plan.md` Outcome table (secret install level, config keys) and Authority map.
- The `ChoiceModel` port and `ModelError` reasons from phase 1 (`packages/choice/rust/src/`).
- Port source: `/home/vantt/project/multica/vantt/patches/0007-triage-suggest.patch`, `clef.go` (URL, wire types,
  no redirects, error bodies unread, account id `^[0-9a-fA-F]{32}$`), `clef_test.go` (fake-server cases),
  `eval_test.go` (right / wrong / silent report).
- Secrets: `packages/secrets/rust/src/resolver.rs` (`Resolver`, `Origin::DEFAULT_ORDER`, `ResolveError`),
  `packages/config/rust/src/secrets_seam.rs` (how the project and global file sources are built),
  `docs/platform/secrets/spec.md` §5, §7.
- Tool executors and capabilities: `core/config-standard/runner.yaml` (`capabilities:`), the `gitnexus` tool entry in
  `.fgos/config.yaml`, `packages/execution/rust/src/executor_model.rs` (`tool_for_entries`).
- Install gate rule (AGENTS.md "Install/setup/doctor gate").

## Files this phase may write

`packages/choice/clef/**`, `packages/config/rust/src/secrets_seam.rs`, `packages/config/rust/tests/**`,
`core/config-standard/choice.yaml`, `core/config-schema/choice.schema.yaml`, `core/config-standard/secrets.yaml`,
`core/config-standard/runner.yaml`, `Cargo.toml`, `Cargo.lock`, `packages/component-authority/model/**` (exception
update through the declare verb), `docs/platform/choice/spec.md` (adapter section only).

## Steps

1. Secrets seam: add `resolve_for(root, name, consumer) -> Result<SecretValue, ResolveError>` (and an `_with(env)`
   twin for tests) to `packages/config/rust/src/secrets_seam.rs`, building the registry and the two file sources the way
   `project_redaction_with` does (share that code, do not copy it). Test it in the config crate's tests: a declared
   name resolves for its consumer, is refused for another, and an undeclared name is refused; no error text holds a value.
2. Declarations in `core/config-standard/secrets.yaml`: `FGOS_CLEF_ACCOUNT_ID` and `FGOS_CLEF_TOKEN`, `source: file`,
   `consumers: [clef]`, `redact: true`. No change to `projectFile`, `globalFile` or `sources`.
3. Config: `core/config-standard/choice.yaml` and `core/config-schema/choice.schema.yaml` with `choice.clef.model`
   (`clef-flash`), `choice.clef.timeoutMs` (1500), `choice.clef.baseUrl` (`https://api.cloudflare.com/client/v4`),
   each with `@fgos:doc`. In `core/config-standard/runner.yaml`: capability `choice-model` (description "Fixed-option
   choice probabilities for a System One judgment") and executor `clef`, `kind: tool`, `for: [choice-model]`,
   `description`. Check `fgos dispatch decide --for choice-model --json` (through `npm run fgos:dev --`) names `clef`.
4. Crate `packages/choice/clef` (package `fgos-choice-clef`, root `Cargo.toml` member), implementing `ChoiceModel`:
   `ureq` 3 (already in `Cargo.lock`) with redirects off and a global timeout from config; POST
   `{baseUrl}/accounts/{account}/ai/run/@cf/cloudflare/{model}` with `Authorization: Bearer`, body
   `{model, state, questions: {id: {type: "choice", instructions, criteria: {key: meaning}}}}`; non-200 gives
   `http-<status>` without reading the body; unparseable or `success: false` gives `malformed`; transport errors give
   `timeout` or `unreachable`. The account id must match `^[0-9a-fA-F]{32}$`, else `off`. A constructor
   `from_project(root)` reads both values with `resolve_for(root, name, "clef")`; any resolve error gives `off`. The
   token never reaches a log, an error or `Debug`.
5. Tests `packages/choice/clef/tests/clef_wire.rs` against a local fake HTTP server (std `TcpListener` thread): success
   maps keys back; timeout; HTTP 500 (body never read: the fake writes a body that would fail the test if echoed);
   malformed JSON; a 302 to another port is not followed and that port never sees the token.
6. Live eval `packages/choice/clef/tests/live_eval.rs`, every test `#[ignore]`: reads the work items whose `domain`
   fact is set (through the work-item crate's read API, the one `fgos backlog query` uses), asks `domain` with
   threshold 0.6 through `choose` and the real adapter, prints right / wrong / silent counts and the silent-rate, and
   panics with the places searched when either secret resolves from nowhere (never passes empty).
7. Spec: add the adapter section (wire, safety rules, secrets, how to run the live eval) to `docs/platform/choice/spec.md`.
   Update the component row's `infra` exception for `packages/choice/clef/` with `fgos coding authority declare --kind component --row <json> --update`.

## Verify

`cargo test -p fgos-choice-clef`, `cargo test -p fgos-config` green, then `fgos coding test run --base <plan slug>/plan`
green. The live eval is not run here (owner, criterion 7).

## Rollback

Reset the plan branch to the commit phase 1 ended on; nothing outside the worktree was touched.
