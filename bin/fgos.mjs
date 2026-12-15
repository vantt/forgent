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

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { StoreError, categoryOf, withFaultClass } from '../src/util/store-error.mjs';
import { EXIT_CODES } from '../src/cli/exit-codes.mjs';
import { exitCodeOf } from '../src/cli/verb-exit.mjs';
import { knowledgeFindings } from '../src/report/knowledge-lints.mjs';
import { computeDecisionIndex, generateDecisionIndex, staleRoleFieldHolders } from '../src/report/decision-index.mjs';
import { renderLockedDecisionsTable } from '../src/report/context-render.mjs';
import { wrapEnvelope } from '../src/state/envelope.mjs';
import { loadRunnerConfigForDir } from '../src/native/execution-door.mjs';
import { currentDispatchDepth } from '../src/native/dispatch-depth.mjs';

import { resolveInvocationRoot } from '../src/runner/paths.mjs';
import { fgosDirFromRoot } from '../src/convention/fgos-file-registry.mjs';
import { generateEnduserDocsIndex } from '../src/report/enduser-index-generate.mjs';
import { runWithEventStoreLifecycle } from '../src/event-store/maintenance.mjs';
import { runGoalCheck } from '../src/runner/goal-check.mjs';
import { isWorkingTreeClean as isMainTreeClean } from '../src/runner/merge.mjs';
import { unknownFlagMessage } from '../src/cli/flag-check.mjs';
import { parseArgs } from '../src/cli/parse-args.mjs';
import { isMainWorktree, admitStoreAccess, currentHead, resolveRefSha } from '../src/runner/worktree.mjs';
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

// `currentHead`/`resolveRefSha` live in src/runner/worktree.mjs (tsk-49i
// D3) — the merge-cluster use cases need the identical reads, and a use
// case cannot import back up into this entry file.

// `return`'s per-item gate — scoped to `cwd`'s OWN subtree, never the whole
// real repo (`cwd` is the item's working directory, not necessarily the git
// top-level: STR60 dogfood-fixture has `.fgos` under `repo/dogfood-fixture/`,
// real top-level at `repo/`; an unrelated uncommitted file elsewhere in the
// repo must never block a return for THIS item). Delegates to merge.mjs's
// isWorkingTreeClean (imported above as isMainTreeClean) with `scope:
// 'subtree'` — the single shared implementation `approve`'s whole-repo gate
// also uses, so both gates share one prefix computation and one `.fgos/`
// exclusion rule instead of two.
function isWorkingTreeClean(cwd, ownFileSet = null) {
  return isMainTreeClean(cwd, ownFileSet, { scope: 'subtree' });
}

// The gh binary the GitHub transport shells out to (github-adapter D2). Tests
// substitute a fake executable through FGOS_GH_COMMAND; production leaves it
// unset and the real `gh` on PATH is used.
function ghCommandOpts() {
  return { ghCommand: process.env.FGOS_GH_COMMAND || 'gh' };
}

// A bare `--flag` (no value) parses to boolean `true` (see parseArgs below);
// treat that the same as an empty string — both mean "no value was given"
// and must be refused as validation (exit 4), not passed downstream where a
// lower layer might misclassify it as a different exit category.
function requireField(value, message) {
  if (value === undefined || value === null || value === '' || value === true) {
    throw new StoreError('validation', message);
  }
  return value;
}

// Codes of a malformed head or rotation argument: refused as validation, never as a failed start.

// Same rule as requireField but for a flag that is legitimately optional
// when omitted entirely — only a bare or empty value (given but malformed)
// is refused.
function optionalField(value, message) {
  if (value === undefined) return undefined;
  return requireField(value, message);
}

// tsk-6c2 D3: retry-with-backoff on main-checkout-lock contention is
// default ON for take/pick/approve -- no flag needed. Bare `--wait` (no
// value) is a harmless no-op alias for the default. `--no-wait` is the
// opt-out, restoring today's exact immediate-fail-on-HELD behavior.
//
// tsk-2rf D2/D3: an *explicit* `--wait <ms>` is the true wall-clock
// ceiling for the merge lock wait (`landRunnerItem`'s `lockWaitMs`) --
// not capped by the lock's own remainingTtlMs -- so a caller who
// knows the holder is a legitimate long-running session can outlast it.
// MAX_WAIT_MS bounds that ceiling: a mistyped value must not hang a CLI
// call near-indefinitely against a holder that never actually releases.
const MAX_WAIT_MS = 15 * 60 * 1000; // 900000ms, tsk-2rf D3

function parseWaitFlags(flags, verbName) {
  const noWait = Boolean(flags['no-wait']);
  let waitMs;
  if (flags.wait !== undefined && flags.wait !== true) {
    waitMs = Number(flags.wait);
    if (!Number.isFinite(waitMs) || waitMs <= 0) {
      throw new StoreError('validation', `${verbName} --wait must be a positive number of milliseconds (got "${flags.wait}").`);
    }
    if (waitMs > MAX_WAIT_MS) {
      throw new StoreError('validation', `${verbName} --wait must be at most ${MAX_WAIT_MS}ms (15 min) (got "${flags.wait}").`);
    }
  }
  return { noWait, waitMs };
}

// Shared --timeout/--no-timeout resolution for approve/sync-root
// (tsk-3vo D2/D3/D5): omitting both falls back to the runner
// config's own timeoutMs -- the same value and the same runGoalCheck
// primitive the runner loop already uses at loop.mjs -- instead of
// silently running verify unbounded, which used to leave a hung verify
// command with no diagnosis and the main-checkout lock held until TTL
// expiry. --no-timeout is the only way left to opt into an actually-
// unbounded verify run. Every call site passes `path.dirname(dir)`, not
// `process.cwd()` (tsk-5hv, found by fgos-coding-implement): same
// worktree-blindness fix as `discover`/`decompose` above -- `dir` already
// reflects `--dir` when a skill passes it explicitly, `process.cwd()`
// never does.
// The ONE place the merge cluster's shared flags become a structured
// options object (tsk-49i D3). `merge next` forwards this whole object down
// to `approve`/`sync-root` unchanged rather than re-reading `flags` at each
// hop: the old code passed the raw `flags` bag through a recursive
// `runVerb('approve', flags, ...)` call, and re-enumerating options at each
// new call site is exactly where one gets silently dropped and an
// unattended run quietly changes behavior.
//
// `verb` names the calling verb because two of the parsers below put it in
// their own refusal messages — forwarding from `merge next` therefore
// builds the target verb's options with THAT verb's name, matching what the
// recursive `runVerb` call produced before.
// `resolveTimeoutMs` and `resolveWaitFlags` are thunks, not resolved
// values, and that is load-bearing. Both of the parsers behind them can
// refuse, and `resolveVerifyTimeoutMs` additionally falls through to
// `loadRunnerConfigForDir`, which can refuse a broken config file.
// Resolving either while building the options would move that refusal ahead of every
// guard the use case runs:
//
//   - `sync-root` used to parse both only AFTER its item/worktree/branch/
//     Iron-Law guards, so a refusal there named the real problem and
//     touched nothing.
//   - `merge next` used to reach either one ONLY by actually recursing into
//     `approve`/`sync-root`, so an idle `{picked: null}` turn parsed no
//     flags and wrote nothing. Parsing eagerly turned a stale `--wait` on
//     an idle turn into exit 4, breaking the pool-empty shape merge-loop
//     reads (tsk-2fx); the same eagerness did it for `--timeout` first
//     (tsk-55f).
//
// Each use case calls these at exactly the point its old case block called
// `parseWaitFlags`/`resolveVerifyTimeoutMs`.
function parseMergeClusterOptions(verb, flags, dir, extra = {}) {
  return {
    resolveTimeoutMs: () => resolveVerifyTimeoutMs(verb, flags, path.dirname(dir)),
    resolveWaitFlags: () => parseWaitFlags(flags, verb),
    acknowledgeIronLaw: flags['acknowledge-iron-law'] === true,
    acknowledgeDrift: flags['acknowledge-drift'] === true,
    github: Boolean(flags.github),
    prNumber: flags.pr,
    ...ghCommandOpts(),
    ...extra,
  };
}

function resolveVerifyTimeoutMs(verb, flags, repoRoot) {
  const timeoutFlag = optionalField(
    flags.timeout,
    `${verb} --timeout requires a numeric millisecond value (omit both --timeout and --no-timeout to use the configured default; pass --no-timeout for no limit)`,
  );
  const noTimeout = flags['no-timeout'] !== undefined;
  if (noTimeout && timeoutFlag !== undefined) {
    throw new StoreError('validation', `${verb}: --timeout and --no-timeout are mutually exclusive -- pass at most one.`);
  }
  if (noTimeout) {
    return undefined;
  }
  if (timeoutFlag !== undefined) {
    const timeoutMs = Number(timeoutFlag);
    if (!Number.isFinite(timeoutMs) || timeoutMs <= 0) {
      throw new StoreError('validation', `${verb} --timeout must be a positive number of milliseconds (got "${timeoutFlag}").`);
    }
    return timeoutMs;
  }
  // The config is the main checkout's; a session worktree reaches it only through a `.fgos` link, which the door refuses.
  return loadRunnerConfigForDir(mainCheckoutRootAt(repoRoot)).timeoutMs;
}

async function runVerb(verb, flags, positional, dir, rawArgv = process.argv.slice(3)) {
  switch (verb) {
    // Request-class per D1: a
    // pure read. Merge-readiness ranking (docs/history/merge-standardization/
    // CONTEXT.md/plan.md): "list" surfaces which `proposed` items are
    // actually ready to merge right now (dependency-wait gate clear, no
    // footprint conflict), ordered by `rankImpact`, alongside which ones are
    // still waiting on an unmerged dep and which are footprint-conflicted.
    // Wraps `mergeReadiness` (`src/state/graph-harness.mjs`) — never
    // reimplements the ranking here.
    case 'merge': {
      const sub = requireField(positional[0], 'merge requires a sub-verb: fgos merge <list|next>');
      if (sub === 'list') {
        const { mergeList } = await import('../src/verbs/merge/merge.mjs');
        return mergeList({ dir, cwd: process.cwd() });
      }
      if (sub === 'next') {
        // Same `--trust-dir` resolution `approve`/`sync-root` apply to
        // themselves — `merge next` used to reach them by re-dispatching
        // through runVerb with the raw flags, which re-derived exactly
        // this value on the way in.
        const mergeRepoRoot = flags['trust-dir'] === true ? path.dirname(dir) : process.cwd();
        // Both option blocks are built here, once, and forwarded whole:
        // that is the whole point of parseMergeClusterOptions (tsk-49i
        // D3). Building them only on this branch keeps `merge list` free
        // of the timeout/wait parsing it never did before.
        const { mergeNext } = await import('../src/verbs/merge/merge.mjs');
        return await mergeNext(
          { dir, cwd: process.cwd(), repoRoot: mergeRepoRoot },
          {
            acknowledgeIronLaw: flags['acknowledge-iron-law'] === true,
            approveOptions: parseMergeClusterOptions('approve', flags, dir),
            syncRootOptions: parseMergeClusterOptions('sync-root', flags, dir),
          },
        );
      }
      throw new StoreError('validation', `merge: unknown sub-verb "${sub}" (known: list, next).`);
    }

    case 'rebuild': {
      const { rebuildStoreUseCase } = await import('../src/verbs/events/rebuild.mjs');
      return rebuildStoreUseCase(eventStoreContext(dir));
    }

    case 'approve': {
      const id = requireField(positional[0] ?? flags.id, 'approve requires an id: fgos approve <id> [--timeout <ms>|--no-timeout]');
      // repoRoot: process.cwd() by default -- the use case's guards then
      // refuse outright when cwd is any linked/session/ad-hoc worktree,
      // catching a merge that would otherwise land on that worktree's own
      // (possibly stale) checkout or a goal-check that verifies stale code
      // while claiming "verified on main" (the P44/review-260718 incident
      // history this file's own comments already document). --trust-dir
      // (tsk-4uj) opts into deriving repoRoot from --dir instead, the same
      // substitution as --dir elsewhere
      // -- but gated behind this explicit flag, never the unconditional
      // default, given approve's own incident history: the caller must say
      // it knows --dir is trustworthy rather than getting the relaxed
      // behavior silently. Byte-identical to today when the flag is
      // omitted.
      const repoRoot = flags['trust-dir'] === true ? path.dirname(dir) : process.cwd();
      const { approveUseCase } = await import('../src/verbs/merge/approve.mjs');
      return await approveUseCase(
        { dir, repoRoot },
        parseMergeClusterOptions('approve', flags, dir, { id }),
      );
    }

    // sync-root (tsk-50i, docs/history/tsk-3bn-merge-conductor-harness-v2/):
    // merges fgw/<root-id>'s current tip into its real target — `main`, or
    // fgw/<parentId> for a nested root — WITHOUT touching the root item's
    // own status/stage (CONTEXT.md's locked contract: this replaces the
    // ad-hoc `git merge` tsk-3bn's own origin incident required by hand).
    // Reuses `landRunnerItem`'s exact Land/verify path (constraint #1,
    // fgos-coding-validating's gate) — never a second bespoke merge mechanism.
    // Unlike `approve`'s root-into-main path, this never deletes fgw/<id>
    // afterward: the root stays open for further leaf merges.
    case 'sync-root': {
      const id = requireField(positional[0] ?? flags.id, 'sync-root requires a root-id: fgos sync-root <root-id>');
      // repoRoot: process.cwd() by default -- the use case's isMainWorktree
      // guard then refuses outright when cwd is any linked worktree,
      // catching a merge that would otherwise land on that worktree's own
      // (possibly stale) checkout. --trust-dir (tsk-4uj) opts into deriving
      // repoRoot from --dir instead -- but gated behind this
      // explicit flag here, never the unconditional default: sync-root's
      // guard is deliberate (mirrors approve's own discipline), so the caller must say it knows --dir is trustworthy
      // rather than getting the relaxed behavior silently. Byte-identical
      // to today when the flag is omitted.
      const repoRoot = flags['trust-dir'] === true ? path.dirname(dir) : process.cwd();
      const { syncRootUseCase } = await import('../src/verbs/merge/sync-root.mjs');
      return await syncRootUseCase({ dir, repoRoot }, parseMergeClusterOptions('sync-root', flags, dir, { id }));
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
// disconnected snapshot, run Land) is declared once on its registry entry: `store`, `mutatesStore`, `landsWork`
// (src/cli/command-registry.mjs). Nothing here keeps a verb list of its own.
//
// A worktree made outside fgOS's own lifecycle (a plain `git worktree add`, an external harness's worktree tool;
// never one fgOS made, which strips `.fgos/` per ADR0020) inherits
// a real but frozen-at-branch-point `.fgos/`. Because it exists, the `store: 'require'` refusal never fires and
// `dataDir()`'s cwd-strict resolution accepts the snapshot as the live store. Every invocation that writes the
// shared store says so with `mutatesStore` and is refused from there. Left unmarked on purpose: `doctor`,
// `uninstall` and `git` (they resolve the main checkout themselves), `tool` (writes only the local status overlay),
// and the verbs with a worktree guard of their own (`init`, `approve`, `sync-root`).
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
      landed: declared(entry?.landsWork, positional),
      recordFault: (triggerFaultClass, message) => recordInvocationFault({ fgosDir: dir, cwd: process.cwd(), verb, sub, faultClass: triggerFaultClass, message, argv: process.argv.slice(2) }),
      releaseLand: async (trustedMain) => {
        const { releaseRecordedLand } = await import('../src/runner/merge.mjs');
        for (const warning of releaseRecordedLand(trustedMain).warnings) process.stderr.write(`fgos: warning: Land candidate release: ${warning}\n`);
      },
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
