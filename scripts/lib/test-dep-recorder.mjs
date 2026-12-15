// test-dep-recorder.mjs -- preloaded (`node --test --import`) by scripts/run-tests.mjs only when a run is asked to
// record dependencies (FGOS_TEST_DEP_LOG set). It writes, for each test file, the repository paths that file's
// processes actually touched: every module loaded, every path read, listed, statted or probed through Node's `fs`,
// and every repository path handed to a child process (a script, a built binary). The record is the ground truth
// scripts/lib/test-deps.mjs selects tests from: a test is affected by a change when the change touches a path in
// its record. A directory read or listing is recorded as the directory with a trailing slash, so a file created
// inside it later still reaches the test that listed it.
//
// The test file a process belongs to is `process.argv[1]` when it ends in `.test.mjs`; a child process started with
// the inherited env belongs to the same test file through FGOS_TEST_DEP_OWNER, and carries this preload through
// NODE_OPTIONS (the same way the write witness spreads). It sees Node `fs`, module loads and `child_process` only:
// a path a Rust binary or a shell reads is not seen, so a test that depends on those through a binary is mapped by
// the binary it starts (a `target/` path), never by what the binary opens.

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
// test depends on the crate that builds them.
const WORKSPACE_BINARIES = new Set(['fgos', 'fgctl']);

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
    const rel = path.relative(root, abs);
    if (rel === '' || rel.startsWith('..') || path.isAbsolute(rel)) return;
    if (IGNORED_PREFIXES.some((prefix) => `${rel}/`.startsWith(prefix) || rel.startsWith(prefix))) return;
    deps.add(asDir ? `${rel}/` : rel);
  };

  // Capture unwrapped statSync before wrapping `fs` so checking whether a spawned arg is a directory records no probe.
  const rawStatSync = fs.statSync;
  const binName = (value) => path.basename(value).replace(/\.exe$/i, '');
  const isDirectory = (value, cwd) => {
    try {
      const resolved = path.isAbsolute(value) ? value : path.resolve(cwd || process.cwd(), value);
      return rawStatSync(resolved).isDirectory();
    } catch {
      return false;
    }
  };
  // Paths inside a shell command string (e.g. `bash -c` or `execSync`) that point at a workspace binary rather than a JS file or directory.
  const SHELL_BINARY_PATH = /(?:^|[\s"'=])((?:\/|\.\.?\/|\.fgos\/|target\/)[^\s"';&|()<>]*?[\\/](?:fgos|fgctl)(?:\.exe)?)(?=$|[\s"';&|()<>])/g;
  const noteShell = (script, cwd) => {
    for (const match of script.matchAll(SHELL_BINARY_PATH)) {
      const candidate = match[1];
      const bin = binName(candidate);
      if (WORKSPACE_BINARIES.has(bin) && !isDirectory(candidate, cwd)) deps.add(`rust:bin:${bin}`);
    }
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
      try { record(args[0]); } catch { /* never throws */ }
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

  // A child process: the program when it lives in the repository, and every repository path or workspace binary among its arguments.
  const noteSpawn = (command, args, cwd) => {
    if (typeof command === 'string') {
      const program = binName(command);
      if (TOOL_COMMANDS.has(program)) deps.add(`cmd:${program}`);
      if (WORKSPACE_BINARIES.has(program)) deps.add(`rust:bin:${program}`);
      if (path.isAbsolute(command)) note(command);
    }
    if (Array.isArray(args)) {
      for (const arg of args) {
        if (typeof arg !== 'string') continue;
        if (path.isAbsolute(arg) || arg.startsWith('./')) note(arg);
        // A wrapper process (`env`, `setsid`, `bash -c`, `bwrap`) carries the started binary in its args rather than `command`.
        if (!arg.startsWith('-') && !arg.includes('=') && (path.isAbsolute(arg) || arg.startsWith('./') || arg.startsWith('../') || arg.includes('/') || arg.includes('\\'))) {
          const bin = binName(arg);
          if (WORKSPACE_BINARIES.has(bin) && !isDirectory(arg, cwd)) deps.add(`rust:bin:${bin}`);
        }
        if (arg.includes('/fgos') || arg.includes('/fgctl') || arg.includes('\\fgos') || arg.includes('\\fgctl')) {
          noteShell(arg, cwd);
        }
      }
    }
  };
  for (const name of ['spawn', 'spawnSync', 'execFile', 'execFileSync', 'fork']) {
    const original = childProcess[name];
    if (typeof original !== 'function') continue;
    childProcess[name] = function recordedSpawn(command, args, ...rest) {
      try {
        const argList = Array.isArray(args) ? args : [];
        const options = Array.isArray(args) ? rest[0] : args;
        noteSpawn(command, argList, options?.cwd);
      } catch { /* never throws */ }
      return original.call(this, command, args, ...rest);
    };
  }
  for (const name of ['exec', 'execSync']) {
    const original = childProcess[name];
    if (typeof original !== 'function') continue;
    childProcess[name] = function recordedExec(command, ...rest) {
      try {
        if (typeof command === 'string') {
          const options = rest[0] && typeof rest[0] === 'object' ? rest[0] : undefined;
          noteShell(command, options?.cwd);
        }
      } catch { /* never throws */ }
      return original.call(this, command, ...rest);
    };
  }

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
