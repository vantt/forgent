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
// a start with no end is a process that never wrote what it read. `incomplete` marks a record whose process did
// something whose reads are unseen: started a Node child without the recorder or any program other than Node and git
// (a shell, a binary of the workspace, a tool), loaded a native addon, or read the git index itself.
//
// The test file a process belongs to is `process.argv[1]` when it ends in `.test.mjs`; a child process started with
// the inherited env belongs to the same test file through FGOS_TEST_DEP_OWNER, and carries this preload through
// NODE_OPTIONS (the same way the write witness spreads). It sees Node `fs`, module loads and `child_process` only:
// what a binary or a shell reads is not seen, so a list of a test that started one names what it can and is not whole.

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
// The only `git` use that reads names alone is `ls-files` with none of these options, which make it read ignore rules
// or content. Every other verb may read the content of the files below its directory.
const GIT_READING_OPTION = /^(--exclude|--ignored$|--modified$|--deleted$|--eol$|-[a-z]*[ioxXmd])/;
// Programs that read no file of a project.
const INERT_PROGRAMS = new Set(['true', 'false', 'sleep']);
// Programs that only start the program their arguments name.
const WRAPPERS = new Set(['env', 'setsid', 'nohup', 'nice', 'timeout']);
// `git` verbs that may start a hook, whose reads are unseen.
const HOOK_VERBS = new Set(['am', 'branch', 'checkout', 'cherry-pick', 'clone', 'commit', 'fetch', 'merge', 'pull', 'push',
  'rebase', 'reset', 'revert', 'stash', 'switch', 'update-ref', 'worktree']);
// A command line a shell only splits into words.
const PLAIN_LINE = /^[\w \t./\\=:@%+,'"-]*$/;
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
    // The index says what every file of the checkout is, and is no input a list can name.
    const abs = toAbs(value);
    if (abs !== null && !asDir && path.relative(root, abs).split(path.sep).join('/') === '.git/index') incomplete = true;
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

  // Unwrapped, so that looking for hooks records nothing.
  const rawReadFile = fs.readFileSync;
  const rawReadDir = fs.readdirSync;
  const textOf = (file) => {
    try { return rawReadFile(file, 'utf8'); } catch { return null; }
  };
  // The git directory shared by the worktrees of the repository that holds `dir`, and its checkout's top.
  const repositoryOf = (dir, told) => {
    let top = dir;
    let gitDir = told ? path.resolve(dir, told) : null;
    while (!gitDir) {
      const dot = path.join(top, '.git');
      const pointer = textOf(dot);
      if (pointer?.startsWith('gitdir:')) gitDir = path.resolve(top, pointer.slice(7).trim());
      else if (textOf(path.join(dot, 'HEAD')) !== null) gitDir = dot;
      else if (textOf(path.join(top, 'HEAD')) !== null && textOf(path.join(top, 'config')) !== null) gitDir = top;
      else if (path.dirname(top) === top) return null;
      else top = path.dirname(top);
    }
    const common = textOf(path.join(gitDir, 'commondir'));
    return { top, common: common === null ? gitDir : path.resolve(gitDir, common.trim()) };
  };
  // Whether `git` with `args` in `cwd` may start a hook.
  const hooked = (cwd, args, childEnv) => {
    const env = childEnv ?? process.env;
    let dir = cwd;
    let at = 0;
    let configured = null;
    let gitDir = env.GIT_DIR;
    for (; typeof args[at] === 'string' && args[at].startsWith('-'); at += GIT_VALUE_FLAGS.has(args[at]) ? 2 : 1) {
      const value = String(args[at + 1] ?? '');
      if (args[at] === '-C') dir = path.resolve(dir, value);
      if (args[at] === '-c' && /^core\.hookspath=/i.test(value)) configured = value.slice(value.indexOf('=') + 1);
      if (args[at] === '--git-dir') gitDir = value;
      if (args[at].startsWith('--git-dir=')) gitDir = args[at].slice(10);
    }
    if (!HOOK_VERBS.has(args[at])) return false;
    for (let i = 0; configured === null && i < Number(env.GIT_CONFIG_COUNT ?? 0); i += 1) {
      if (/^core\.hookspath$/i.test(env[`GIT_CONFIG_KEY_${i}`] ?? '')) configured = env[`GIT_CONFIG_VALUE_${i}`];
    }
    const repository = repositoryOf(dir, gitDir);
    const global = env.GIT_CONFIG_GLOBAL ?? (env.HOME ? path.join(env.HOME, '.gitconfig') : null);
    for (const config of [repository && path.join(repository.common, 'config'), global]) {
      configured ??= (config && /^\s*hookspath\s*=\s*"?([^"\n]+?)"?\s*$/im.exec(textOf(config) ?? '')?.[1]) ?? null;
    }
    const hooks = configured !== null ? path.resolve(repository?.top ?? dir, configured)
      : repository && path.join(repository.common, 'hooks');
    try { return Boolean(hooks) && rawReadDir(hooks).some((name) => !name.endsWith('.sample')); } catch { return false; }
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
  const GIT_NAMES_ONLY = /(?:^|[\s;&|()'"/])git(?:\s+-[Cc]\s+\S+)*\s+ls-files(?![^;&|]*\s(?:--exclude|--ignored|--modified|--deleted|--eol|-[a-z]*[ioxXmd]))(?![^]*[;&|][^]*\bgit\b)/;
  const isFile = (abs) => {
    try { return rawStatSync(abs).isFile(); } catch { return false; }
  };
  // Whether a child given this environment carries the recorder; given none, it inherits this process's, which does.
  const records = (childEnv) => !childEnv
    || Boolean(childEnv[DEP_LOG_ENV] && childEnv[DEP_ROOT_ENV] && childEnv[DEP_OWNER_ENV] && String(childEnv.NODE_OPTIONS ?? '').includes(SELF_IMPORT));
  const noteShell = (script, cwd, childEnv) => {
    // A shell that runs git may list every file below the directory it works in, or read their content.
    if (GIT_NAMES_ONLY.test(script)) note(cwd ?? process.cwd(), true);
    else if (GIT_WORD.test(script)) noteTree(cwd ?? process.cwd());
    // Only a line that names one program says what it starts; what else a shell does is unseen.
    const words = PLAIN_LINE.test(script) ? script.trim().split(/\s+/).map((w) => w.replace(/^(['"])(.*)\1$/, '$2')) : [];
    if (words.length === 0 || !seen(words[0], words.slice(1), childEnv)) incomplete = true;
    else if (path.basename(words[0]) === 'git' && hooked(cwd ?? process.cwd(), words.slice(1), childEnv)) incomplete = true;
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

  // Whether everything a started program reads is recorded or named: git by what it is told, Node by this recorder.
  // A wrapper is the program it starts, unless it takes the environment away; asking a version runs nothing, but a
  // shell reads its start files whatever it is asked.
  const seen = (command, args, childEnv) => {
    if (typeof command !== 'string') return false;
    const program = path.basename(command);
    if (SHELLS.has(program)) return false;
    if (program === 'git' || program === 'git.exe' || INERT_PROGRAMS.has(program)) return true;
    if (program === 'env' && args.some((a) => /^(-|-i|--ignore-environment|-u.*|--unset.*|NODE_OPTIONS=.*)$/.test(a))) return false;
    if (args.length > 0 && args.every((a) => a === '--version' || a === '-v' || a === '-V')) return true;
    const node = isNodeProgram(command) || SCRIPT_NAME.test(command) || (WRAPPERS.has(program) && args.some(isNodeProgram));
    return node && records(childEnv);
  };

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
        const elsewhere = args.includes('--version') || (args[at] === 'config' && args.some((a) => a === '--global' || a === '--system'));
        if (!elsewhere && args[at] === 'ls-files' && !args.slice(at + 1).some((a) => GIT_READING_OPTION.test(a))) note(base, true);
        else if (!elsewhere) noteTree(base);
        if (hooked(cwd, args, options?.env)) incomplete = true;
      }
    }
    const inline = SHELLS.has(path.basename(String(command))) ? args.findIndex((a) => typeof a === 'string' && /^-[^-]*c/.test(a)) : -1;
    const line = inline === -1 ? null : args[inline + 1];
    // A shell is what its command line says; anything else is the program it starts.
    if (options?.shell) noteShell([command, ...args].join(' '), cwd, options.env);
    else if (typeof line === 'string') noteShell(line, cwd, options?.env);
    else if (!seen(command, args, options?.env)) incomplete = true;
    // A Node child, started directly, as a script or through a wrapper.
    const node = isNodeProgram(command) || SCRIPT_NAME.test(command ?? '') || args.some(isNodeProgram);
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
  // A native addon reads what it likes.
  wrap(process, 'dlopen', () => { incomplete = true; });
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
