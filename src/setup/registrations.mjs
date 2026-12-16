// registrations.mjs — the doctor-check / fix registry (CONTEXT.md D1/D2,
// docs/history/setup-doctor-config-registry/): the one place a module declares
// a doctor check and/or a fix (D1). A new
// module registers by importing `registerCheck`/`registerFix` from this file
// and calling them at its own module-load time, or — for the handful of
// checks fgOS ships with — by being registered directly below.
//
// `check` and `fix` registrations are independent (D2): a module may register
// only a check, only a fix, or both — never a forced pairing. Config is not
// registered here: the standard (core/config-standard) holds every default and
// the schemas (core/config-schema) every shape rule, both read through the
// config door. A check below reads the effective value through the facade only
// when it enforces a rule a schema cannot state; the rows over the config files
// themselves are the Rust host's (the config crate's rows, judged in process).
//
// `fgos doctor --fix` (bin/fgos.mjs) runs every registered fix via `runFixes`
// below; `doctor` without `--fix` writes nothing.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { checkCompiledDomains } from '../state/domain-compile.mjs';
import { resolveMainCheckoutRoot } from '../runner/paths.mjs';
import { readConfig } from '../config/facade.mjs';
// Live, mutated-in-place arrays (never reassigned) so a registration added
// after this module first evaluates — e.g. from a test, or from another
// module imported later in the same process — is visible through every
// existing import of `DOCTOR_CHECKS` (ESM exports are live bindings
// to the same array object, not a snapshot).
export const DOCTOR_CHECKS = [];
export const FIX_REGISTRATIONS = [];

/**
 * The effective value of one config section for the project at `cwd` (project over global over the standard),
 * as ordinary objects: the facade's results have no prototype, which the check code below does not expect. A
 * refused file throws a ConfigDoorError, which `registerCheck` turns into a failed row.
 */
export function effectiveSection(cwd, section) {
  const value = readConfig({ projectRoot: cwd, sections: [section] }).value[section];
  return value === undefined ? undefined : JSON.parse(JSON.stringify(value));
}

/**
 * Register a doctor check (D1/D2). `id` must be unique among registered
 * checks — a duplicate is a programming error (two modules picked the same
 * name), not a runtime condition to degrade gracefully on, so it throws.
 */
export function registerCheck({ id, check }) {
  if (typeof id !== 'string' || !id.trim()) {
    throw new Error('registerCheck requires a non-empty id');
  }
  if (DOCTOR_CHECKS.some((entry) => entry.id === id)) {
    throw new Error(`registerCheck: "${id}" is already registered`);
  }
  if (typeof check !== 'function') {
    throw new Error(`registerCheck("${id}") requires a check function`);
  }
  // A check that throws (an unreadable store, a refused clone) fails its own row; it never stops the rest of the run.
  DOCTOR_CHECKS.push({ id, check(cwd) {
    const failed = error => ({ passed: false, message: error.message });
    try {
      const result = check(cwd);
      return result && typeof result.then === 'function' ? result.catch(failed) : result;
    } catch (error) { return failed(error); }
  } });
}

/**
 * Register a fix (D3, docs/history/doctor-fix-gate-bypass/CONTEXT.md):
 * `fix` is a function `(cwd) => { changed, message }` that repairs whatever
 * this entry's own `check` (if any) reports as failing — idempotent, and
 * scoped only to this entry's own concern, never another entry's. `fix`
 * registration is independent of `check`/`configDefault` (same D2 style
 * those two already follow) — a module may register any subset of the
 * three.
 *
 * Which rows a fix repairs is the registry's (`repairs` in doctor-registry.v1.json); this module keeps the body.
 */
export function registerFix({ id, fix }) {
  if (typeof id !== 'string' || !id.trim()) {
    throw new Error('registerFix requires a non-empty id');
  }
  if (FIX_REGISTRATIONS.some((entry) => entry.id === id)) {
    throw new Error(`registerFix: "${id}" is already registered`);
  }
  if (typeof fix !== 'function') {
    throw new Error(`registerFix("${id}") requires a fix function`);
  }
  FIX_REGISTRATIONS.push({ id, fix });
}

/**
 * Run registered fixes against `cwd`: every one, or the `fixes` given. Each fix's own `{changed, message}` is
 * reported per entry. The order is the caller's: the host runs them in the registry's order
 * (packages/distribution/contracts/doctor-registry.v1.json) through `runBridged`.
 */
export function runFixes(cwd, fixes = FIX_REGISTRATIONS) {
  return fixes.map(({ id, fix }) => {
    try {
      const { changed, message } = fix(cwd);
      return { id, changed, message };
    } catch (error) { return { id, changed: false, message: error.message }; }
  });
}

/**
 * One call of the host's Node rows bridge (src/setup/doctor-bridge.mjs): the bodies of the rows or fixes the
 * registry still gives to Node, run in the order the host asked and nothing else. `phase` is `fix` (every id is a
 * fix id; `onResult` gets `{ id, changed, message }` per fix) or `check` (every id is a row id; `onResult` gets
 * `{ id, passed, status?, message, fixCommand?, detail?, elapsedMs }` per row, judged in order). The level, the fix command of a failing row, `ok` and `next` are the host's: this
 * function derives none of them. An id with no body here is a refusal of the whole call, never a silent skip.
 */
export async function runBridged({ phase, ids, dir }, onResult) {
  if (phase === 'fix') {
    const bodies = ids.map((id) => FIX_REGISTRATIONS.find((entry) => entry.id === id) ?? null);
    const missing = ids.filter((_, at) => bodies[at] === null);
    if (missing.length > 0) throw new Error(`no fix body for ${missing.join(', ')}`);
    for (const result of runFixes(dir, bodies)) onResult(result);
    return;
  }
  if (phase !== 'check') throw new Error(`unknown phase "${phase}"`);
  const bodies = ids.map((id) => DOCTOR_CHECKS.find((entry) => entry.id === id) ?? null);
  const missing = ids.filter((_, at) => bodies[at] === null);
  if (missing.length > 0) throw new Error(`no row body for ${missing.join(', ')}`);
  for (const { id, check } of bodies) {
    // A check may return its result directly or as a promise (one drives promise-based runner code). One that
    // returns nothing usable fails its own row, as one that throws does, and never ends the call.
    let result;
    const started = performance.now();
    try { result = await check(dir); } catch (error) { result = { passed: false, message: error.message }; }
    if (typeof result?.passed !== 'boolean') result = { passed: false, message: `the row returned no verdict (${id})` };
    onResult({
      id,
      passed: result.passed,
      ...(result.status !== undefined && { status: result.status }),
      ...(result.message !== undefined && { message: result.message }),
      ...(result.fixCommand !== undefined && { fixCommand: result.fixCommand }),
      ...(result.detail !== undefined && { detail: result.detail }),
      elapsedMs: Math.round(performance.now() - started),
    });
  }
}

/**
 * The main checkout that owns `dir` — the directory holding the real `.git` —
 * or `null` when `dir` is not inside a git checkout at all.
 *
 * `--show-toplevel` is deliberately not used: inside a linked worktree it
 * returns that worktree's own root, and treating that as the shell
 * integration's home is what made every worktree earn its own `source` line,
 * one dead line left behind per removed worktree. `--git-common-dir` points
 * at the main checkout's `.git` from anywhere in the repo, so its parent is
 * the one location stable enough for a user's rc file to name. Same
 * resolution `scripts/fgos-shell-integration.sh` already uses, and the same
 * common-dir-parent shape as `worktree.mjs`'s `isMainWorktree`. Delegates to
 * `paths.mjs`'s `resolveMainCheckoutRoot` (tsk-5hv: extracted there so
 * `dispatch.mjs`/`scripts/project-agents.mjs` can reuse the identical
 * resolution without a circular import back into this module) — this
 * export's own name/signature stay unchanged for its existing callers.
 */
export function resolveMainCheckout(dir) {
  return resolveMainCheckoutRoot(dir);
}

/**
 * Absolute path to the sourceable shell-integration script, canonicalized to
 * the main checkout, or `null` when no stable location exists for it.
 *
 * Starts from this file's own on-disk location via `import.meta.url` — that
 * is the copy actually being executed, and the only one guaranteed to exist.
 * When that copy sits inside a linked worktree, the equivalent path in the
 * main checkout is returned instead, so a worktree never earns its own rc
 * line and `uninstall` recognises the line the checkout's script was sourced by.
 *
 * The `existsSync` guard keeps the canonical rewrite honest for a checkout
 * that is not fgOS's own — fgOS installed under another repo's
 * `node_modules/` resolves that repo as its main checkout, which has no
 * `scripts/` of its own; the executing copy's real path is correct there.
 *
 * `null` means the executing copy is not inside a git checkout at all (an
 * unpacked tarball, an npx cache, a bare temp copy). Such a location is
 * ephemeral by nature, so there is no path worth writing into a shell
 * profile that will outlive it.
 */
export function integrationScriptPath() {
  const executingCopy = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    '../../scripts/fgos-shell-integration.sh',
  );
  const mainCheckout = resolveMainCheckout(path.dirname(executingCopy));
  if (mainCheckout === null) {
    return null;
  }
  const canonical = path.join(mainCheckout, 'scripts', 'fgos-shell-integration.sh');
  return fs.existsSync(canonical) ? canonical : executingCopy;
}

// The definition tiers of a shipped release cannot change after build, so `npm test` judges them
// (test/setup/packaged-definitions.test.mjs, test/setup/registrations.test.mjs). No doctor row judges task-spec
// claims: a project supplies no task-specs or domain agents (decision 79 Q4), only `fgos/agents`.

// The Work lifecycle reads each domain's compiled.json (scripts/build-domain-registry.mjs) at
// import time. A missing or unreadable file breaks every command that resolves a domain; a stale
// one (YAML edited, not rebuilt) silently serves old steps; a YAML file that cannot be parsed
// cannot be compiled at all. This check names each of those per domain, compiling from the YAML
// with the same function the build uses.
export function checkDomainRegistryCompiled({ payloadRoot } = {}) {
  const { checked, problems } = checkCompiledDomains(payloadRoot);
  if (problems.length > 0) return { passed: false, message: problems.join('; ') };
  return { passed: true, message: `${checked} domain registr${checked === 1 ? 'y' : 'ies'} compiled, readable and in step with their YAML` };
}

registerCheck({
  id: 'domain-registry-compiled',
  check: () => checkDomainRegistryCompiled(),
});

// Run supervisor (docs/platform/run-supervisor/spec.md): the host routes with the containment driver agents
// run in, the runtime socket directory, attempts nobody holds (and the units awaiting resume) and the
// gate's kill grace with the cancel wait.
// `dispatch.gateKillGraceMs` and `dispatch.cancelWaitMs` take their values from the dispatch section of the standard and are never written by setup.
