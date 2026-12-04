# Phase 3: The fgctl download-sources test never waits on a remote download

Capability: `code:implement`. Row: `p-ynyv25kr3d`.

## Facts

Release ticket c-3339321-1796363144457 (main `1b36b4bb34`) failed only `test/rust-host/fgctl-init-download-sources.test.mjs`
at 603 s of 600 s, with a curl still fetching the embedding model into `state/models`, and left a `fgos-tp-*` tree. The
fixture already seeds the machine's model copy into each state home (`seedModels`,
`test/rust-host/fgctl-init-fixture.mjs:94-121`, `055a4e04ae`, in that release), so the seed did not apply there: the
copy at `os.userInfo().homedir/.local/state/fgos/models` was missing or not the one `fgctl` read, or a run skipped
`runFgctlRaw`. `docLocate.modelSource` accepts a local folder for an offline install
(`core/config-standard/docLocate.yaml`; `parse_model_source`, `packages/documentation/rust/src/pkm.rs:183`).

## Steps

1. Read the release log (`.fgos/runtime/head-tickets/supervisor-forgent/c-3339321-1796363144457.log`) and name why the
   seed did not apply.
2. Make the test's `fgctl init` runs never reach the network: point the model source of each test state at a local
   folder (the machine copy, or a small fixture model the doctor fix accepts), and where no local copy exists, the
   fix is reported missing rather than fetched; no case depends on a remote host's speed.
3. Every run cleans its temp tree and its children on success and failure (the fixture's existing removal helpers).

## Verify

`node --test test/rust-host/fgctl-init-download-sources.test.mjs` passes with the network unreachable (run once with the
model source at an unreachable remote, recorded in the report), well inside 600 s, and leaves no `fgos-tp-*` tree.
