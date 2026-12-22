# Dispositions of the findings on this plan

## validate-plan, round one (`unit-run-1797954879473-90cfbac1`, case `wf-run-1797954795772-0f2cb31e`)

| Finding | Disposition | Reason or change |
|---|---|---|
| The concurrent dev host case loses its real-host proof | rejected | The launcher copies and hashes the host as opaque bytes. The case still compares the run directory's host and manifest digest with what cargo produced, for two live runs. `plan.md` now says so. |
| `test/architecture.test.mjs` does not prove the manifest check through the launcher | rejected | The plan claims the staged host, not the launcher: `scripts/run-tests.mjs` sets `FGOS_HOST_BIN` and `FGOS_ACTIVE_MANIFEST_PATH` to its stage, and `resolveHostBin` reads `FGOS_HOST_BIN` first. The wording in `plan.md` is now explicit. |
| The Verify block does not run the two files at the same time three times | accepted | The phase file now carries the exact concurrent script. |
| The comparison with `built.hostBin` in the Cargo environment test must use the stub (producer note) | accepted | Named in step 2. |
| Three Cargo layout titles would claim an exit code and stderr they no longer check (producer note) | accepted | Step 6 now limits each title to what its case asserts. |
