# Phase 6: Node suite portability: cli, runner, host, fgctl

Capability: `code:implement`. Wave 1.

## Inputs

- `plan.md` criterion 2; `reports/measurement.md` for `test/cli`, `test/rust-host`, `test/runner`, `test/run-supervisor`,
  `test/workflow`, `test/skills`, `test/identity`.
- `apps/fgctl/**` (launcher `fgos.cmd`, `fgctl init`, repair, uninstall, upgrade), the red files named in the table.

## Files it may write

`test/cli/**`, `test/rust-host/**`, `test/runner/**`, `test/run-supervisor/**`, `test/workflow/**`, `test/skills/**`,
`test/identity/**`, `apps/fgctl/**`, and `plans/261220-1626-windows-ci-green/reports/**`.

## Steps

1. fgctl: `fgctl init` writes the `sh` and `cmd` launchers, `version --runtime-json` refuses a state root spelled with
   forward slashes, and the cmd launcher cannot find the activated release entry: fix path spelling and launcher text in
   `apps/fgctl` and the tests together.
2. rust-host harness: exit code 2 and empty stdout from the staged binary on Windows; find the real cause (Config
   refusal, argv quoting, CRLF in expected output) and fix it where it is.
3. runner, cli and run-supervisor tests: `mkdtemp('/tmp/fgos-...')`, `dir-differs-from-cwd` with Windows paths,
   `spawnSync /usr/bin/git`, UNIX-socket fixtures that Windows refuses (`listen EACCES ... herdr.sock`): the fixture must
   use a transport the platform has (a named pipe, or a loopback TCP port, whichever the port under test accepts), and the
   production code that names a socket path must be able to name it.
4. Cases that only fail because Config or the Event Store refuse are phases 1 and 2: do not touch them; list them in the
   report as consequences.
5. Prove on a Windows scratch run: the files of the footprint.

## Validation

Windows scratch run: the files of the footprint green except named consequences of phases 1 to 3, which phase 9 re-measures.

## Risk and rollback

Launcher text is user-facing on Windows installs; the `fgctl` tests and the external-consumer proof
(`scripts/ci-external-consumer.ps1`) must stay green. One revert per commit.
