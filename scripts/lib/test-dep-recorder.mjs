// test-dep-recorder.mjs -- preloaded (`node --test --import`) by scripts/run-tests.mjs only when a run is asked to
// record dependencies (FGOS_TEST_DEP_LOG set). It writes, for each test file, the repository paths that file's
// processes actually touched: every module loaded, every path read, listed, statted or probed through Node's `fs`,
// and every repository path handed to a child process (a script, a built binary). The record is the ground truth
// `fgos coding test` (the coding pack's dependency map) selects tests from: a test is affected by a change when the change touches a path in
// its record. A directory read or listing is recorded as the directory with a trailing slash, so a file created
// inside it later still reaches the test that listed it.
//
// Two kinds of directory entry. A LISTING (`readdir`, or a `git` child working in the checkout, which may list every
// file below its directory) depends on the names below the directory: `dir/`, the checkout root `./`. A HANDED
// directory (an argument of a child, or a copied tree) depends on their content too: `dir/` in `deps`, the root `**/`,
// and the directory is also named in the record's `trees` field (the root as `.`). `deps` holds only forms an older
// dependency map reads; `trees` is extra and it ignores it.
//
// A record is whole or it says so: each process writes a `start` line when it installs and its record when it exits, so
// a start with no end is a process that never wrote what it read, and `incomplete` marks a record whose process started
// a Node child without the recorder.
//
// The test file a process belongs to is `process.argv[1]` when it ends in `.test.mjs`; a child process started with
// the inherited env belongs to the same test file through FGOS_TEST_DEP_OWNER, and carries this preload through
// NODE_OPTIONS (the same way the write witness spreads). It sees Node `fs`, module loads and `child_process` only:
// a path a Rust binary or a shell reads is not seen, nor is a host started by a shell through a variable or PATH,
// by a generated non-Node script, or by native code, or a child killed by SIGKILL. A test that depends on files
// opened by a binary is mapped by the binary it starts, never by what the binary opens.

import childProcess from 'node:child_process';
import fs from 'node:fs';
import module from 'node:module';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const DEP_LOG_ENV = 'FGOS_TEST_DEP_LOG';
export const DEP_ROOT_ENV = 'FGOS_TEST_DEP_ROOT';
export const DEP_OWNER_ENV = 'FGOS_TEST_DEP_OWNER';

const SELF_IMPORT = `--import=${new URL(import.meta.url).href}`;
// Paths that are never a dependency worth recording: dependency installs, the git directory, run scratch.
const IGNORED_PREFIXES = ['node_modules/', '.git/', '.fgos/runtime/tmp/'];
// Programs whose use means "this test builds or runs the Rust workspace".
const TOOL_COMMANDS = new Set(['cargo', 'rustc']);
// `git` verbs that read the content of the files below their directory, not only their names.
const GIT_CONTENT_VERBS = new Set(['show', 'diff', 'grep', 'cat-file', 'status', 'archive']);
const GIT_VALUE_FLAGS = new Set(['-C', '-c', '--git-dir', '--work-tree', '--namespace']);
const SCRIPT_NAME = /\.[cm]?js$/;
const isNodeProgram = (value) => typeof value === 'string' && (value === process.execPath || /^node(\.exe)?$/.test(path.basename(value)));
// The workspace's own binaries: started from anywhere (a per-run cargo target outside the checkout included), the
// test depends on the crate that builds them (`verify.tests.rust.artifacts` names it).
const WORKSPACE_BINARIES = new Set(['fgos', 'fgctl', 'fgosd', 'fgos-message-bus']);

function install(logFile, root) {
  const owner = process.env[DEP_OWNER_ENV] || ownerOf(process.argv[1], root);
  if (!owner) return;
  process.env[DEP_OWNER_ENV] = owner;
  const deps = new Set();
  const trees = new Set();
  // Captured before any other preload wraps `fs`: writing the record is not a write the test made.
  const rawAppend = fs.appendFileSync;
  let incomplete = false;
  const write = (record) => {
    try { rawAppend(logFile, `${JSON.stringify(record)}\n`); } catch { /* the run reads whatever was written */ }
  };
  write({ owner, pid: process.pid, start: true, deps: [] });

  const toAbs = (value) => {
    try {
      if (typeof value === 'string') return path.resolve(value.startsWith('file:') ? fileURLToPath(value) : value);
      if (value instanceof URL) return value.protocol === 'file:' ? fileURLToPath(value) : null;
      if (Buffer.isBuffer(value)) return path.resolve(value.toString());
    } catch { /* not a path */ }
    return null;
  };
  // The repository path of `value`: '' for the checkout root, null outside it or in an ignored directory.
  const within = (value) => {
    const abs = toAbs(value);
    if (abs === null) return null;
    const rel = path.relative(root, abs).split(path.sep).join('/');
    if (rel.startsWith('..') || path.isAbsolute(rel)) return null;
    if (rel !== '' && IGNORED_PREFIXES.some((prefix) => `${rel}/`.startsWith(prefix) || rel.startsWith(prefix))) return null;
    return rel;
  };
  const note = (value, asDir = false) => {
    const rel = within(value);
    if (rel === null) return;
    if (rel === '') { if (asDir) deps.add('./'); return; }
    deps.add(asDir ? `${rel}/` : rel);
  };
  const noteTree = (value) => {
    const rel = within(value);
    if (rel === null) return;
    deps.add(rel === '' ? '**/' : `${rel}/`);
    trees.add(rel === '' ? '.' : rel);
  };

  // Capture unwrapped statSync before wrapping `fs` so checking whether a spawned arg is a directory records no probe.
  const rawStatSync = fs.statSync;
  const isDir = (value, cwd) => {
    try { return rawStatSync(path.resolve(cwd || process.cwd(), value)).isDirectory(); } catch { return false; }
  };
  const SHELLS = new Set(['sh', 'bash', 'dash', 'zsh']);
  const GIT_WORD = /(?:^|[\s;&|()'"\/])git(?=$|[\s;&|()'"])/;
  // Paths inside a shell string (`bash -c`, `options.shell`, `execSync`) that point at a workspace binary, not a dir.
  const SHELL_BINARY_PATH = /(?:^|[\s"'=])((?:\/|\.\.?\/|\.fgos\/|target\/|[A-Za-z]:[\\/])(?:[^\s"';&|()<>]*[\\/])?(?:fgos|fgctl|fgosd|fgos-message-bus))(?=$|[\s"';&|()<>])/g;
  const GIT_CONTENT = new RegExp(`(?:^|[\\s;&|()'"/])git(?:\\s+-[Cc]\\s+\\S+)*\\s+(?:${[...GIT_CONTENT_VERBS].join('|')})(?=$|[\\s;&|()'"])`);
  const NODE_WORD = /(?:^|[\s;&|()'"\/])node(?=$|[\s;&|()'"])/;
  const isFile = (abs) => {
    try { return rawStatSync(abs).isFile(); } catch { return false; }
  };
  // Whether a child given this environment carries the recorder; given none, it inherits this process's, which does.
  const records = (childEnv) => !childEnv
    || Boolean(childEnv[DEP_LOG_ENV] && childEnv[DEP_ROOT_ENV] && childEnv[DEP_OWNER_ENV] && String(childEnv.NODE_OPTIONS ?? '').includes(SELF_IMPORT));
  const noteShell = (script, cwd, childEnv) => {
    // A shell that runs git may list every file below the directory it works in, or read their content.
    if (GIT_CONTENT.test(script)) noteTree(cwd ?? process.cwd());
    else if (GIT_WORD.test(script)) note(cwd ?? process.cwd(), true);
    if (NODE_WORD.test(script) && !records(childEnv)) incomplete = true;
    for (const [, p] of script.matchAll(SHELL_BINARY_PATH)) if (!isDir(p, cwd)) deps.add(`rust:bin:${path.basename(p)}`);
  };

  // `fs` calls whose first argument is a path the process reads, probes or lists.
  const READS = ['readFile', 'readFileSync', 'stat', 'statSync', 'lstat', 'lstatSync', 'access', 'accessSync', 'exists',
    'existsSync', 'open', 'openSync', 'createReadStream', 'readlink', 'readlinkSync', 'realpath', 'realpathSync', 'opendir',
    'opendirSync', 'copyFile', 'copyFileSync', 'cp', 'cpSync'];
  const LISTS = ['readdir', 'readdirSync', 'opendir', 'opendirSync'];
  const wrap = (target, name, record) => {
    const original = target[name];
    if (typeof original !== 'function') return;
    target[name] = function recorded(...args) {
      try { record(...args); } catch { /* never throws */ }
      return original.apply(this, args);
    };
    for (const key of Reflect.ownKeys(original)) {
      if (key === 'length' || key === 'name' || key === 'prototype') continue;
      try { Object.defineProperty(target[name], key, Object.getOwnPropertyDescriptor(original, key)); } catch { /* not copyable */ }
    }
  };
  const COPIES = new Set(['cp', 'cpSync']);
  for (const name of READS) {
    const record = COPIES.has(name) ? (p) => { if (isDir(toAbs(p) ?? '')) noteTree(p); else note(p); } : (p) => note(p);
    wrap(fs, name, record);
    wrap(fs.promises, name, record);
  }
  for (const name of LISTS) {
    wrap(fs, name, (p) => note(p, true));
    wrap(fs.promises, name, (p) => note(p, true));
  }

  // A child process: the program, shell strings where a shell runs them, and repo paths or wrapper-passed binaries in args.
  const noteSpawn = (command, args, options) => {
    const cwd = toAbs(options?.cwd) ?? process.cwd();
    // `git` may list what is below its working directory (`-C` moves it), so that directory is a listing, not content.
    // Its version and the user's or machine's own config read no file there.
    const gitDirs = new Set();
    // What a relative argument is relative to.
    let base = cwd;
    if (typeof command === 'string') {
      const program = path.basename(command);
      if (TOOL_COMMANDS.has(program)) deps.add(`cmd:${program}`);
      if (WORKSPACE_BINARIES.has(program)) deps.add(`rust:bin:${program}`);
      // A script given as the command: run by its own first line, or the module a fork starts.
      if (path.isAbsolute(command)) note(command);
      else if (SCRIPT_NAME.test(command) && isFile(path.resolve(cwd, command))) note(path.resolve(cwd, command));
      if (program === 'git' || program === 'git.exe') {
        args.forEach((arg, i) => { if (arg === '-C' && typeof args[i + 1] === 'string') { base = path.resolve(base, args[i + 1]); gitDirs.add(i + 1); } });
        let at = 0;
        while (typeof args[at] === 'string' && args[at].startsWith('-')) at += GIT_VALUE_FLAGS.has(args[at]) ? 2 : 1;
        if (GIT_CONTENT_VERBS.has(args[at])) noteTree(base);
        else if (!(args.includes('--version') || (args.includes('config') && args.some((a) => a === '--global' || a === '--system')))) note(base, true);
      }
      if (options?.shell) noteShell([command, ...args].join(' '), cwd, options.env);
      const c = SHELLS.has(program) ? args.findIndex((a) => typeof a === 'string' && /^-[^-]*c/.test(a)) : -1;
      if (c !== -1 && typeof args[c + 1] === 'string') noteShell(args[c + 1], cwd, options?.env);
    }
    // A Node child, started directly, as a script or through a wrapper; asking its version runs nothing.
    const node = isNodeProgram(command) || SCRIPT_NAME.test(command ?? '') || args.some(isNodeProgram);
    if (node && !records(options?.env) && !(args.length > 0 && args.every((a) => a === '--version' || a === '-v'))) incomplete = true;
    args.forEach((arg, i) => {
      if (typeof arg !== 'string') return;
      // The path an argument carries: itself, or the value of `--flag=path`. A bare word (a subcommand) is no path.
      const value = arg.startsWith('-') ? arg.slice(arg.indexOf('=') + 1 || arg.length) : arg;
      const script = node && SCRIPT_NAME.test(value);
      if (!gitDirs.has(i) && (script || path.isAbsolute(value) || value === '.' || /^[^\s=]*[\\/][^\s]*$/.test(value))) {
        const target = path.resolve(base, value);
        if (isDir(target)) noteTree(target);
        else if (path.isAbsolute(value) || value.startsWith('./') || isFile(target)) note(target);
      }
      // A wrapper process (`env`, `setsid`, `bwrap`) carries the started binary in its args rather than `command`.
      if (!arg.startsWith('-') && !arg.includes('=') && /[\\/]/.test(arg)) {
        const bin = path.basename(arg);
        if (WORKSPACE_BINARIES.has(bin) && !isDir(arg, options?.cwd)) deps.add(`rust:bin:${bin}`);
      }
    });
  };
  for (const name of ['spawn', 'spawnSync', 'execFile', 'execFileSync', 'fork']) {
    wrap(childProcess, name, (cmd, args, ...rest) => noteSpawn(cmd, Array.isArray(args) ? args : [], Array.isArray(args) ? rest[0] : args));
  }
  // `exec` forwards to `execFile` with `options.shell` set (staying unwrapped preserves `util.promisify.custom`); `execSync` does not.
  wrap(childProcess, 'execSync', (cmd, opts) => { if (typeof cmd === 'string') noteShell(cmd, toAbs(opts?.cwd) ?? process.cwd(), opts?.env); });

  // Modules: the load hook sees every ES and CommonJS module from this point on.
  try {
    module.registerHooks({
      load(url, context, nextLoad) {
        if (typeof url === 'string' && url.startsWith('file:')) note(url);
        return nextLoad(url, context);
      },
    });
  } catch { /* an older Node: only fs reads are recorded */ }

  process.on('exit', () => {
    write({ owner, pid: process.pid, deps: [...deps].sort(), ...(trees.size ? { trees: [...trees].sort() } : {}), ...(incomplete ? { incomplete: true } : {}) });
  });
  module.syncBuiltinESMExports();
}

function ownerOf(entry, root) {
  if (typeof entry !== 'string' || !entry.endsWith('.test.mjs')) return null;
  const rel = path.relative(root, path.resolve(entry));
  return rel.startsWith('..') || path.isAbsolute(rel) ? null : rel;
}

const logFile = process.env[DEP_LOG_ENV];
const rootValue = process.env[DEP_ROOT_ENV];
if (logFile && rootValue) {
  install(logFile, path.resolve(rootValue));
  // Children started with the inherited env carry the recorder too.
  if (!String(process.env.NODE_OPTIONS ?? '').includes(SELF_IMPORT)) {
    process.env.NODE_OPTIONS = `${process.env.NODE_OPTIONS ? `${process.env.NODE_OPTIONS} ` : ''}${SELF_IMPORT}`;
  }
}
