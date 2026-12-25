// test-dep-recorder.mjs -- preloaded (`node --test --import`) by scripts/run-tests.mjs only when a run is asked to
// record dependencies (FGOS_TEST_DEP_LOG set). It writes, for each test file, the repository paths that file's
// processes actually touched: every module loaded, every path read, listed, statted or probed through Node's `fs`,
// and every repository path handed to a child process (a script, a built binary). The record is the ground truth
// `fgos coding test` (the coding pack's dependency map) selects tests from: a test is affected by a change when the change touches a path in
// its record. A directory read or listing is recorded as the directory with a trailing slash, so a file created
// inside it later still reaches the test that listed it.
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
// The workspace's own binaries: started from anywhere (a per-run cargo target outside the checkout included), the
// test depends on the crate that builds them (`verify.tests.rust.artifacts` names it).
const WORKSPACE_BINARIES = new Set(['fgos', 'fgctl', 'fgosd', 'fgos-message-bus']);

function install(logFile, root) {
  const owner = process.env[DEP_OWNER_ENV] || ownerOf(process.argv[1], root);
  if (!owner) return;
  process.env[DEP_OWNER_ENV] = owner;
  const deps = new Set();

  const toAbs = (value) => {
    try {
      if (typeof value === 'string') return path.resolve(value.startsWith('file:') ? fileURLToPath(value) : value);
      if (value instanceof URL) return value.protocol === 'file:' ? fileURLToPath(value) : null;
      if (Buffer.isBuffer(value)) return path.resolve(value.toString());
    } catch { /* not a path */ }
    return null;
  };
  const note = (value, asDir = false) => {
    const abs = toAbs(value);
    if (abs === null) return;
    const rel = path.relative(root, abs).split(path.sep).join('/');
    if (rel === '' || rel.startsWith('..') || path.isAbsolute(rel)) return;
    if (IGNORED_PREFIXES.some((prefix) => `${rel}/`.startsWith(prefix) || rel.startsWith(prefix))) return;
    deps.add(asDir ? `${rel}/` : rel);
  };

  // Capture unwrapped statSync before wrapping `fs` so checking whether a spawned arg is a directory records no probe.
  const rawStatSync = fs.statSync;
  const isDir = (value, cwd) => {
    try { return rawStatSync(path.resolve(cwd || process.cwd(), value)).isDirectory(); } catch { return false; }
  };
  const SHELLS = new Set(['sh', 'bash', 'dash', 'zsh']);
  // Paths inside a shell string (`bash -c`, `options.shell`, `execSync`) that point at a workspace binary, not a dir.
  const SHELL_BINARY_PATH = /(?:^|[\s"'=])((?:\/|\.\.?\/|\.fgos\/|target\/|[A-Za-z]:[\\/])(?:[^\s"';&|()<>]*[\\/])?(?:fgos|fgctl|fgosd|fgos-message-bus))(?=$|[\s"';&|()<>])/g;
  const noteShell = (script, cwd) => {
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
  for (const name of READS) {
    wrap(fs, name, (p) => note(p));
    wrap(fs.promises, name, (p) => note(p));
  }
  for (const name of LISTS) {
    wrap(fs, name, (p) => note(p, true));
    wrap(fs.promises, name, (p) => note(p, true));
  }

  // A child process: the program, shell strings where a shell runs them, and repo paths or wrapper-passed binaries in args.
  const noteSpawn = (command, args, options) => {
    const cwd = options?.cwd;
    if (typeof command === 'string') {
      const program = path.basename(command);
      if (TOOL_COMMANDS.has(program)) deps.add(`cmd:${program}`);
      if (WORKSPACE_BINARIES.has(program)) deps.add(`rust:bin:${program}`);
      if (path.isAbsolute(command)) note(command);
      if (options?.shell) noteShell(command, cwd);
      const c = SHELLS.has(program) ? args.findIndex((a) => typeof a === 'string' && /^-[^-]*c/.test(a)) : -1;
      if (c !== -1 && typeof args[c + 1] === 'string') noteShell(args[c + 1], cwd);
    }
    for (const arg of args) {
      if (typeof arg !== 'string') continue;
      if (path.isAbsolute(arg) || arg.startsWith('./')) note(arg);
      // A wrapper process (`env`, `setsid`, `bwrap`) carries the started binary in its args rather than `command`.
      if (!arg.startsWith('-') && !arg.includes('=') && /[\\/]/.test(arg)) {
        const bin = path.basename(arg);
        if (WORKSPACE_BINARIES.has(bin) && !isDir(arg, cwd)) deps.add(`rust:bin:${bin}`);
      }
    }
  };
  for (const name of ['spawn', 'spawnSync', 'execFile', 'execFileSync', 'fork']) {
    wrap(childProcess, name, (cmd, args, ...rest) => noteSpawn(cmd, Array.isArray(args) ? args : [], Array.isArray(args) ? rest[0] : args));
  }
  // `exec` forwards to `execFile` with `options.shell` set (staying unwrapped preserves `util.promisify.custom`); `execSync` does not.
  wrap(childProcess, 'execSync', (cmd, opts) => { if (typeof cmd === 'string') noteShell(cmd, opts?.cwd); });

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
    try {
      fs.appendFileSync(logFile, `${JSON.stringify({ owner, pid: process.pid, deps: [...deps].sort() })}\n`);
    } catch { /* the run reads whatever was written */ }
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
