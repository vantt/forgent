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
// bin/fgos.mjs — the fgos CLI: the single door onto `.fgos/` (per D3/D5).
//
// Audience (per CONTEXT.md Terms, single-door): a consumer that cannot be
// assumed to be an agent — so every outcome is a categorized exit code
// (R4), and callers should branch on the code, never on the message text.
//
// Exit codes (R4): The canonical exit-code table lives in src/cli/exit-codes.mjs's
// EXIT_CODES export (codes 2-5, 7-9 for store/preflight; 0=ok, 1=unexpected),
// src/runner/execution/outcome.mjs (execution outcomes: policy-refusal=4, provider-limit=10,
// execution-failure=11, partial-writes=12, blocked=13, findings=14; RUL99),
// plus src/runner/loop.mjs's EXIT_BUSY (code 6, runner-only state).
//
// This file never writes to `.fgos/` itself — every mutation goes through
// src/state/store.mjs, the sole write door.

import path from 'node:path';
import { StoreError, categoryOf, withFaultClass } from '../src/util/store-error.mjs';
import { EXIT_CODES } from '../src/cli/exit-codes.mjs';
import { exitCodeOf } from '../src/cli/verb-exit.mjs';
import { wrapEnvelope } from '../src/state/envelope.mjs';
import { currentDispatchDepth } from '../src/native/dispatch-depth.mjs';

import { resolveInvocationRoot } from '../src/runner/paths.mjs';
import { fgosDirFromRoot } from '../src/convention/fgos-file-registry.mjs';
import { runWithEventStoreLifecycle } from '../src/event-store/maintenance.mjs';
import { unknownFlagMessage } from '../src/cli/flag-check.mjs';
import { parseArgs } from '../src/cli/parse-args.mjs';
import { admitStoreAccess } from '../src/runner/worktree.mjs';
import { COMMAND_REGISTRY, declared, isNativeInvocation } from '../src/cli/command-registry.mjs';
import { recordInvocationFault } from '../src/observe/invocation-fault-log.mjs';

// The root a verb that acts on the main checkout takes, from `cwd` or from the checkout `--dir` names.
// `--dir` is taken as the project root the caller names.
function mainCheckoutRootOf(flags, cwd = process.cwd()) {
  return resolveInvocationRoot({ cwd, dir: flags.dir, policy: 'main-checkout' }).root;
}

// The main checkout of the repository `cwd` sits in (`cwd` itself outside a repository).
function mainCheckoutRootAt(cwd) {
  return mainCheckoutRootOf({}, cwd);
}

// What `rebuild` reads: the project the `.fgos` `dir` belongs to, and the main checkout that owns the store.
function eventStoreContext(dir) {
  const cwd = path.dirname(dir);
  return { cwd, trustedMain: mainCheckoutRootAt(cwd) };
}

async function runVerb(verb, flags, positional, dir, rawArgv = process.argv.slice(3)) {
  switch (verb) {
    case 'rebuild': {
      const { rebuildStoreUseCase } = await import('../src/verbs/events/rebuild.mjs');
      return rebuildStoreUseCase(eventStoreContext(dir));
    }

    default:
      throw new StoreError('validation', `unknown verb "${verb ?? ''}". Usage: fgos <${COMMAND_REGISTRY.map((e) => e.name).join('|')}> ...`);
  }
}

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

// What a verb does about the `.fgos/` store (refuse when missing, warn, open the Event Store, guard against a
// disconnected snapshot) is declared once on its registry entry: `store`, `mutatesStore`
// (src/cli/command-registry.mjs). Nothing here keeps a verb list of its own.
//
// A worktree made outside fgOS's own lifecycle (a plain `git worktree add`, an external harness's worktree tool;
// never one fgOS made, which strips `.fgos/` per ADR0020) inherits
// a real but frozen-at-branch-point `.fgos/`. Because it exists, the `store: 'require'` refusal never fires and
// `dataDir()`'s cwd-strict resolution accepts the snapshot as the live store. Every invocation that writes the
// shared store says so with `mutatesStore` and is refused from there. Left unmarked on purpose: `doctor`,
// `uninstall` and `git` (they resolve the main checkout themselves), `tool` (writes only the local status overlay),
// and the verbs with a worktree guard of their own (`init`).
// Every hook kind is served by the native host; this channel only names them.
async function handleHook(rest) {
  const [kind] = rest;
  const kinds = COMMAND_REGISTRY.find((e) => e.name === 'hook').native;
  if (!kind) {
    process.stdout.write(
      `Usage: fgos hook <${kinds.join('|')}> [--format=standard|agy]\n\n` +
        'Execute managed hook guards for supported coding agents (Claude, Codex, AGY, OMP, Pi).\n',
    );
    process.exit(0);
  }

  if (kinds.includes(kind)) {
    process.stderr.write(`Error: hook kind "${kind}" is served by the native fgos host; this direct-node channel does not run it. Run it through the project shim (.fgos/installation/bin/fgos hook ${kind}).\n`);
    process.exit(1);
  }
  process.stderr.write(`Error: Unknown hook kind "${kind}". Allowed kinds: ${kinds.join(', ')}\n`);
  process.exit(1);
}

async function main() {
  const [, , verb, ...rest] = process.argv;
  // Same rule as the Rust host: any exact `--help`/`-h` token asks for help, `hook` included.
  if (verb === '--help' || verb === '-h' || HELP_TOKENS.some((token) => rest.includes(token))) {
    await forwardHelp();
    return;
  }
  if (verb === 'hook') {
    await handleHook(rest);
    return;
  }

  // tsk-5z0: the catch below tells a malformed CALL apart from a verb's own refusal without reading `err.message`: an
  // error that carries a `faultClass` is a malformed call of that class, anything else is the verb answering
  // correctly. Each pre-handler stage marks its own errors through `withFaultClass` (a StoreError may also carry the
  // class from where it is thrown). `parseArgs` sits inside the try for exactly this reason: outside it, an arg-parse
  // fault never reached this catch at all and could not be recorded.
  let dir;
  // Set once the verb is known: whether it is itself a seal or publish child, and its sub-verb (the only argument the
  // fault record keeps by value).
  let sub;
  try {
    const { flags, positional } = withFaultClass('arg-parse', () => parseArgs(rest));

    const flagEntry = COMMAND_REGISTRY.find((e) => e.name === verb);
    withFaultClass('unknown-flag', () => {
      const unknownFlag = flagEntry && flagEntry.native !== true ? unknownFlagMessage(flagEntry, flags, positional) : null;
      if (unknownFlag) throw new StoreError('validation', unknownFlag);
    });

    dir = withFaultClass('dir-invalid', () => resolveInvocationRoot({ cwd: process.cwd(), dir: flags.dir, policy: verb === 'init' ? 'strict-cwd' : 'caller-tree' }).fgosDir);
    const entry = COMMAND_REGISTRY.find((e) => e.name === verb);
    if (isNativeInvocation(entry, positional)) {
      const served = entry.native === true ? verb : `${verb} ${positional[0]}`;
      process.stderr.write(`fgos: "${served}" is only available in the native fgOS host. Install a release with "fgctl init" (https://github.com/vantt/forgent#install).\n`);
      process.exit(4);
    }
    // Whether this verb may touch the store from here (missing store, disconnected snapshot, `init` in a worktree, an
    // empty-looking view) is one decision, `admitStoreAccess`; its refusals carry their own fault class.
    const { warning } = withFaultClass('dir-invalid', () => admitStoreAccess({
      verb, store: entry?.store, mutates: declared(entry?.mutatesStore, positional, flags), dir, cwd: process.cwd(), explicitDir: flags.dir !== undefined,
    }));
    if (warning) process.stderr.write(warning);
    // Past this line the verb's own handler runs, and its refusals ("work X
    // not found", an Iron Law trip, a held lock) are correct answers rather
    // than misuse — so nothing there is recorded. The one exception is an
    // unknown verb: its error is thrown deep inside `runVerb`, where nothing
    // else would file it as a malformed call, but the registry lookup above
    // already answers it, so the stage below marks it. The error itself still
    // comes from `runVerb` unchanged.
    // The Event Store lifecycle (spec §16) wraps the verb, its answer and its exit code; the verb's own registry entry
    // says whether it opens the store, ran Land, or is itself a seal or publish child.
    sub = entry?.subcommands && Object.hasOwn(entry.subcommands, positional[0]) ? positional[0] : undefined;
    await withFaultClass(entry ? null : 'unknown-verb', () => runWithEventStoreLifecycle({
      cwd: path.dirname(dir),
      // Resolved only for a verb that opens the store, and only once: it runs Git.
      trustedMain: () => mainCheckoutRootAt(path.dirname(dir)),
      dispatched: currentDispatchDepth() > 0,
      opensStore: !!entry && entry.store !== 'none',
      creating: verb === 'init',
      recordFault: (triggerFaultClass, message) => recordInvocationFault({ fgosDir: dir, cwd: process.cwd(), verb, sub, faultClass: triggerFaultClass, message, argv: process.argv.slice(2) }),
    }, async () => {
      const data = await runVerb(verb, flags, positional, dir, rest);
      process.stdout.write(`${JSON.stringify(wrapEnvelope(data), null, 2)}\n`);
      // The exit code is the verb's own call (`exitCodeOf` (src/cli/verb-exit.mjs)): outcome verbs map to the canonical execution
      // codes (RUL99), `doctor --strict` on a failing check. The default is 0.
      process.exitCode = exitCodeOf(verb, data, { positional, flags });
    }));
  } catch (err) {
    // tsk-5z0: record before reporting, and only say the record exists when
    // one actually landed — `recordInvocationFault` returns null when the
    // fault is a verb's own refusal, when there is no store to write to, or
    // when the write itself failed. It never throws, so the two statements
    // below stay exactly what they were.
    const recorded = recordInvocationFault({
      fgosDir: dir,
      cwd: process.cwd(),
      verb,
      sub,
      faultClass: err.faultClass ?? null,
      message: err.message,
      argv: process.argv.slice(2),
    });
    process.stderr.write(`fgos: ${err.message}\n`);
    if (recorded) {
      process.stderr.write(`fgos: invocation fault recorded to ${recorded}\n`);
    }
    const { DispatchError } = await import('../src/native/dispatch-error.mjs');
    if (err instanceof DispatchError) {
      process.exitCode = 1;
    } else {
      process.exitCode = EXIT_CODES[categoryOf(err)] ?? 1;
    }
  }
}

main();
