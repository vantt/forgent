// test-git-config-guard.mjs -- preloaded (`node --test --import`) into every test file's process
// by scripts/run-tests.mjs. A fixture that runs git must do it inside its own temporary repository.
// A call that would reach the checkout running the suite -- a `git config` write or `worktree add`
// from a missing or empty cwd, a fixture whose `git init` did not happen, a linked worktree that
// shares the checkout's config, or ANY non-read git call whose repository is selected by GIT_DIR,
// GIT_COMMON_DIR or --git-dir (git exports GIT_DIR to hooks and to children started inside a linked
// worktree; a GIT_DIR that does not end in /.git makes `git init` write core.bare=true into the
// real repository) -- is refused here by name instead of silently rewriting the real repository.
//
// What it guards: git spawns started from this process through child_process (execFileSync,
// execFile, spawnSync, spawn, execSync, exec). The repository is resolved the way git does: --git-dir
// beats GIT_DIR, a relative path resolves after every -C, --work-tree never selects a repository,
// `config --file` is judged by its target file. The preload also deletes GIT_DIR, GIT_WORK_TREE,
// GIT_COMMON_DIR and GIT_INDEX_FILE from this process's environment so a fixture's children never
// inherit them. When the repository of a write-capable call cannot be resolved the call is refused.
// A grandchild process is not reached; the run-tests door snapshots the checkout's identity keys
// around the whole run for those.

import childProcess from 'node:child_process';
import fs from 'node:fs';
import module from 'node:module';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { repositoryDirs } from './git-dir-layout.mjs';

const GLOBAL_SCOPE_FLAGS = new Set(['--global', '--system']);
// Options before the subcommand that consume the next argv element. git takes --exec-path (and the gone
// --super-prefix) only in the `--opt=value` form (a bare `git --exec-path` prints the path), so those are
// single tokens and never swallow the following word. --config-env and --attr-source also accept a separate
// value (`--config-env core.bare=FOO`, `--attr-source HEAD`), so they are listed here; their `--opt=...` form
// is one token.
const VALUE_OPTIONS = new Set(['-C', '-c', '--git-dir', '--work-tree', '--namespace', '--config-env', '--attr-source']);
// `git config` options that consume the next argv element (so it is not a positional).
const CONFIG_VALUE_FLAGS = new Set(['--type', '--default', '--blob', '--comment']);
// Subcommands that never write the repository they run in.
const READ_SUBCOMMANDS = new Set([
  'status', 'log', 'show', 'diff', 'rev-parse', 'rev-list', 'ls-files', 'ls-tree', 'cat-file', 'show-ref',
  'describe', 'blame', 'grep', 'merge-base', 'for-each-ref', 'name-rev', 'diff-tree', 'diff-index',
  'version', 'help', 'var', 'check-ref-format', 'shortlog', 'whatchanged', 'count-objects', 'verify-pack',
]);

/** One git argv: `{ dirs, gitDir, sub, rest, malformed }` -- the -C chain, --git-dir, the subcommand and its arguments. */
function parseGit(args) {
  const argv = args.map(String);
  const dirs = [];
  let gitDir;
  let malformed = false;
  let i = 0;
  for (; i < argv.length; i += 1) {
    const arg = argv[i];
    if (VALUE_OPTIONS.has(arg)) {
      if (i + 1 >= argv.length) { malformed = true; i = argv.length; break; }
      i += 1;
      if (arg === '-C') dirs.push(argv[i]);
      else if (arg === '--git-dir') gitDir = argv[i];
      continue;
    }
    if (arg.startsWith('--git-dir=')) { gitDir = arg.slice('--git-dir='.length); continue; }
    if (arg.startsWith('-')) continue;
    break;
  }
  return { dirs, gitDir, sub: argv[i], rest: argv.slice(i + 1), malformed };
}

const selection = (parsed) => (parsed.gitDir === undefined ? {} : { gitDir: parsed.gitDir });

/** `git worktree add` found in one argv: `{ dirs: string[] }` (plus `gitDir` when --git-dir is given), else null. */
export function parseGitWorktreeAdd(args) {
  const parsed = parseGit(args);
  return parsed.sub === 'worktree' && parsed.rest[0] === 'add' ? { dirs: parsed.dirs, ...selection(parsed) } : null;
}

/**
 * `git config` writes found in one argv: `{ dirs, globalScope }` (plus `gitDir` when --git-dir is given
 * and `file` when --file/-f names the target), else null for a read.
 */
export function parseGitConfigWrite(args) {
  const parsed = parseGit(args);
  if (parsed.sub !== 'config') return null;
  const positional = [];
  const flags = [];
  let file;
  for (let i = 0; i < parsed.rest.length; i += 1) {
    const arg = parsed.rest[i];
    if (arg === '--file' || arg === '-f') { file = parsed.rest[i + 1] ?? ''; i += 1; flags.push('--file'); continue; }
    if (arg.startsWith('--file=')) { file = arg.slice('--file='.length); flags.push('--file'); continue; }
    if (CONFIG_VALUE_FLAGS.has(arg)) { i += 1; continue; }
    if (arg.startsWith('-')) flags.push(arg);
    else positional.push(arg);
  }
  if (flags.some((a) => a === '--list' || a === '-l' || a.startsWith('--get'))) return null;
  // `git config <name>` alone reads; a write needs a value, --unset*, --add, --replace-all, --edit, --rename/remove-section.
  const explicitWrite = flags.some((a) => /^--(unset|unset-all|add|replace-all|edit|rename-section|remove-section)$|^-e$/.test(a));
  if (!explicitWrite && positional.length < 2) return null;
  return { dirs: parsed.dirs, globalScope: flags.some((a) => GLOBAL_SCOPE_FLAGS.has(a)), ...selection(parsed), ...(file === undefined ? {} : { file }) };
}

/** Every `git ...` segment of a shell string: `{ args, assigns }` (best effort: whitespace, quotes, leading VAR=value words). */
function shellGitSegments(command) {
  const segments = [];
  for (const piece of String(command).split(/&&|\|\||;|\n/)) {
    const words = piece.match(/"[^"]*"|'[^']*'|\S+/g)?.map((w) => w.replace(/^(["'])(.*)\1$/, '$2')) ?? [];
    const assigns = {};
    while (words.length && (/^[A-Za-z_][A-Za-z0-9_]*=/.test(words[0]) || words[0] === 'env')) {
      const word = words.shift();
      if (word !== 'env') assigns[word.slice(0, word.indexOf('='))] = word.slice(word.indexOf('=') + 1);
    }
    if (words[0] === 'git') segments.push({ args: words.slice(1), assigns });
  }
  return segments;
}

/** The environment a spawn gives git: its own `env` (or this process's) plus a shell string's VAR=value prefixes. */
function withAssigns(spawnEnv, assigns) {
  return Object.keys(assigns).length === 0 ? spawnEnv : { ...(spawnEnv ?? process.env), ...assigns };
}

/** Drops the variables that select a repository other than the one a fixture runs in. */
export function dropRepositorySelection(env = process.env) {
  for (const key of ['GIT_DIR', 'GIT_WORK_TREE', 'GIT_COMMON_DIR', 'GIT_INDEX_FILE']) delete env[key];
}

function realpathOrSelf(p) {
  try { return fs.realpathSync(p); } catch { return path.resolve(p); }
}

function isInside(child, parent) {
  const rel = path.relative(parent, child);
  return rel === '' || (!rel.startsWith('..') && !path.isAbsolute(rel));
}

/** The git directory a GIT_DIR / --git-dir value names (a `.git` file is followed), resolved from `base`. */
function selectedGitDir(value, base) {
  const target = path.resolve(base, value);
  let stat = null;
  try { stat = fs.statSync(target); } catch { /* a path that does not exist selects nothing real */ }
  if (stat?.isFile()) {
    const named = /^gitdir:\s*(.+?)\s*$/m.exec(fs.readFileSync(target, 'utf8'))?.[1];
    if (named) return realpathOrSelf(path.resolve(path.dirname(target), named));
  }
  return realpathOrSelf(target);
}

/**
 * Builds the check. `protectedCommonDir` is the git common dir of the checkout that must keep its
 * own config; which repository a directory belongs to is read from its Git layout on disk.
 */
export function createGitConfigGuard({ protectedCommonDir, tempRoots = defaultTempRoots(), env = process.env }) {
  const protectedDir = realpathOrSelf(protectedCommonDir);

  const known = new Map();
  function commonDirOf(dir) {
    if (!known.has(dir)) known.set(dir, repositoryDirs(dir)?.commonDir ?? null); // not a repository: git would fail on its own
    return known.get(dir);
  }

  function globalConfigIsDisposable() {
    const target = env.GIT_CONFIG_GLOBAL || env.HOME || os.homedir();
    return Boolean(target) && tempRoots.some((root) => isInside(realpathOrSelf(target), root));
  }

  const touchesProtected = (p) => isInside(realpathOrSelf(p), protectedDir);

  /**
   * Whether git, run with `parsed` from `cwd1` under `childEnv`, acts on a repository chosen by
   * --git-dir / GIT_DIR / GIT_COMMON_DIR: `null` when nothing is selected, else `{ protected }`.
   */
  function selectedRepository(parsed, cwd1, childEnv) {
    const gitDirValue = parsed.gitDir ?? childEnv.GIT_DIR; // the flag wins over the variable
    const commonValue = childEnv.GIT_COMMON_DIR;
    if (!gitDirValue && !commonValue) return null;
    let hit = false;
    if (gitDirValue) {
      const gitDir = selectedGitDir(String(gitDirValue), cwd1);
      let common = gitDir;
      try { common = realpathOrSelf(path.resolve(gitDir, fs.readFileSync(path.join(gitDir, 'commondir'), 'utf8').trim())); } catch { /* a main gitdir */ }
      hit ||= common === protectedDir || isInside(gitDir, protectedDir) || isInside(common, protectedDir);
    }
    if (commonValue) hit ||= isInside(selectedGitDir(String(commonValue), cwd1), protectedDir);
    return { protected: hit };
  }

  /** Throws when the argv (run from `cwd`) would reach the protected checkout. */
  return function assertNotProtected(args, cwd, spawnEnv) {
    const parsed = parseGit(args);
    const configWrite = parseGitConfigWrite(args);
    const worktreeAdd = parseGitWorktreeAdd(args) !== null;
    const isRead = parsed.sub === undefined
      || (parsed.sub === 'config' ? configWrite === null : READ_SUBCOMMANDS.has(parsed.sub) || (parsed.sub === 'worktree' && parsed.rest[0] === 'list'));
    const label = `git ${args.map(String).join(' ')}`;
    if (isRead && !parsed.malformed) return;
    const refuse = (why) => { throw new Error(`refusing "${label}": ${why}`); };
    if (configWrite?.globalScope && !configWrite.file) {
      if (!globalConfigIsDisposable()) refuse("a test must not write the machine's own git config; run it with HOME or GIT_CONFIG_GLOBAL inside a temporary directory");
      return;
    }
    try {
      if (parsed.malformed) refuse('its options are incomplete, so the repository it acts on cannot be resolved');
      const childEnv = spawnEnv ?? env;
      let cwd1 = path.resolve(cwd || process.cwd());
      for (const next of parsed.dirs) cwd1 = path.resolve(cwd1, next);
      if (configWrite?.file !== undefined) {
        // The target file, not a repository, receives the write.
        if (touchesProtected(path.resolve(cwd1, configWrite.file))) refuse(`it writes a config file inside the checkout running the suite (${protectedDir})`);
        return;
      }
      const selected = selectedRepository(parsed, cwd1, childEnv);
      if (selected?.protected) refuse(`its GIT_DIR, GIT_COMMON_DIR or --git-dir selects the checkout running the suite (${protectedDir}); a fixture must run git inside its own temporary repository with no GIT_* variables`);
      if (selected) return;
      if ((worktreeAdd || configWrite) && commonDirOf(cwd1) === protectedDir) {
        refuse(`in ${cwd1}: it resolves to the checkout running the suite (${protectedDir}); a fixture must pass an explicit cwd inside its own temporary repository`);
      }
    } catch (err) {
      if (/^refusing /.test(err?.message ?? '')) throw err;
      refuse(`the repository it acts on cannot be resolved (${err?.message ?? err}), so it is refused`);
    }
  };
}

function defaultTempRoots() {
  const roots = [os.tmpdir(), '/tmp', '/var/tmp', process.env.FGOS_TEST_FIXTURE_ROOT].filter(Boolean);
  return [...new Set(roots.map(realpathOrSelf))];
}

/**
 * Wraps every child_process spawn entry point so a git call that would reach the protected checkout
 * (see the header) throws before git runs. Shell strings are checked per `git ...` segment.
 */
export function installGitConfigGuard(cp, assertNotProtected) {
  const optsCwd = (maybeArgs, maybeOpts) => {
    const opts = Array.isArray(maybeArgs) ? maybeOpts : maybeArgs;
    return opts && typeof opts === 'object' && opts.cwd != null ? String(opts.cwd) : undefined;
  };
  const optsEnv = (maybeArgs, maybeOpts) => {
    const opts = Array.isArray(maybeArgs) ? maybeOpts : maybeArgs;
    return opts && typeof opts === 'object' && opts.env ? opts.env : undefined;
  };
  const isGit = (file) => path.basename(String(file)) === 'git' || path.basename(String(file)) === 'git.exe';
  const checkShell = (command, opts) => {
    for (const { args, assigns } of shellGitSegments(command)) assertNotProtected(args, optsCwd(opts), withAssigns(optsEnv(opts), assigns));
  };
  for (const name of ['execFileSync', 'execFile', 'spawnSync', 'spawn']) {
    const original = cp[name];
    cp[name] = function guardedGitSpawn(file, maybeArgs, maybeOpts, ...rest) {
      if (isGit(file) && Array.isArray(maybeArgs)) assertNotProtected(maybeArgs, optsCwd(maybeArgs, maybeOpts), optsEnv(maybeArgs, maybeOpts));
      return original.call(this, file, maybeArgs, maybeOpts, ...rest);
    };
    keepPromisify(cp[name], original, (file, args, opts) => { if (isGit(file) && Array.isArray(args)) assertNotProtected(args, optsCwd(args, opts), optsEnv(args, opts)); });
  }
  for (const name of ['execSync', 'exec']) {
    const original = cp[name];
    cp[name] = function guardedShell(command, maybeOpts, ...rest) {
      checkShell(command, maybeOpts);
      return original.call(this, command, maybeOpts, ...rest);
    };
    keepPromisify(cp[name], original, checkShell);
  }
}

/** `util.promisify(exec|execFile)` resolves `{ stdout, stderr }` through a custom symbol; keep it, guarded too. */
function keepPromisify(wrapped, original, check) {
  const custom = original[promisify.custom];
  if (typeof custom !== 'function') return;
  wrapped[promisify.custom] = function guardedPromisified(...args) {
    check(...args);
    return custom.apply(this, args);
  };
}

const CHECKOUT_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');

/** The preload entry: protect the checkout this file belongs to, and drop inherited repository selection. */
export function installForCheckout(root = CHECKOUT_ROOT) {
  dropRepositorySelection();
  const common = repositoryDirs(root)?.commonDir;
  if (!common) return false; // an unpacked copy with no repository has nothing to protect
  installGitConfigGuard(childProcess, createGitConfigGuard({ protectedCommonDir: common }));
  module.syncBuiltinESMExports();
  return true;
}

installForCheckout();
