#!/usr/bin/env node
// bin/fgos.mjs — legacy-node payload entry for fgOS.
//
// Ownership boundary: This file is the `legacy-node` payload entry, staged whole
// under a release's `components.legacyNode.root` and exec'd by the Rust host at
// `components.legacyNode.entry` — never relocated, never renamed in the source tree.
// The Rust host resolves this file only through the release manifest's
// `components.legacyNode` fields, never PATH, never cwd, never hardcoded outside
// the manifest. Global npm `bin.fgos` and fallback `node bin/fgos.mjs` remain
// compatibility channels that call this file directly.
//
// Every verb is served by the native host. This entry runs none: it hands a help call to the host, names the hook
// kinds the host serves, and refuses every other call with a categorized exit code (R4) read from
// packages/host-runtime/contracts/exit-codes.v1.json, the table the host embeds too. It never writes to `.fgos/`.

import fs from 'node:fs';

const readContract = (name) => JSON.parse(fs.readFileSync(new URL(`../packages/host-runtime/contracts/${name}`, import.meta.url), 'utf8'));
const MANIFEST = readContract('command-manifest.json');
const ROUTES = readContract('command-routes.json');
const EXIT_CODES = readContract('exit-codes.v1.json').categories;

// ─── --help: the host answers it, this channel only hands the call over ─────────────────────────────────
// The verb manifest is rendered once, by the native host (apps/fgos/src/help.rs, from
// packages/host-runtime/contracts/command-manifest.json). An exact `--help` or `-h` token anywhere on the line is
// help, even where the parser would take it as a flag's value, and help never runs a verb. Without a host this
// direct-node channel has nothing to render, so it refuses with a pointer instead of printing a second copy.
const HELP_TOKENS = ['--help', '-h'];

async function forwardHelp() {
  const { runHostInherited } = await import('../src/native/host-bin.mjs');
  const result = runHostInherited(process.argv.slice(2));
  if (result.status !== undefined) {
    process.exitCode = result.status;
  } else if (result.code === 'host-unavailable') {
    process.stderr.write('fgos: help is served by the native fgOS host, which was not found. Use the installed `fgos`, or `npm run fgos:dev -- <verb> --help` from a checkout.\n');
    process.exitCode = 4;
  } else {
    process.stderr.write(`fgos: could not run the native fgOS host for help: ${result.message}\n`);
    process.exitCode = 4;
  }
}

// Every hook kind is served by the native host; this channel only names them.
function handleHook(rest) {
  const [kind] = rest;
  const kinds = ROUTES.hook.native_subcommands;
  if (!kind) {
    process.stdout.write(
      `Usage: fgos hook <${kinds.join('|')}> [--format=standard|agy]\n\n` +
        'Execute managed hook guards for supported coding agents (Claude, Codex, AGY, OMP, Pi).\n',
    );
    process.exitCode = 0;
    return;
  }
  if (kinds.includes(kind)) {
    process.stderr.write(`Error: hook kind "${kind}" is served by the native fgos host; this direct-node channel does not run it. Run it through the project shim (.fgos/installation/bin/fgos hook ${kind}).\n`);
  } else {
    process.stderr.write(`Error: Unknown hook kind "${kind}". Allowed kinds: ${kinds.join(', ')}\n`);
  }
  process.exitCode = 1;
}

async function main() {
  const [, , verb, ...rest] = process.argv;
  // Same rule as the Rust host: any exact `--help`/`-h` token asks for help, `hook` included.
  if (verb === '--help' || verb === '-h' || HELP_TOKENS.some((token) => rest.includes(token))) {
    await forwardHelp();
    return;
  }
  if (verb === 'hook') {
    handleHook(rest);
    return;
  }
  // Diagnostics go to stderr only: stdout stays empty, so a consumer can trust "stdout parses" as "success".
  if (Object.hasOwn(ROUTES, verb ?? '')) {
    process.stderr.write(`fgos: "${verb}" is only available in the native fgOS host. Install a release with "fgctl init" (https://github.com/vantt/forgent#install).\n`);
    process.exitCode = 4;
    return;
  }
  process.stderr.write(`fgos: unknown verb "${verb ?? ''}". Usage: fgos <${MANIFEST.commands.map((e) => e.name).join('|')}> ...\n`);
  process.exitCode = EXIT_CODES.validation;
}

main();
