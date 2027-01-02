#!/usr/bin/env node
// run-tests.mjs -- portable full-suite door (TFC-D02/TFC-D04). Replaces the
// old `node --test 'test/**/*.test.mjs'` npm script: that string relied on
// the invoking SHELL to leave the glob unexpanded (a single-quoted arg) and
// on Node's OWN CLI glob support to then expand it -- Ubuntu/macOS's Node 20
// CI lane never resolves that pattern to any file at all (glob support for
// `--test` file arguments landed in a later Node). That failure happens
// before a single test ever runs.
//
// This script discovers every `*.test.mjs` file under `test/` itself with
// `fs.readdirSync` (Node >=18, no glob dependency), passes the resulting
// paths to `node --test` as literal argv elements (never a shell string,
// so spaces/quotes/backslashes in a path can never be misinterpreted), so the
// exact same invocation works unchanged on every OS's default shell.

import fs from 'node:fs';
import { buildDirectoryPath, REPO_ROOT, cargoToolchainEnv, ensureGitAddon, ensureHostBin, ensureStagedOrBuiltGitAddon, gitAddonDirectory } from './lib/git-addon-stage.mjs';
import os from 'node:os';
import path from 'node:path';
import { spawn as spawnAsync, spawnSync, execFileSync } from 'node:child_process';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { isMainModule } from './lib/is-main-module.mjs';
import { ensureOrtStatic } from './ort-static.mjs';
import { CPU_LOG_ENV, readTestFileCpu, waitedCpuSeconds } from './lib/test-file-cpu.mjs';
import { acquireFullSuiteQueue, acquireTestSeats, isHeavyRun, HEAVY_NODE_FILES, QUEUE_HELD_ENV, QUEUE_SWITCH_ENV, SEATS_ENV, inheritedSeats } from './lib/full-suite-queue.mjs';
import { configEntries, repositoryDirs, worktreeRegistrationsUnder } from './lib/git-dir-layout.mjs';
import { pruneGoneCheckouts } from './lib/git-ports.mjs';
import { lexSource } from './lib/js-source-lexer.mjs';
import { spec as specReporter, tap as tapReporter } from 'node:test/reporters';
import { Readable } from 'node:stream';
import { refusalAdvice } from './lib/test-file-watchdog.mjs';
import { parseShard, partitionFiles, repoRelative, shardLoads } from './lib/test-shards.mjs';
import { uniqueTmpTag } from './lib/fs-safe.mjs';
import { invokeHost } from './lib/host-bin.mjs';
import { judge, loadNativeAddon, nativeDoor, processesInside, scan, selfRecord, stopProcessesInside } from './lib/native-door.mjs';
import { readStagedManifest } from './lib/dev-host-manifest.mjs';

export { REPO_ROOT };
export const DEFAULT_TEST_ROOT = path.join(REPO_ROOT, 'test');
/**
 * Builds the release-profile artifacts the release-tree tests stage from (`fgos`, `fgctl`, `fgosd`, `fgos-message-bus` and the
 * native addon under `releaseOutputDir()`), as CI does before `npm test`. Incremental: a no-op when
 * they are current. Runs inside the full-suite queue, so worktrees sharing a cargo target never
 * rebuild under one another's run.
 */
export function ensureReleaseArtifacts(env = process.env, cwd = REPO_ROOT, exec = execFileSync) {
  const targetDir = path.resolve(cwd, env.CARGO_TARGET_DIR || 'target');
  // The compiler's scratch files (`cc*.o`) go to the TMPDIR the caller gives: the per-run root of `withRunRoot`.
  exec('cargo', ['build', '--locked', '--release', '-p', 'fgos', '-p', 'fgctl', '-p', 'fgos-fgosd', '-p', 'fgos-message-bus-program', '-p', 'fgos-coding', '-p', 'fgos-node-addon'], {
    cwd,
    env: { ...cargoToolchainEnv(env), ...env, CARGO_TARGET_DIR: targetDir, ...ensureOrtStatic(env) },
    stdio: 'inherit',
  });
}

const TEST_FILE_SUFFIX = '.test.mjs';


/**
 * Recursively lists every file under `root` whose name ends with
 * `.test.mjs`, sorted and de-duplicated for a deterministic run order.
 * Never follows a symlinked directory (avoids traversal cycles and
 * escaping `test/` into an unrelated tree, e.g. a `node_modules` symlink
 * planted for worktree dependency sharing) -- a symlinked FILE ending in
 * `.test.mjs` is still discovered, since `fs.readdirSync`'s own stat
 * resolves it like any other file entry.
 */
export function discoverTestFiles(root = DEFAULT_TEST_ROOT) {
  const found = new Set();

  function walk(dir) {
    let entries;
    try {
      entries = fs.readdirSync(dir, { withFileTypes: true });
    } catch {
      return;
    }
    for (const entry of entries) {
      const full = path.join(dir, entry.name);
      if (entry.isDirectory()) {
        if (entry.isSymbolicLink()) continue;
        walk(full);
      } else if (entry.name.endsWith(TEST_FILE_SUFFIX)) {
        found.add(full);
      }
    }
  }

  walk(root);
  return Array.from(found).sort();
}

/**
 * Builds the exact argv `node --test` should receive: any caller-forwarded
 * runner arguments (reporters, name patterns, concurrency, ...) followed by
 * the FULL discovered file list -- never the other way around, and never a
 * caller-supplied file list in place of it (R5: the default `npm test`
 * door must never let a caller narrow the full-suite selection, or one --shard of it).
 */
export const GIT_CONFIG_GUARD_PATH = path.join(REPO_ROOT, 'scripts', 'lib', 'test-git-config-guard.mjs');

export const GIT_SPAWN_SPY_PATH = path.join(REPO_ROOT, 'test', 'helpers', 'git-spawn-spy.mjs');
export const GIT_SPAWN_SPY_LOG_ENV = 'FGOS_GIT_SPAWN_SPY_LOG';
// Every file the runner itself writes into a run's temp root; one list, so the leftover check and the writers cannot drift.
const WATCHDOG_LIMITS_FILE = 'file-limits.json';
const WATCHDOG_TIMEOUTS_FILE = 'file-timeouts.jsonl';
const WATCHDOG_MEMORY_FILE = 'memory-peak';
const GIT_SPAWN_SPY_FILE = 'git-spawn-spy.jsonl';
const TEST_FILE_CPU_FILE = 'test-file-cpu.jsonl';
const WRITE_WITNESS_FILE = 'write-witness.jsonl';
const CASE_COUNT_FILE = 'case-counts.json';
export const RUN_OWNER_MARKER = '.fgos-run-owner.json';
// Windows PowerShell probes the execution policy by writing a `__PSScriptPolicyTest_<random>.ps1` (or `.psm1`) file
// into the temp directory of the process that starts it, and keeps it. The per-file watchdog starts PowerShell on
// Windows with the run's temp directory, so these files appear in the run root without any test leaving them.
const POWERSHELL_POLICY_PROBE = /^__PSScriptPolicyTest_[0-9a-z.]+\.ps(?:m)?1$/i;
export const RUNNER_OWN_FILES = Object.freeze([
  RUN_OWNER_MARKER, WATCHDOG_LIMITS_FILE, WATCHDOG_TIMEOUTS_FILE, WATCHDOG_MEMORY_FILE, GIT_SPAWN_SPY_FILE, TEST_FILE_CPU_FILE, WRITE_WITNESS_FILE, CASE_COUNT_FILE,
]);

export const FGOS_WRITE_WITNESS_PATH = path.join(REPO_ROOT, 'scripts', 'lib', 'fgos-write-witness.mjs');
export const FGOS_WRITE_WITNESS_LOG_ENV = 'FGOS_TEST_FGOS_WRITE_WITNESS_LOG';
export const FGOS_WRITE_WITNESS_DIR_ENV = 'FGOS_TEST_FGOS_WRITE_WITNESS_DIR';
export const CASE_COUNT_LOG_ENV = 'FGOS_TEST_CASE_COUNT_LOG';
// Set FGOS_TEST_DEP_RECORD_TO=<file> to have every test file's processes record the repository paths they touch
// (scripts/lib/test-dep-recorder.mjs) into that JSONL; `fgos coding test` (the coding pack) builds the dependency map from it.
export const DEP_RECORD_ENV = 'FGOS_TEST_DEP_RECORD_TO';
export const TEST_DEP_RECORDER_PATH = path.join(REPO_ROOT, 'scripts', 'lib', 'test-dep-recorder.mjs');
// Set FGOS_TEST_FAILED_FILES_TO=<file> to have the reporter append the absolute path of every test file with a failing
// test (one line each, possibly repeated) to it: `fgos coding test` reads which files failed from this, not from text.
export const FAILED_FILES_ENV = 'FGOS_TEST_FAILED_FILES_TO';
// Set FGOS_TEST_JUNIT_TO=<file> to have the reporter write the run's results there as JUnit XML, the test file as the
// suite and as each case's `classname`, a case named by its ancestors and itself joined with spaces (what
// `--test-name-pattern` matches). A case named as its file is that file failing or stopping as a whole.
export const JUNIT_ENV = 'FGOS_TEST_JUNIT_TO';
// How the runner hands the path to its own reporter. It is not a `FGOS_TEST_` name, so a run started by a test never
// inherits it and writes over the report of the run around it.
export const RUNNER_JUNIT_ENV = 'FGOS_RUNNER_JUNIT';
const CASE_REPORTER_PATH = fileURLToPath(import.meta.url);

/**
 * The reporter the runner loads into the `node --test` parent (this module's default export): it passes every
 * event on to the reporter Node would have chosen, and counts each file's reported cases (test:pass / test:fail
 * events that are not suites) into the log CASE_COUNT_LOG_ENV names, written when the run's events end.
 */
// The cases of the log above that were skipped; no test file is named this.
const SKIPPED_KEY = '#skipped';
export const VERIFY_REPORT_ENV = 'FGOS_VERIFY_REPORT';

/**
 * The verify report of a run (`fgos coding test` and the verify harness name the file): how many cases ran. A log
 * that cannot be read (a forwarded reporter replaced ours) reports nothing rather than zero.
 */
export function reportTestsRun(countsLog, reportFile) {
  if (!reportFile) return;
  let counts;
  try { counts = JSON.parse(fs.readFileSync(countsLog, 'utf8')); } catch { return; }
  const { [SKIPPED_KEY]: skipped = 0, ...files } = counts;
  const testsRun = Object.values(files).reduce((sum, n) => sum + n, 0) - skipped;
  try { fs.appendFileSync(reportFile, `${JSON.stringify({ testsRun })}\n`); } catch { /* unreported: the exit code stands */ }
}

export default async function* caseCountReporter(source) {
  const counts = {};
  const junit = process.env[RUNNER_JUNIT_ENV] ? junitCollector() : null;
  const stops = stopWatch();
  let stopped = [];
  const counted = (async function* tee() {
    for await (const event of source) {
      if ((event.type === 'test:pass' || event.type === 'test:fail') && event.data.details?.type !== 'suite' && event.data.file) {
        counts[event.data.file] = (counts[event.data.file] ?? 0) + 1;
        if (event.data.skip !== undefined && event.data.skip !== false) counts[SKIPPED_KEY] = (counts[SKIPPED_KEY] ?? 0) + 1;
      }
      // A failing `todo` case fails nothing, so it names no file.
      if (event.type === 'test:fail' && event.data.file && !isMarked(event.data.todo) && process.env[FAILED_FILES_ENV]) {
        try { fs.appendFileSync(process.env[FAILED_FILES_ENV], `${event.data.entryFile ?? event.data.file}\n`); } catch { /* no record: the caller treats the run as unattributed */ }
      }
      junit?.add(event);
      stops.add(event);
      yield event;
    }
    // A file that stopped halfway is red as a whole, whatever its own exit code says.
    stopped = stops.stopped();
    for (const file of stopped) {
      process.exitCode = 1;
      junit?.fail(file);
      if (process.env[FAILED_FILES_ENV]) {
        try { fs.appendFileSync(process.env[FAILED_FILES_ENV], `${file}\n`); } catch { /* no record: the caller treats the run as unattributed */ }
      }
    }
    // Reached only when the events ended: a run cut short leaves no report. A failed write leaves none either, which
    // the runner judges.
    if (junit) { try { writeWhole(process.env[RUNNER_JUNIT_ENV], junit.xml()); } catch { /* no report */ } }
  })();
  try {
    if (process.stdout.isTTY) {
      // `spec` makes a stream; the events are piped through it, never handed to it as an argument.
      const spec = new specReporter();
      const events = Readable.from(counted);
      events.on('error', (err) => spec.destroy(err));
      yield* events.pipe(spec);
    } else {
      yield* tapReporter(counted);
    }
    // In the log too: a reader of it must not take this red for one of the failing tests it names.
    if (stopped.length) {
      const names = stopped.map((file) => path.relative(process.cwd(), file)).sort().join(', ');
      yield `\nrun-tests: ERROR: test file(s) stopped before finishing: ${names}. A file whose tests are all behind a false condition reads so too: declare them with \`skip\` instead.\n${UNNAMED_FAILURE_LINE} stopped test file\n`;
    }
  } finally {
    const log = process.env[CASE_COUNT_LOG_ENV];
    if (log) { try { fs.writeFileSync(log, JSON.stringify(counts)); } catch { /* no record: the check skips */ } }
  }
}

const isMarked = (mark) => mark !== undefined && mark !== false;

const XML_ESCAPES = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' };
// Control characters XML cannot hold, and line breaks, are written as their escapes so a name stays one line.
const xmlText = (text) => String(text)
  // eslint-disable-next-line no-control-regex
  .replace(/[\u0000-\u001f\ufffe\uffff]/g, (c) => JSON.stringify(c).slice(1, -1))
  .replace(/[&<>"]/g, (c) => XML_ESCAPES[c]);

/** Whether the file can declare a case: it binds something from node:test and calls a test with it. */
function declaresCases(file) {
  let source;
  try { source = fs.readFileSync(file, 'utf8'); } catch { return false; }
  if (!/from\s*['"]node:test['"]|require\(\s*['"]node:test['"]\s*\)/.test(lexSource(source).code)) return false;
  const { declared, dynamic } = declaredTestCases(source);
  return declared > 0 || dynamic;
}

// What says a case exists, result or not. What a file only prints says nothing of one.
const CASE_EVENTS = new Set(['test:enqueue', 'test:dequeue', 'test:start', 'test:pass', 'test:fail', 'test:complete']);

/**
 * The test files of a run that stopped halfway. Node sends a file that finished its own `test:summary`; one that
 * did not is stopped when it had announced a case or declares one (its events can be lost with the process), and so is
 * one that a signal or an exit code other than 0 and 1 ended. Only a file Node ran in a process of its own is judged.
 */
function stopWatch(cwd = process.cwd()) {
  const run = new Set();
  const finished = new Set();
  const reported = new Set();
  const ended = new Set();
  return {
    add({ type, data }) {
      if (!data?.file) return;
      const entry = path.resolve(cwd, data.entryFile ?? data.file);
      const wholeFile = data.nesting === 0 && typeof data.name === 'string' && path.resolve(cwd, data.name) === entry;
      if (type === 'test:summary') finished.add(entry);
      else if (wholeFile && type === 'test:enqueue') run.add(entry);
      else if (wholeFile && type === 'test:complete') {
        const { signal, exitCode } = data.details?.error ?? {};
        if (signal || (typeof exitCode === 'number' && exitCode !== 0 && exitCode !== 1)) ended.add(entry);
      } else if (!wholeFile && CASE_EVENTS.has(type)) reported.add(entry);
    },
    stopped: () => [...run].filter((file) => ended.has(file) || (!finished.has(file) && (reported.has(file) || declaresCases(file)))),
  };
}

/**
 * The JUnit report of a run's events. A case is a test, or a suite that failed for a reason of its own (a hook, its
 * body) or was skipped. A file that failed as a whole is a case named as the file; a file with no case at all is that
 * case, skipped, so it is never silently absent.
 */
function junitCollector(cwd = process.cwd()) {
  const files = new Map();
  const names = new Map();
  const casesOf = (file) => {
    if (!files.has(file)) files.set(file, []);
    return files.get(file);
  };
  const relative = (file) => path.relative(cwd, file).split(path.sep).join('/');
  return {
    fail(entry) {
      const file = relative(entry);
      const cases = casesOf(file);
      if (!cases.some((c) => c.name === file && c.state === 'failed')) cases.push({ name: file, state: 'failed' });
    },
    add({ type, data }) {
      if (!['test:start', 'test:pass', 'test:fail'].includes(type) || !data.file) return;
      const entry = data.entryFile ?? data.file;
      const file = relative(entry);
      const stack = names.get(entry) ?? names.set(entry, []).get(entry);
      if (type === 'test:start') {
        casesOf(file);
        stack[data.nesting] = data.name;
        return;
      }
      const failed = type === 'test:fail';
      if (data.nesting === 0 && path.resolve(cwd, data.name) === path.resolve(entry)) {
        if (failed) casesOf(file).push({ name: file, state: 'failed' });
        return;
      }
      const skipped = isMarked(data.skip) || isMarked(data.todo);
      if (data.details?.type === 'suite' && !skipped && !(failed && data.details.error?.failureType !== 'subtestsFailed')) return;
      const name = [...stack.slice(0, data.nesting), data.name].join(' ');
      casesOf(file).push({ name, state: skipped ? 'skipped' : failed ? 'failed' : 'passed' });
    },
    xml() {
      const body = { passed: '/>', failed: '><failure/></testcase>', skipped: '><skipped/></testcase>' };
      const suites = [...files].map(([file, cases]) => {
        const rows = (cases.length ? cases : [{ name: file, state: 'skipped' }])
          .map(({ name, state }) => `<testcase classname="${xmlText(file)}" name="${xmlText(name)}"${body[state]}\n`);
        return `<testsuite name="${xmlText(file)}">\n${rows.join('')}</testsuite>\n`;
      });
      return `<?xml version="1.0" encoding="utf-8"?>\n<testsuites>\n${suites.join('')}</testsuites>\n`;
    },
  };
}

/** Writes `text` to `file` whole or not at all. */
function writeWhole(file, text) {
  const temp = `${file}.${uniqueTmpTag()}.tmp`;
  fs.writeFileSync(temp, text);
  fs.renameSync(temp, file);
}

const CASE_CALL = /^(\s*\.\s*(?:skip|only|todo))?\s*\(/;
const CASE_FILTER_FLAGS = ['--test-name-pattern', '--test-skip-pattern', '--test-only'];

/**
 * The cases a test file declares with node:test, from the lexer's shape view (strings and comments blanked).
 * A case is declared when a bare `test(` / `it(` sits at statement level of the file, or of a `describe(` /
 * `suite(` callback: it runs whenever the file runs. Any other bare call (inside a loop, an `if`, a helper, a
 * test body) makes the count dynamic: how many cases it yields is unknown, so the file is never failed for it.
 * @returns {{ declared: number, dynamic: boolean }}
 */
export function declaredTestCases(source) {
  const { code, shape } = lexSource(source);
  if (!/from\s*['"]node:test['"]|require\(\s*['"]node:test['"]\s*\)/.test(code)) return { declared: 0, dynamic: true };
  const frames = ['top'];
  let declared = 0;
  let dynamic = false;
  let prev = null; // last significant character, or 'w' after a word
  let i = 0;
  while (i < shape.length) {
    const c = shape[i];
    if (/[A-Za-z_$]/.test(c)) {
      let j = i + 1;
      while (j < shape.length && /[\w$]/.test(shape[j])) j++;
      const word = shape.slice(i, j);
      const call = shape.slice(j).match(CASE_CALL);
      if (!/[\w$.]/.test(shape[i - 1] ?? '') && call && ['test', 'it', 'describe', 'suite'].includes(word)) {
        const isCase = word === 'test' || word === 'it';
        // A suite skipped (at call or by option) never reports the cases inside it, so its count is unknown.
        if (!isCase && (call[1]?.includes('skip') || call[1]?.includes('todo') || /^[^]*?(?:=>|\bfunction\b)/.exec(shape.slice(j + call[0].length))?.[0].match(/\b(?:skip|todo)\b/))) dynamic = true;
        if (isCase) {
          const staticSite = ['top', 'describe-body'].includes(frames.at(-1)) && [null, ';', '}', '{'].includes(prev);
          if (staticSite) declared++; else dynamic = true;
        }
        frames.push(isCase ? 'paren' : 'describe-args');
        i = j + call[0].length; prev = '(';
        continue;
      }
      prev = 'w'; i = j; continue;
    }
    if (c === '(' || c === '[') frames.push('paren');
    else if (c === '{') frames.push(frames.at(-1) === 'describe-args' && (prev === '>' || prev === ')') ? 'describe-body' : 'brace');
    else if ((c === ')' || c === ']' || c === '}') && frames.length > 1) frames.pop();
    if (!/\s/.test(c)) prev = c;
    i++;
  }
  return { declared, dynamic };
}

/** Test files whose reported case count is below their declared one: `[{ file, declared, reported }]`. */
export function vanishedCases(files, cwd, countsLog, forwardedArgs = [], read = (f) => fs.readFileSync(f, 'utf8')) {
  // A name or only filter, or a forwarded reporter that is not ours, legitimately reports fewer cases.
  if (forwardedArgs.some((arg) => CASE_FILTER_FLAGS.some((flag) => arg === flag || arg.startsWith(`${flag}=`)) || arg.startsWith('--test-reporter'))) return [];
  let counts;
  try { counts = JSON.parse(read(countsLog)); } catch { return []; }
  const vanished = [];
  for (const file of files) {
    let source;
    try { source = read(path.resolve(cwd, file)); } catch { continue; }
    const { declared, dynamic } = declaredTestCases(source);
    const reported = counts[path.resolve(cwd, file)] ?? 0;
    if (!dynamic && reported < declared) vanished.push({ file, declared, reported });
  }
  return vanished;
}

/**
 * The effective `release.gate.memoryPercent` (global-only, so the machine config answers), read through the host's
 * config door (`fgos config show`); null when the config cannot be read, in which case the run is uncapped rather than
 * capped at a number invented here.
 */
export function configuredMemoryPercent(read = () => invokeHost(['config', 'show', '--path', 'release.gate.memoryPercent', '--json'], { dir: REPO_ROOT }).value) {
  try {
    const percent = read();
    return Number.isInteger(percent) && percent >= 1 && percent <= 100 ? percent : null;
  } catch {
    return null;
  }
}

/**
 * The limits of a Node run as configured: `verify.machine.testsAtOnce` (global-only; else the cores) and the Node
 * adapter's `parallel` (else three quarters of that) and `suiteSizedFrom`. A value that cannot be read is the default;
 * a `parallel` above the machine's limit is lowered, and said.
 */
export function configuredTestLimits({
  read = (key) => invokeHost(['config', 'show', '--path', key, '--json'], { dir: REPO_ROOT }).value,
  cores = os.availableParallelism(),
  log = (msg) => console.error(msg),
} = {}) {
  const value = (key) => {
    try {
      return read(key);
    } catch {
      return undefined;
    }
  };
  const count = (n) => (Number.isInteger(n) && n >= 1 ? n : null);
  const ceiling = count(value('verify.machine.testsAtOnce')) ?? cores;
  let wanted = count(value('verify.tests.adapters.node.parallel')) ?? Math.max(1, Math.floor((ceiling * 3) / 4));
  if (wanted > ceiling) {
    log(`run-tests: verify.tests.adapters.node.parallel is ${wanted}, above this machine's limit of ${ceiling} tests at once: lowered to ${ceiling}.`);
    wanted = ceiling;
  }
  const from = value('verify.tests.adapters.node.suiteSizedFrom');
  return { ceiling, wanted, suiteSizedFrom: from === null ? null : count(from) ?? HEAVY_NODE_FILES };
}

/** The test seats of a run on this machine, by its configured limits. */
export function takeTestSeats(env, { readLimits = configuredTestLimits, acquire = acquireTestSeats } = {}) {
  // A run inside another takes no seat, so it reads no limit.
  const limits = inheritedSeats(env) ? {} : readLimits();
  return acquire({ ...limits, env });
}

let testScopeCounter = 0;

let userScopeProbe;
/**
 * The absolute `systemd-run` path when a systemd user manager can make a scope here (proved once by making a trivial
 * one), else null. The same decision the release gate takes for its steps.
 */
export function userScopeRunner(env = process.env) {
  if (process.platform !== 'linux' || !env.XDG_RUNTIME_DIR) return null;
  if (userScopeProbe !== undefined) return userScopeProbe;
  userScopeProbe = null;
  for (const dir of (env.PATH || '').split(path.delimiter)) {
    const candidate = path.join(dir || '.', 'systemd-run');
    if (!path.isAbsolute(candidate) || !fs.existsSync(candidate)) continue;
    const probe = spawnSync(candidate, ['--user', '--scope', '--collect', '--quiet', `--unit=fgos-test-probe-${process.pid}`, '--expand-environment=no', '--', 'true'], { env, stdio: 'ignore', timeout: 10_000 });
    if (probe.status === 0) userScopeProbe = candidate;
    break;
  }
  return userScopeProbe;
}

/**
 * The command a test run starts: `node --test ...` inside its own transient scope capped at `percent` of RAM when
 * `systemdRun` is given, so an out-of-memory kill ends that scope, never the user manager and its timers; else the
 * plain command.
 */
export function cappedRunCommand(execPath, argv, { systemdRun = null, percent = null, unit = `fgos-test-${process.pid}-${testScopeCounter++}` } = {}) {
  if (!systemdRun || percent === null) return [execPath, argv];
  return [systemdRun, ['--user', '--scope', '--collect', '--quiet', `--unit=${unit}`, '-p', 'OOMPolicy=continue', '-p', `MemoryMax=${percent}%`, '--expand-environment=no', '--', execPath, ...argv]];
}

// The run's measured memory, kept in the MAIN checkout's runtime (a release check's checkout is made and removed per
// run, so a record kept there would never be read again): `{ peakBytes, concurrency, files, at }` of the last run whose
// every slot was busy, the peak sampled from its memory-capped scope by the file watchdog.
export const RUN_MEMORY_FILE = 'test-run-memory.json';

/** Where this checkout's runs keep their memory record: the main checkout's `.fgos/runtime/`. */
export function runMemoryPath(cwd = REPO_ROOT) {
  const dirs = repositoryDirs(cwd);
  const main = dirs && path.basename(dirs.commonDir) === '.git' ? path.dirname(dirs.commonDir) : cwd;
  return path.join(main, '.fgos', 'runtime', RUN_MEMORY_FILE);
}

/** The memory record at `file`, or null when absent or not a record. */
export function readRunMemory(file) {
  try {
    const record = JSON.parse(fs.readFileSync(file, 'utf8'));
    return record?.peakBytes > 0 && Number.isInteger(record.concurrency) && record.concurrency >= 1 ? record : null;
  } catch {
    return null;
  }
}

/** Total and available memory in bytes from /proc/meminfo, or null where it cannot be read. */
export function readMeminfo(read = () => fs.readFileSync('/proc/meminfo', 'utf8')) {
  try {
    const text = read();
    const kb = (key) => Number(new RegExp(`^${key}:\\s+(\\d+) kB`, 'm').exec(text)?.[1]);
    const totalBytes = kb('MemTotal') * 1024;
    const availableBytes = kb('MemAvailable') * 1024;
    return totalBytes > 0 && availableBytes > 0 ? { totalBytes, availableBytes } : null;
  } catch {
    return null;
  }
}

/** The `--test-concurrency` value the caller forwarded (`=N` or a separate `N`), or null when none was. */
export function forwardedConcurrency(forwardedArgs) {
  for (let i = 0; i < forwardedArgs.length; i++) {
    const arg = forwardedArgs[i];
    if (arg.startsWith('--test-concurrency=')) return Number(arg.slice('--test-concurrency='.length));
    if (arg === '--test-concurrency') return Number(forwardedArgs[i + 1]);
  }
  return null;
}

const mib = (bytes) => Math.round(bytes / (1024 * 1024));

/** `args` without the caller's `--test-concurrency`, in either spelling. */
function withoutConcurrency(args) {
  return args.filter((arg, i) => !arg.startsWith('--test-concurrency') && args[i - 1] !== '--test-concurrency');
}

/**
 * How many test files run at once when the caller named no `--test-concurrency`: as many slots as the memory budget
 * holds at the per-slot peak the last recorded run measured (its peak over the concurrency it ran at), at least 1 and
 * at most one fewer than the cores. The budget is the smaller of `percent` of total memory (the run's scope cap) and
 * the memory available now. No record or no memory reading: null, and Node's own default applies. Returns
 * `{ concurrency, line }`, the line saying the value and the numbers it came from.
 */
export function sizeConcurrency({ record, percent, memory, cores }) {
  if (!record) return { concurrency: null, line: 'run-tests: test concurrency: Node default (no memory peak recorded yet)' };
  if (!memory) return { concurrency: null, line: 'run-tests: test concurrency: Node default (memory unreadable)' };
  const perSlot = record.peakBytes / record.concurrency;
  const cap = percent === null ? Infinity : (memory.totalBytes * percent) / 100;
  const budget = Math.min(cap, memory.availableBytes);
  const concurrency = Math.max(1, Math.min(Math.max(1, cores - 1), Math.floor(budget / perSlot)));
  const capText = percent === null ? 'no cap' : `cap ${percent}% of ${mib(memory.totalBytes)} MiB`;
  return { concurrency, line: `run-tests: test concurrency ${concurrency} from memory: per-slot peak ${mib(perSlot)} MiB (${mib(record.peakBytes)} MiB at concurrency ${record.concurrency}), budget ${mib(budget)} MiB (${capText}, available ${mib(memory.availableBytes)} MiB), ${cores} cores` };
}

/** Records a run's measured peak when every slot was busy at some point (more files than slots); else nothing. */
export function recordRunMemory(file, { peakBytes, concurrency, files }, now = new Date()) {
  if (!(peakBytes > 0) || !(concurrency >= 1) || files <= concurrency) return false;
  fs.mkdirSync(path.dirname(file), { recursive: true });
  const temp = `${file}.${uniqueTmpTag()}.tmp`;
  fs.writeFileSync(temp, `${JSON.stringify({ peakBytes, concurrency, files, at: now.toISOString() })}\n`);
  fs.renameSync(temp, file);
  return true;
}

export function buildTestArgv(files, forwardedArgs = [], { recordDeps = false } = {}) {
  // The guard is preloaded into every test file's process: a `git config` write that would land in
  // this checkout's own repository is refused there, before it can rewrite the owner's identity.
  // The spy records every `git` or hook spawn product code (src, bin, scripts) starts (one-door gate).
  // The witness records which `.fgos` paths the test processes write, so the leak check judges only those.
  // Our reporter stands in for Node's default one; a reporter the caller forwards keeps the run as asked.
  const reporter = forwardedArgs.some((arg) => arg.startsWith('--test-reporter')) ? [] : [`--test-reporter=${pathToFileURL(CASE_REPORTER_PATH).href}`];
  // The dependency recorder loads first, so it wraps child_process beneath the spawn spy and the spy still sees the real caller.
  const recorder = recordDeps ? [`--import=${pathToFileURL(TEST_DEP_RECORDER_PATH).href}`] : [];
  return ['--test', ...reporter, ...recorder, `--import=${pathToFileURL(GIT_CONFIG_GUARD_PATH).href}`, `--import=${pathToFileURL(GIT_SPAWN_SPY_PATH).href}`, `--import=${pathToFileURL(FGOS_WRITE_WITNESS_PATH).href}`, ...forwardedArgs, ...files];
}

/** The product Git/hook spawns the spy recorded during a run, one entry per distinct site. */
export function readGitSpawnLog(file) {
  let text = '';
  try { text = fs.readFileSync(file, 'utf8'); } catch { return []; }
  const sites = new Map();
  for (const line of text.split('\n').filter(Boolean)) {
    const entry = JSON.parse(line);
    const key = `${entry.class ?? ''} ${entry.frame} ${entry.target} ${entry.file} ${entry.args?.[0] ?? ''}`;
    if (!sites.has(key)) sites.set(key, { ...entry, count: 0 });
    sites.get(key).count += 1;
  }
  return [...sites.values()];
}

// The staged release manifest the in-process door needs (`target/debug/fgos` alone has none). Staged once per
// process, and not at all when the caller's env already names this checkout's staged manifest, as the host
// binary is reused when FGOS_HOST_BIN already runs.
let stagedDoor = null;
function stageDoorManifest(childEnv) {
  const manifest = path.join(gitAddonDirectory(REPO_ROOT), 'manifest.json');
  if (childEnv.FGOS_ACTIVE_MANIFEST_PATH !== manifest || !fs.existsSync(manifest)) {
    stagedDoor ??= (() => { const staged = { ...childEnv }; ensureStagedOrBuiltGitAddon(staged, REPO_ROOT); return staged; })();
    Object.assign(childEnv, { FGOS_HOST_BIN: stagedDoor.FGOS_HOST_BIN, FGOS_ACTIVE_RELEASE_PATH: stagedDoor.FGOS_ACTIVE_RELEASE_PATH, FGOS_ACTIVE_MANIFEST_PATH: stagedDoor.FGOS_ACTIVE_MANIFEST_PATH });
  }
}

// This process loads the same staged addon its children use, from the manifest `stageDoorManifest` wrote into
// `childEnv` (the process's own environment is never changed). Loaded once, when the watchdog starts or the run
// looks for strays; no other loader of a staged manifest exists for a script's own process.
let runnerDoorLoaded = false;
function loadRunnerDoor(childEnv) {
  if (runnerDoorLoaded) return;
  const manifestPath = childEnv.FGOS_ACTIVE_MANIFEST_PATH;
  // Without a staged manifest (staging failed for this caller's environment) the process's own door is the only one there is.
  if (manifestPath) loadNativeAddon({ descriptor: { manifest: readStagedManifest(manifestPath), releaseRoot: REPO_ROOT } });
  else nativeDoor();
  runnerDoorLoaded = true;
}

// Windows names are matched without case, as Windows reads them.
const TEST_ENV_KEYS = new Set([
  'PATH', 'HOME', 'USER', 'LOGNAME', 'SHELL', 'LANG', 'LANGUAGE', 'TZ', 'TERM', 'TMPDIR', 'TMP', 'TEMP', 'XDG_RUNTIME_DIR',
  'USERPROFILE', 'HOMEDRIVE', 'HOMEPATH', 'APPDATA', 'LOCALAPPDATA', 'PROGRAMDATA', 'SYSTEMROOT', 'SYSTEMDRIVE', 'WINDIR', 'COMSPEC', 'PATHEXT',
  'NODE_OPTIONS', 'RUSTFLAGS', 'ORT_LIB_LOCATION', 'FGOS_HOST_BIN', 'FGOS_ACTIVE_RELEASE_PATH', 'FGOS_ACTIVE_MANIFEST_PATH', 'FGOS_CLAUDE_COMMAND', 'FGOS_KEEP_TEST_FIXTURES',
  QUEUE_SWITCH_ENV, QUEUE_HELD_ENV,
]);
const TEST_ENV_PREFIXES = ['LC_', 'CARGO_', 'RUSTUP_', 'RUSTC_', 'FGOS_TEST_'];

function isTestEnvKey(key) {
  const name = key.toUpperCase();
  return TEST_ENV_KEYS.has(name) || TEST_ENV_PREFIXES.some((prefix) => name.startsWith(prefix));
}

/**
 * The env every spawned `node --test` run gets, whoever spawns it (the full
 * suite, the canary, the selector's related run, mutation and coverage runs):
 * - only the caller variables TEST_ENV_KEYS and TEST_ENV_PREFIXES name: the OS
 *   and login inputs every process has, the toolchains the suite builds with,
 *   and the suite's own knobs. Everything else the shell that started the run
 *   exports would make a result depend on who started it: an enclosing
 *   `node --test`'s NODE_TEST_CONTEXT (the nested run reports to a parent that
 *   is not listening and exits 0 without running a test), the FGOS_STATE_ROOT
 *   the host pins into every payload (fixtures that set only FGOS_STATE_HOME
 *   would reach the real state root), herdr's HERDR_* (every Unit would run
 *   through the real herdr server, ~10x as long), and an agent CLI's session
 *   id (session identity reads it). A test that means one of these sets it;
 * - FGOS_CLAUDE_COMMAND naming a binary that does not exist, unless the
 *   caller names one: doctor and setup in a fixture would otherwise run the
 *   real `claude` CLI, reach the network and change the real user's plugin
 *   registrations; a test that probes the claude rows sets its own;
 * - AGY_CLI_DISABLE_AUTO_UPDATE, agy's own switch: doctor in a fixture asks a
 *   real `agy` for its models, and under a fresh HOME agy starts a detached
 *   self-updater that outlives the test and fails the run's leftover check;
 * - on darwin, TMPDIR/TMP/TEMP resolved through realpath (/var -> /private/var).
 */
export function buildTestEnv(env = process.env) {
  const childEnv = Object.fromEntries(Object.entries(env).filter(([key]) => isTestEnvKey(key)));
  childEnv.FGOS_CLAUDE_COMMAND ||= '/nonexistent/fgos-test-claude-binary';
  childEnv.AGY_CLI_DISABLE_AUTO_UPDATE = 'true';
  if (process.platform === 'darwin') {
    const tempRoot = env.TMPDIR || os.tmpdir();
    try {
      const realTempRoot = fs.realpathSync(tempRoot);
      childEnv.TMPDIR = realTempRoot;
      childEnv.TMP = realTempRoot;
      childEnv.TEMP = realTempRoot;
    } catch {
      // If the runner's temp root disappears, let Node's normal temp logic fail naturally.
    }
  }
  try {
    const hostBin = ensureHostBin(childEnv, REPO_ROOT);
    if (hostBin) {
      childEnv.FGOS_HOST_BIN = hostBin;
    }
    stageDoorManifest(childEnv);
  } catch (err) {
    // A caller that only builds an env (the canary, the selector) lets a test that needs the host fail with a clear
    // diagnostic; a run that spawns tests reads `stagingFailure` and refuses (`runSelectedTests`).
    console.error(`run-tests: warning: failed to ensure host binary: ${err.message}`);
    Object.defineProperty(childEnv, STAGING_FAILURE, { value: err.message, enumerable: false });
  }
  return childEnv;
}

/** Non-enumerable mark on an env `buildTestEnv` could not stage; never reaches a child process. */
const STAGING_FAILURE = Symbol('stagingFailure');

/**
 * The line the active release of another machine reads from a check's log as "this red names no test for part of its
 * failure", so it is never taken for trunk red there. This tree's verify reads the check's report instead.
 */
export const UNNAMED_FAILURE_LINE = 'check failure without test names:';

/**
 * The process exit of a run that something other than a failing test made red. 1 says "tests failed", and only that is
 * rerun by `fgos coding test`: a rerun of the named files cannot clear a guard.
 */
export const GUARD_FAILURE_EXIT = 2;

/** The exit of a run `result`, with the suite report's status after it. */
export function exitStatus({ status, guardFailed }, reportStatus = 0) {
  return guardFailed || reportStatus ? GUARD_FAILURE_EXIT : status;
}

/** A guard of this runner failed the run: no test file stands for that failure. */
function failByGuard(result) {
  result.status = result.status !== 0 ? result.status : 1;
  result.guardFailed = true;
}

/**
 * The nearest `.fgos` directory at or above the temp root the runner gives tests, or null. Test fixtures
 * live under that root and walk up for a project, so a `.fgos` above it makes the temp root itself the project.
 */
export function strayFgosAbove(tempRoot) {
  for (let dir = path.resolve(tempRoot); ; dir = path.dirname(dir)) {
    const candidate = path.join(dir, '.fgos');
    if (fs.existsSync(candidate)) return candidate;
    if (path.dirname(dir) === dir) return null;
  }
}

/**
 * Runs `node --test` against an EXPLICIT, already-resolved file list (P03:
 * the shared seam between the full-suite door and the canary runner).
 * Applies the exact same env/argv construction `runTests()` always has
 * (the test env, the darwin TMPDIR realpath fix, argv
 * as a literal array -- never a shell string) so a canary run and the full
 * run are byte-for-byte identical in every way except which files are
 * selected. Returns `{ status, files }`, same shape as `runTests()`.
 */
export const KEEP_TMP_ENV = 'FGOS_TEST_KEEP_TMP';
export const FILE_TIMEOUT_ENV = 'FGOS_TEST_FILE_TIMEOUT_MS';
export const DEFAULT_FILE_TIMEOUT_MS = 10 * 60 * 1000;
// Explicit per-file limits (repo-relative posix path -> ms) for a test that is
// legitimately slower than the default. Add an entry only with the measured
// duration that justifies it, never to hide a hang.
//
// Each `fgctl init`, `upgrade` or `repair` runs the real runtime tail: one to three `fgos doctor` runs, and on
// Windows every doctor carries about 25 s of `lock-borrow-vectors` (real git commands under a borrowed lock) on top
// of the cost of starting each process, so one tail takes 100 to 145 s there. These files run one tail per case and
// share a workspace wherever a case can restore it, so the tail count is already the least their proofs need.
// Measured on windows-latest (the whole file alone, 4 cores): fgctl-upgrade 1330 s, fgctl-init 1021 s,
// fgctl-init-download-sources about 1050 s. closing-block keeps three tails on Windows (the workspace init, repair and
// the same-release upgrade; its other three init cases are a named gap) and took 306 s and 405 s alone in two identical
// jobs, over 600 s beside the other rust-host files of a shard.
// fgctl-init-download runs two full tails (the FGCTL_VERSION and the pin-without-v cases, 230 to 260 s each beside the
// doctor-heavy setup files of shard 5/6) and took 462 s and 519 s in two identical shard runs, 618 s in a release run.
export const FILE_TIMEOUT_OVERRIDES_MS = {
  'test/rust-host/fgctl-upgrade.test.mjs': 2_400_000,
  'test/rust-host/fgctl-init.test.mjs': 1_800_000,
  'test/rust-host/fgctl-init-download-sources.test.mjs': 1_800_000,
  'test/rust-host/fgctl-init-download.test.mjs': 1_200_000,
  'test/rust-host/closing-block.test.mjs': 1_200_000,
};
const WATCHDOG_PATH = fileURLToPath(new URL('./lib/test-file-watchdog.mjs', import.meta.url));
const DEFAULT_WATCHDOG_POLL_MS = 5000;
// How long the launcher waits for the watchdog to prove it can kill before it gives up on starting the run.
const WATCHDOG_READY_MS = 20_000;

/**
 * Starts the per-file time limit supervisor (see lib/test-file-watchdog.mjs)
 * as a sibling process -- the caller blocks in spawnSync, so it cannot watch
 * itself. Returns `{ failure() -> string|null, stop() -> [{file, elapsedMs, limitMs, refused}] }`:
 * `failure()` says why no time limit is running (the caller must not start a test then); `stop()` ends
 * the supervisor and reports every file that outran its limit, with the kills the door refused.
 */
function startFileWatchdog({ files, env, fileTimeoutMs, pollMs, tempDir, cleanDirs, repo, log, memoryUnit = null }) {
  const limits = {};
  for (const file of files) {
    // Keyed exactly as passed to `node --test`: each file's runner process
    // carries that same string as its last argv element.
    limits[file] = FILE_TIMEOUT_OVERRIDES_MS[file.split(path.sep).join('/')] ?? fileTimeoutMs;
  }
  let parentRecord;
  try {
    // Windows has no process door for an arbitrary pid: the watchdog probes the launcher's bare pid there.
    if (process.platform === 'win32') {
      parentRecord = { pid: process.pid };
    } else {
      loadRunnerDoor(env);
      parentRecord = selfRecord();
    }
  } catch (err) {
    return { stop: () => [], failure: () => `the process door is unavailable: ${err.message}` };
  }
  const limitsFile = path.join(tempDir, WATCHDOG_LIMITS_FILE);
  const outFile = path.join(tempDir, WATCHDOG_TIMEOUTS_FILE);
  const memoryFile = path.join(tempDir, WATCHDOG_MEMORY_FILE);
  fs.writeFileSync(limitsFile, JSON.stringify(limits));
  fs.writeFileSync(outFile, '');
  const child = spawnAsync(
    process.execPath,
    [WATCHDOG_PATH, `--parent=${process.pid}`, `--parent-record=${JSON.stringify(parentRecord)}`, `--poll-ms=${pollMs}`, `--limits=${limitsFile}`, `--out=${outFile}`, `--clean=${JSON.stringify(cleanDirs)}`, `--repo=${repo}`, ...(memoryUnit ? [`--memory-unit=${memoryUnit}`, `--memory-out=${memoryFile}`] : [])],
    // Without the run's temp roots: the `ps` it spawns on every poll inherits its environment, and a child that carried
    // them would be a stray of the run for as long as it lives.
    { env: Object.fromEntries(Object.entries(env).filter(([key]) => !STRAY_ENV_KEYS.includes(key))), stdio: ['ignore', 'ignore', 'inherit'] },
  );
  child.on('error', (err) => log(`run-tests: warning: per-file time limit not running: ${err.message}`));
  // A line the watchdog is still writing does not parse yet; it is read again at the next look.
  const journal = () => fs.readFileSync(outFile, 'utf8').split('\n').filter(Boolean).flatMap((line) => { try { return [JSON.parse(line)]; } catch { return []; } });
  // The launcher blocks in spawnSync, so no process event reaches it: the watchdog says `ready` (after it proved the
  // door works) or `failed` in its journal, and no test starts before one of them. A run without its time limit fails.
  const deadline = Date.now() + WATCHDOG_READY_MS;
  let entries = journal();
  while (!entries.some((entry) => entry.ready || entry.failed) && Date.now() < deadline) {
    Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 25);
    entries = journal();
  }
  const failed = entries.find((entry) => entry.failed)?.failed
    ?? (entries.some((entry) => entry.ready) ? null : `the watchdog did not report ready within ${WATCHDOG_READY_MS / 1000}s`);
  if (failed) child.kill('SIGTERM');
  return {
    pid: child.pid,
    failure: () => failed,
    // The highest memory.peak the watchdog read from the run's scope, in bytes; null when it read none.
    memoryPeak() {
      try { const bytes = Number(fs.readFileSync(memoryFile, 'utf8')); return bytes > 0 ? bytes : null; } catch { return null; }
    },
    stop() {
      child.kill('SIGTERM');
      const hits = [];
      for (const entry of journal()) {
        if (entry.refused) hits.find((hit) => hit.pid === entry.pid)?.refused.push(...entry.refused);
        else if (!entry.ready && !entry.failed) hits.push({ ...entry, refused: [] });
      }
      return hits;
    },
  };
}
/**
 * The identity keys (user.*, author.*, committer.*) the checkout's repository config holds, as
 * `scope: key=value` lines. A fixture that configures an identity in the wrong repository changes
 * exactly this, and every later commit of the checkout's owner then carries the fixture's name.
 * Covers the shared config and a linked worktree's own config.worktree; the machine-wide config is
 * not this checkout's. Empty when `cwd` is not a repository.
 */
export const GIT_IDENTITY_KEYS = '^(user|author|committer)\\.';
export function snapshotGitIdentity(cwd) {
  const dirs = repositoryDirs(cwd);
  if (!dirs) return [];
  const pattern = new RegExp(GIT_IDENTITY_KEYS);
  const shared = path.join(dirs.commonDir, 'config');
  const lines = configEntries(shared, pattern).map((line) => `local: ${line}`);
  // Without extensions.worktreeConfig, a checkout's config.worktree is not read at all.
  if (configEntries(shared, /^extensions\.worktreeconfig$/).at(-1)?.split(' ')[1] === 'true') {
    lines.push(...configEntries(path.join(dirs.gitDir, 'config.worktree'), pattern).map((line) => `worktree: ${line}`));
  }
  return lines.sort();
}

// The temp roots every test process of a run inherits: a process that still holds one of the run's dirs is its own.
const STRAY_ENV_KEYS = ['TMPDIR', 'FGOS_TEST_FIXTURE_ROOT'];

/**
 * Stops what still runs for the run's own temp dirs `roots` (a fixture's child the test never stopped, about to lose
 * the directory it runs in): a process whose executable, working directory or inherited temp root is inside one.
 * The door's scan reads each identity before its other facts and the stop signals that identity, so a pid reused in
 * between receives nothing. `exclude` names pids that are the run's own (its watchdog, still exiting).
 * Returns `{ strays: [{pid, args}], refusals: [line] }`. A stray that is gone is not a refusal; one whose identity
 * could not be read, one still alive after the kill, a refused signal and an unavailable door are, each with a next step.
 */
export function stopStrays(roots, { env, exclude = [], stop = stopProcessesInside } = {}) {
  // The door cannot scan on Windows: nothing is known to run there, as before.
  if (process.platform === 'win32') return { strays: [], refusals: [] };
  const strays = new Map();
  const refusals = new Set();
  let views;
  try {
    loadRunnerDoor(env);
    views = scan({ envKeys: STRAY_ENV_KEYS });
  } catch (err) {
    return { strays: [], refusals: [`the process door is unavailable, so no stray could be looked for: ${err.message}`] };
  }
  if (views === 'unsupported') return { strays: [], refusals: [] };
  views = views.filter((view) => !exclude.includes(view.pid));
  for (const root of roots.filter(Boolean)) {
    for (const view of processesInside(root, { envKeys: STRAY_ENV_KEYS, views })) strays.set(view.pid, { pid: view.pid, args: (view.cmdline ?? []).join(' ') });
    try {
      for (const view of stop(root, { envKeys: STRAY_ENV_KEYS, views, graceMs: 500 }).left) {
        const why = view.tuple === null ? `its identity could not be read${view.unreadable ? ` (${JSON.stringify(view.unreadable)})` : ''}` : 'it is still running after the kill';
        refusals.add(refusalAdvice(view.pid, why));
      }
    } catch (err) {
      refusals.add(`${err.message}; check \`ps -o pid,lstart,args\` for what runs in ${root}, then stop it`);
    }
  }
  return { strays: [...strays.values()], refusals: [...refusals] };
}

/** What changed between two `snapshotGitIdentity` results: `{ added, removed, changed }`. */
export function diffGitIdentity(before, after) {
  const asMap = (lines) => new Map(lines.map((line) => {
    const space = line.indexOf(' ', line.indexOf(': ') + 2);
    return [space < 0 ? line : line.slice(0, space), line];
  }));
  const b = asMap(before);
  const a = asMap(after);
  const added = [];
  const removed = [];
  const changed = [];
  for (const [key, line] of a) {
    if (!b.has(key)) added.push(line);
    else if (b.get(key) !== line) changed.push(`${b.get(key)} -> ${line}`);
  }
  for (const [key, line] of b) if (!a.has(key)) removed.push(line);
  return { added, removed, changed, leaked: added.length + removed.length + changed.length > 0 };
}

/**
 * Every entry still present directly under a run's temp root, grouped by name prefix (the random
 * mkdtemp suffix cut off): `{ prefix: count }`. The root is the run's own fresh dir, so each entry
 * was created during the run, whatever prefix the test chose (`fgos-*`, `srh*`, `hc*`, `rot-*`,
 * `mbx-bind-*`); only the files the runner itself writes (RUNNER_OWN_FILES) are not a test's. Every test process removes its
 * own temp tree at exit, so anything left here came from a file that skipped that, a killed file,
 * or a child that outlived it.
 */
export function leftoverTempPrefixes(root, readdir = fs.readdirSync) {
  const counts = {};
  let names = [];
  try { names = readdir(root); } catch { return counts; }
  for (const name of names) {
    if (RUNNER_OWN_FILES.includes(name) || POWERSHELL_POLICY_PROBE.test(name)) continue;
    const prefix = name.replace(/[A-Za-z0-9_]{6}$/, '');
    counts[prefix] = (counts[prefix] || 0) + 1;
  }
  return counts;
}

/**
 * What a run can say about each `fgos-tp-*` tree left under `root`: the test file that owns it (the
 * `.owner` file test/helpers/process-tmp-root.mjs writes into it) and its top-level entries with their
 * modification times, so a leftover names its file and shows whether something wrote into it late.
 */
export function describeLeftoverTemps(root) {
  let names = [];
  try { names = fs.readdirSync(root); } catch { return []; }
  return names.filter((name) => name.startsWith('fgos-tp-')).map((name) => {
    const dir = path.join(root, name);
    let owner = null;
    try { owner = fs.readFileSync(path.join(dir, '.owner'), 'utf8').trim(); } catch { /* not written */ }
    let entries = [];
    try {
      entries = fs.readdirSync(dir).filter((entry) => entry !== '.owner').slice(0, 20).map((entry) => {
        let mtime = '?';
        try { mtime = fs.lstatSync(path.join(dir, entry)).mtime.toISOString(); } catch { /* gone meanwhile */ }
        return `${entry}@${mtime}`;
      });
    } catch { /* unreadable */ }
    return { name, owner, entries };
  });
}

/** The dev door's own run directories: runtime state it creates and prunes itself (scripts/run-rust-dev-host.mjs). */
export function isDevHostRunPath(relPath) {
  // `relPath` is relative to `.fgos`.
  const devHost = buildDirectoryPath('dev-host').replace(/^\.fgos\//, '');
  const norm = relPath.split(path.sep).join('/');
  return norm === devHost || norm.startsWith(`${devHost}/`);
}

export const SENSITIVE_FGOS_FILES = new Set(['secrets.local.env', 'secrets.env']);

/** The records the `.fgos` write witness left: how many processes loaded it, and each path first touched. */
export function readFgosWriteWitness(file) {
  let text = '';
  try { text = fs.readFileSync(file, 'utf8'); } catch { return { loads: 0, touched: new Map() }; }
  let loads = 0;
  const touched = new Map();
  for (const line of text.split('\n').filter(Boolean)) {
    let entry;
    try { entry = JSON.parse(line); } catch { continue; }
    if (entry.kind === 'load') loads += 1;
    else if (entry.kind === 'write' && entry.path && !touched.has(entry.path)) touched.set(entry.path, entry.before ?? { exists: false });
  }
  return { loads, touched };
}

function directoryHoldsFiles(dir) {
  try {
    return fs.readdirSync(dir, { withFileTypes: true }).some((entry) => (entry.isDirectory() ? directoryHoldsFiles(path.join(dir, entry.name)) : true));
  } catch { return false; }
}

/**
 * Compares each `.fgos` path a test process touched, as it was just before the first touch, with what
 * it is now: added (absent, present now), deleted (present, gone now) or modified (size or mtime
 * differ; a directory that stays a directory is unchanged). A path a test wrote and removed again
 * is unchanged. Secret files and `allowedMutations` are skipped.
 */
export function diffFgosWrites(touched, fgosDir, allowedMutations = new Set()) {
  const added = [];
  const modified = [];
  const deleted = [];
  for (const [relPath, before] of touched) {
    if (allowedMutations.has(relPath) || SENSITIVE_FGOS_FILES.has(path.basename(relPath)) || isDevHostRunPath(relPath)) continue;
    let now = null;
    try {
      const stat = fs.lstatSync(path.join(fgosDir, relPath));
      now = { isDir: stat.isDirectory(), size: stat.size, mtimeMs: stat.mtimeMs };
    } catch { /* gone */ }
    if (!before.exists && now) {
      if (!now.isDir || directoryHoldsFiles(path.join(fgosDir, relPath))) added.push(relPath);
    }
    else if (before.exists && !now) deleted.push(relPath);
    else if (before.exists && now) {
      const same = before.isDir && now.isDir ? true : !before.isDir && !now.isDir && before.size === now.size && before.mtimeMs === now.mtimeMs;
      if (!same) modified.push(relPath);
    }
  }
  added.sort();
  modified.sort();
  deleted.sort();
  return { added, modified, deleted, leaked: added.length > 0 || modified.length > 0 || deleted.length > 0 };
}

function fgosDirOf(cwd) {
  const dir = path.join(cwd, '.fgos');
  try { return fs.realpathSync(dir); } catch { /* not there yet */ }
  try { return path.join(fs.realpathSync(cwd), '.fgos'); } catch { return dir; }
}

export const RUN_TEMP_PREFIX = 'fgos-test-run-';

/**
 * A fresh per-run temp dir under `root` that records its owner (this process's identity through the process door)
 * in a marker file, so a later run can tell a live run's dir from a dead one's. An owner that cannot be read leaves
 * the marker without one, and such a dir is never swept.
 */
export function runOwnerRecord(env = process.env) {
  const record = selfRecord();
  // Inside another PID namespace the run's own pid means nothing to a sweeper outside it. The gate that made the
  // namespace puts its host tuple in FGOS_PIDNS_ANCHOR, and the door judges a record carrying that anchor dead once
  // the anchor is dead (docs/platform/process/spec.md). Without an anchor the door cannot judge it, and the dir stays.
  let anchor = null;
  try { anchor = JSON.parse(env.FGOS_PIDNS_ANCHOR ?? 'null'); } catch { /* not a record */ }
  return anchor && typeof anchor === 'object' && !Array.isArray(anchor) ? { ...record, anchor } : record;
}

export function makeRunTemp(root, { owner = runOwnerRecord } = {}) {
  const dir = fs.mkdtempSync(path.join(root, RUN_TEMP_PREFIX));
  let record = null;
  try { record = owner(); } catch { /* the door is unavailable: the dir stays unsweepable, never wrongly swept */ }
  try { fs.writeFileSync(path.join(dir, RUN_OWNER_MARKER), JSON.stringify({ owner: record })); } catch { /* best effort */ }
  return dir;
}

/**
 * Runs `fn` with `env` (default: this process's) pointing TMPDIR/TMP/TEMP at ONE per-run root, made before any
 * staging or build, so every cargo build and every child writes its scratch files there. The root is removed
 * when `fn` ends, fails, or the process exits; a root left by a killed run is swept (same `fgos-test-run-`
 * name as the suite's own run dir). A TMPDIR that does not exist falls back to `os.tmpdir()`.
 */
export function withRunRoot(fn, { env = process.env, log = () => {} } = {}) {
  const saved = { TMPDIR: env.TMPDIR, TMP: env.TMP, TEMP: env.TEMP };
  let base = env.TMPDIR || os.tmpdir();
  if (!fs.existsSync(base)) base = os.tmpdir();
  let root = null;
  try {
    if (env[KEEP_TMP_ENV] !== '1') sweepDeadRunTemps(base, { log });
    root = makeRunTemp(base);
  } catch {
    root = null;
  }
  const remove = () => {
    if (root && env[KEEP_TMP_ENV] !== '1') { try { fs.rmSync(root, { recursive: true, force: true, maxRetries: 3 }); } catch { /* best effort */ } }
  };
  if (root) {
    process.once('exit', remove);
    Object.assign(env, { TMPDIR: root, TMP: root, TEMP: root });
  }
  try {
    return fn(root);
  } finally {
    for (const [key, value] of Object.entries(saved)) { if (value === undefined) delete env[key]; else env[key] = value; }
    process.removeListener('exit', remove);
    remove();
  }
}

/**
 * Removes the `fgos-test-run-*` dirs under `root` whose owning run is dead by the process door's judgement. A dir
 * whose owner is alive or unknown, or that has no readable marker, is left alone. Returns the removed and the
 * left-alone dirs (each with its reason).
 */
export function sweepDeadRunTemps(root, { judge: judgeOwner = judge, log = () => {} } = {}) {
  const removed = [];
  const kept = [];
  let names = [];
  try { names = fs.readdirSync(root); } catch { return { removed, kept }; }
  for (const name of names) {
    if (!name.startsWith(RUN_TEMP_PREFIX)) continue;
    const dir = path.join(root, name);
    let owner = null;
    try { owner = JSON.parse(fs.readFileSync(path.join(dir, RUN_OWNER_MARKER), 'utf8')).owner; } catch { /* no marker */ }
    if (!owner || typeof owner !== 'object') { kept.push({ dir, reason: 'no owner recorded' }); continue; }
    let verdict = 'unknown';
    try { verdict = judgeOwner(owner); } catch { /* the door is unavailable */ }
    if (verdict !== 'dead') { kept.push({ dir, reason: `owner is ${verdict}` }); continue; }
    try {
      fs.rmSync(dir, { recursive: true, force: true, maxRetries: 3 });
      removed.push(dir);
    } catch (err) {
      kept.push({ dir, reason: `not removed: ${err.message}` });
    }
  }
  if (removed.length) log(`run-tests: removed ${removed.length} temp dir(s) of dead runs under ${root}`);
  return { removed, kept };
}

export function runSelectedTests(files, {
  cwd = REPO_ROOT,
  forwardedArgs = [],
  execPath = process.execPath,
  spawn = spawnSync,
  env = process.env,
  stdio = 'inherit',
  log = (msg) => console.error(msg),
  allowedFgosMutations = new Set(),
  fileTimeoutMs = Number(env[FILE_TIMEOUT_ENV]) || DEFAULT_FILE_TIMEOUT_MS,
  watchdogPollMs = DEFAULT_WATCHDOG_POLL_MS,
  // Only a real spawnSync has child processes to supervise.
  watchdog = spawn === spawnSync,
  // Removes one stray registration whose checkout is gone; the Worktree port by default.
  pruneCheckout = undefined,
  // Stops what runs inside one dir by the door's identities (`stopProcessesInside`); a seam for a refusal.
  stopInside = stopProcessesInside,
  // Starts the per-file time limit; a seam for a watchdog that cannot start.
  startWatchdog = startFileWatchdog,
  // The systemd-run that caps the run's memory (probed with the env the run uses); only a real spawnSync starts a real
  // scope. A seam for a fake one, or null for none.
  systemdRun = undefined,
  // Percent of RAM the run may hold: release.gate.memoryPercent. A seam; null runs uncapped.
  memoryPercent = undefined,
  // Where the run's measured memory is read from and recorded to; only a real spawnSync sizes from it. Null: neither.
  memoryRecordPath = spawn === spawnSync ? runMemoryPath(cwd) : null,
  // Total and available memory; a seam.
  readMemory = readMeminfo,
  cores = os.availableParallelism(),
  // The most test files at once this run may have: its test seats, else the number its parent handed down. The memory
  // sizing and a caller's `--test-concurrency` may only lower it. Null: no limit of this kind.
  seats = inheritedSeats(env) || null,
} = {}) {
  const relFiles = files.map((file) => path.relative(cwd, file));
  const stray = strayFgosAbove(env.TMPDIR || os.tmpdir());
  if (stray) {
    return {
      status: 1,
      files: relFiles,
      message: `run-tests: refusing to start: ${stray} sits above the temp root the tests use, so fixtures there would resolve that directory as their project. Remove ${stray} and run again.`,
    };
  }
  const childEnv = buildTestEnv(env);
  const junitTo = env[JUNIT_ENV] ? path.resolve(cwd, env[JUNIT_ENV]) : null;
  delete childEnv[JUNIT_ENV];
  if (junitTo) {
    // A report left by an earlier run is never this run's.
    fs.rmSync(junitTo, { force: true });
    childEnv[RUNNER_JUNIT_ENV] = junitTo;
  }
  // No staged addon and host means no test can run its door: refuse by name, never a green "ran nothing".
  if (childEnv[STAGING_FAILURE]) {
    return { status: 1, files: relFiles, message: `run-tests: ERROR: no test was run: the native addon and host binary could not be staged: ${childEnv[STAGING_FAILURE]}` };
  }
  const runner = systemdRun !== undefined ? systemdRun : spawn === spawnSync ? userScopeRunner(childEnv) : null;
  const percent = memoryPercent !== undefined ? memoryPercent : runner ? configuredMemoryPercent() : null;
  // An explicit --test-concurrency wins; otherwise the concurrency is sized from the last measured peak.
  const explicitConcurrency = forwardedConcurrency(forwardedArgs);
  const sizing = explicitConcurrency !== null
    ? { concurrency: explicitConcurrency, line: `run-tests: test concurrency ${explicitConcurrency} (--test-concurrency given)` }
    : memoryRecordPath ? sizeConcurrency({ record: readRunMemory(memoryRecordPath), percent, memory: readMemory(), cores }) : { concurrency: null, line: null };
  if (sizing.line) log(sizing.line);
  const named = explicitConcurrency ?? sizing.concurrency;
  const concurrency = seats === null ? named : Math.min(seats, named ?? seats);
  if (concurrency !== named) log(`run-tests: test concurrency ${concurrency} (${seats} test seats)`);
  const runArgs = concurrency === null || concurrency === explicitConcurrency
    ? forwardedArgs
    : [`--test-concurrency=${concurrency}`, ...withoutConcurrency(forwardedArgs)];
  const scopeUnit = `fgos-test-${process.pid}-${testScopeCounter++}`;
  let runTemp = null;
  try {
    const tempRoot = childEnv.TMPDIR || os.tmpdir();
    // A run killed before its cleanup left its dir behind; the owner marker tells a dead run's dir from a live one's.
    if (env[KEEP_TMP_ENV] !== '1') sweepDeadRunTemps(tempRoot, { log });
    runTemp = makeRunTemp(tempRoot);
    childEnv.TMPDIR = runTemp;
    childEnv.TMP = runTemp;
    childEnv.TEMP = runTemp;
  } catch {
    // If the temp root is unusable, let Node's normal temp logic fail naturally.
    runTemp = null;
  }

  // An exit that skips the cleanup below (process.exit from a handler, an uncaught throw) still removes the dir.
  const removeRunTempAtExit = () => {
    if (runTemp && env[KEEP_TMP_ENV] !== '1') { try { fs.rmSync(runTemp, { recursive: true, force: true }); } catch { /* best effort */ } }
  };
  if (runTemp) process.once('exit', removeRunTempAtExit);

  // Fixtures that confined workers must reach live outside /tmp. A per-run root removed here also
  // covers a test file the watchdog killed, which never runs its own exit cleanup.
  let fixtureRoot = null;
  if (fs.existsSync('/var/tmp') && env[KEEP_TMP_ENV] !== '1') {
    try {
      fixtureRoot = fs.mkdtempSync('/var/tmp/fgos-test-fixtures-');
      childEnv.FGOS_TEST_FIXTURE_ROOT = fixtureRoot;
    } catch {
      fixtureRoot = null;
    }
  }

  const fgosDir = fgosDirOf(cwd);
  const identityBefore = snapshotGitIdentity(cwd);

  let result;
  let timedOut = [];
  const tempLeftovers = {};
  const tempLeftoverDetails = [];
  let strayWorktrees = [];
  let strayProcesses = [];
  let strayRefusals = [];
  const supervisor = watchdog && !runTemp
    ? { stop: () => [], failure: () => 'the run has no usable temp directory to hold it' }
    : watchdog
    ? startWatchdog({ files: relFiles, env: childEnv, fileTimeoutMs, pollMs: watchdogPollMs, tempDir: runTemp, cleanDirs: env[KEEP_TMP_ENV] === '1' ? [] : [runTemp, fixtureRoot].filter(Boolean), repo: cwd, log, memoryUnit: runner && percent !== null ? scopeUnit : null })
    : null;
  const spawnLog = path.join(runTemp ?? fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-test-spy-')), GIT_SPAWN_SPY_FILE);
  childEnv[GIT_SPAWN_SPY_LOG_ENV] = spawnLog;
  const cpuLog = path.join(path.dirname(spawnLog), TEST_FILE_CPU_FILE);
  childEnv[CPU_LOG_ENV] = cpuLog;
  const witnessLog = path.join(path.dirname(spawnLog), WRITE_WITNESS_FILE);
  childEnv[FGOS_WRITE_WITNESS_LOG_ENV] = witnessLog;
  childEnv[FGOS_WRITE_WITNESS_DIR_ENV] = fgosDir;
  const caseCountLog = path.join(path.dirname(spawnLog), CASE_COUNT_FILE);
  childEnv[CASE_COUNT_LOG_ENV] = caseCountLog;
  let vanished = [];
  let witness = null;
  let spawned = false;
  let spawnFailed = false;
  let killedBy = null;
  let noCaseCounts = false;
  let noJunit = false;
  let gitSpawns = [];
  try {
    if (supervisor?.failure()) {
      // No time limit means a hang can hold the run for hours: refuse before any test starts.
      result = { status: 1, files: relFiles, runTemp, wallSeconds: 0, cpuSeconds: null, fileCpu: [] };
    } else {
      const started = Date.now();
      const cpuBefore = waitedCpuSeconds();
      const recordDeps = Boolean(env[DEP_RECORD_ENV]);
      if (recordDeps) {
        childEnv.FGOS_TEST_DEP_LOG = path.resolve(env[DEP_RECORD_ENV]);
        childEnv.FGOS_TEST_DEP_ROOT = cwd;
      }
      const [command, commandArgs] = cappedRunCommand(execPath, buildTestArgv(relFiles, runArgs, { recordDeps }), { systemdRun: runner, percent, unit: scopeUnit });
      const spawnResult = spawn(command, commandArgs, { cwd, env: childEnv, stdio });
      const cpuAfter = waitedCpuSeconds();
      spawned = true;
      spawnFailed = Boolean(spawnResult.error);
      killedBy = spawnResult.signal ?? null;
      result = {
        status: spawnResult.status ?? 1, files: relFiles, runTemp, wallSeconds: (Date.now() - started) / 1000,
        cpuSeconds: cpuBefore === null || cpuAfter === null ? null : cpuAfter - cpuBefore,
        fileCpu: readTestFileCpu(cpuLog, cwd, relFiles),
      };
      gitSpawns = readGitSpawnLog(spawnLog);
    }
  } finally {
    if (supervisor) {
      timedOut = supervisor.stop();
      const peakBytes = supervisor.memoryPeak?.() ?? null;
      if (peakBytes !== null && memoryRecordPath) {
        // Node's default runs one fewer file at once than there are cores.
        const ran = concurrency ?? Math.max(1, cores - 1);
        log(`run-tests: memory peak ${mib(peakBytes)} MiB at test concurrency ${ran} over ${relFiles.length} files`);
        try { recordRunMemory(memoryRecordPath, { peakBytes, concurrency: ran, files: relFiles.length }); } catch (err) { log(`run-tests: warning: memory peak not recorded: ${err.message}`); }
      }
    }
    for (const root of [runTemp, fixtureRoot]) {
      if (!root) continue;
      for (const [prefix, count] of Object.entries(leftoverTempPrefixes(root))) tempLeftovers[prefix] = (tempLeftovers[prefix] || 0) + count;
      tempLeftoverDetails.push(...describeLeftoverTemps(root));
    }
    strayWorktrees = worktreeRegistrationsUnder(cwd, [runTemp, fixtureRoot]);
    // The per-file supervisor is still exiting from its SIGTERM; it is this run's own, not a test's.
    ({ strays: strayProcesses, refusals: strayRefusals } = stopStrays([runTemp, fixtureRoot], { env: childEnv, exclude: supervisor?.pid ? [supervisor.pid] : [], stop: stopInside }));
    // Read after the strays are stopped (a late write by a witnessed stray counts) and before the log's dir goes.
    if (spawned) witness = readFgosWriteWitness(witnessLog);
    if (spawned && !spawnFailed) vanished = vanishedCases(relFiles, cwd, caseCountLog, forwardedArgs);
    // A forwarded reporter replaces the one that writes the counts.
    noCaseCounts = spawned && !forwardedArgs.some((arg) => arg.startsWith('--test-reporter')) && !fs.existsSync(caseCountLog);
    if (spawned && !spawnFailed) reportTestsRun(caseCountLog, env[VERIFY_REPORT_ENV]);
    noJunit = Boolean(junitTo) && spawned && !spawnFailed && !forwardedArgs.some((arg) => arg.startsWith('--test-reporter')) && !fs.existsSync(junitTo);
    if (fixtureRoot) {
      try {
        fs.rmSync(fixtureRoot, { recursive: true, force: true, maxRetries: 3 });
      } catch {
        // Best effort: leftover fixtures must not fail a finished run.
      }
    }
    if (runTemp) {
      if (env[KEEP_TMP_ENV] === '1') {
        log(`run-tests: kept this run's temp dir (${KEEP_TMP_ENV}=1): ${runTemp}`);
      } else {
        try {
          fs.rmSync(runTemp, { recursive: true, force: true, maxRetries: 3 });
        } catch {
          // A file still held open (Windows) must not turn a finished run into a failure.
        }
      }
      process.removeListener('exit', removeRunTempAtExit);
    }
    // A registration whose checkout went with the run's dirs blocks every later worktree add on this
    // machine; take it back now, as the stray processes above are stopped. The run still fails.
    if (strayWorktrees.length) strayWorktrees = pruneGoneCheckouts(cwd, strayWorktrees, { env, prune: pruneCheckout });
  }

  result.timedOut = timedOut;
  if (timedOut.length) {
    log('run-tests: ERROR: test file(s) exceeded the per-file time limit (the watchdog stops their process tree):');
    for (const { file, elapsedMs, limitMs, refused } of timedOut) {
      log(`  ${file}: timed out after ${Math.round(elapsedMs / 1000)}s (limit ${Math.round(limitMs / 1000)}s)`);
      for (const line of refused) log(`    the kill was refused, ${line}`);
    }
    failByGuard(result);
  }

  if (killedBy || noCaseCounts || noJunit) {
    log(`run-tests: ERROR: the test runner ${killedBy ? `was killed by ${killedBy}` : noCaseCounts ? 'left no case counts' : `wrote no JUnit file at ${junitTo}`}, so it did not finish its report`);
    failByGuard(result);
  }

  result.vanishedCases = vanished;
  if (vanished.length) {
    log('run-tests: ERROR: test file(s) reported fewer cases than they declare (the file stopped before its cases ran):');
    for (const { file, declared, reported } of vanished) log(`  ${file}: declared ${declared}, reported ${reported}`);
    failByGuard(result);
  }

  result.tempLeftovers = tempLeftovers;
  if (Object.keys(tempLeftovers).length) {
    log('run-tests: ERROR: test suite left temporary directories behind (name prefix: count):');
    for (const [prefix, count] of Object.entries(tempLeftovers).sort()) log(`  ${prefix}*: ${count}`);
    for (const { name, owner, entries } of tempLeftoverDetails) {
      log(`  ${name}: owner ${owner ?? '(no .owner)'}; entries ${entries.length ? entries.join(', ') : '(none)'}`);
    }
    log('  A test file must import test/helpers/process-tmp-root.mjs first; a killed file leaves its own tree.');
    failByGuard(result);
  }

  result.strayProcesses = strayProcesses;
  if (strayProcesses.length) {
    log('run-tests: ERROR: test suite left processes running in its temp dir (killed now):');
    for (const { pid, args } of strayProcesses) log(`  ${pid}: ${args.slice(0, 200)}`);
    log('  A test that starts a process must stop it, and wait for it, before it removes the fixture the process runs in.');
    failByGuard(result);
  }
  result.strayRefusals = strayRefusals;
  if (strayRefusals.length) {
    log('run-tests: ERROR: a process that ran for this suite could not be stopped, and may still be running:');
    for (const line of strayRefusals) log(`  ${line}`);
    failByGuard(result);
  }
  const limitFailure = supervisor?.failure() ?? null;
  result.limitFailure = limitFailure;
  if (limitFailure) {
    log(`run-tests: ERROR: no test was run: the per-file time limit could not start: ${limitFailure}`);
    failByGuard(result);
  }

  result.strayWorktrees = strayWorktrees;
  if (strayWorktrees.length) {
    log('run-tests: ERROR: test suite left linked-checkout registrations in this repository whose checkouts were in its temp dir:');
    for (const { name, checkout, removed, reason } of strayWorktrees) log(`  ${name}: ${checkout} (${removed ? 'removed now' : `still registered: ${reason}`})`);
    if (strayWorktrees.some((w) => !w.removed)) log('  Every later worktree add here refuses until the ones still registered go: run `git worktree prune` in this checkout.');
    log('  A test that registers a checkout in the real repository must remove it.');
    failByGuard(result);
  }

  // A standalone skill's own spawns are a named class (Git spec §12): counted, not a failure.
  const standaloneSpawns = gitSpawns.filter((s) => s.class === 'standalone-skill-script');
  gitSpawns = gitSpawns.filter((s) => !s.class);
  result.gitSpawns = gitSpawns;
  result.standaloneSkillSpawns = standaloneSpawns;
  if (standaloneSpawns.length) log(`run-tests: ${standaloneSpawns.length} standalone-skill-script Git spawn site(s), outside the product one door: ${[...new Set(standaloneSpawns.map((s) => s.skill))].join(', ')}`);
  if (gitSpawns.length) {
    log('run-tests: ERROR: product code started git or a hook outside the fgos-git driver (Git spec §12, one door):');
    for (const s of gitSpawns) log(`  ${s.frame}: ${s.target} ${s.file} ${(s.args ?? []).join(' ')} (${s.count}x)`);
    log('  Route the call through the typed Git ports of fgos-git; a sandbox repository goes through scripts/lib/sandbox-git.mjs.');
    failByGuard(result);
  }

  // A run refused before any test started has no witness record to read; it has nothing to attribute.
  // The dependency record the caller asked for is this run's own output, also when it sits in this checkout's .fgos.
  const allowed = env[DEP_RECORD_ENV]
    ? new Set([...allowedFgosMutations, path.relative(fgosDir, path.resolve(env[DEP_RECORD_ENV]))])
    : allowedFgosMutations;
  const fgosDiff = witness ? diffFgosWrites(witness.touched, fgosDir, allowed) : { added: [], modified: [], deleted: [], leaked: false };
  result.fgosDiff = fgosDiff;
  if (witness && relFiles.length && witness.loads === 0 && !spawnFailed) {
    fgosDiff.leaked = true;
    log('run-tests: ERROR: the .fgos write witness did not load in the test processes, so no .fgos write could be attributed to this run:');
    log(`  scripts/lib/fgos-write-witness.mjs is preloaded with --import; check that it loads and that its log path (${FGOS_WRITE_WITNESS_LOG_ENV}) is writable.`);
    failByGuard(result);
  }

  if (fgosDiff.added.length || fgosDiff.modified.length || fgosDiff.deleted.length) {
    log('run-tests: ERROR: test suite leaked unexpected files or modifications into .fgos store:');
    if (fgosDiff.added.length) {
      log(`  Added (${fgosDiff.added.length}):`);
      for (const f of fgosDiff.added) log(`    + .fgos/${f}`);
    }
    if (fgosDiff.modified.length) {
      log(`  Modified (${fgosDiff.modified.length}):`);
      for (const f of fgosDiff.modified) log(`    * .fgos/${f}`);
    }
    if (fgosDiff.deleted.length) {
      log(`  Deleted (${fgosDiff.deleted.length}):`);
      for (const f of fgosDiff.deleted) log(`    - .fgos/${f}`);
    }
    failByGuard(result);
  }

  const identityDiff = diffGitIdentity(identityBefore, snapshotGitIdentity(cwd));
  result.gitIdentityDiff = identityDiff;
  if (identityDiff.leaked) {
    log('run-tests: ERROR: test suite changed the git identity held by this checkout\'s own repository config:');
    for (const line of identityDiff.added) log(`  + ${line}`);
    for (const line of identityDiff.removed) log(`  - ${line}`);
    for (const line of identityDiff.changed) log(`  * ${line}`);
    log('  A fixture ran `git config user.*` outside its own temporary repository; restore the keys above with `git config --local`.');
    failByGuard(result);
  }

  if (result.guardFailed) log(`${UNNAMED_FAILURE_LINE} run-tests guard`);
  return result;
}

/** The absolute files of `shard` out of the absolute `discovered` files, split over repo-relative `weights`. */
export function selectShard(discovered, { index, total }, weights, cwd = REPO_ROOT) {
  const byKey = new Map(discovered.map((file) => [repoRelative(cwd, file), file]));
  return partitionFiles([...byKey.keys()], total, weights)[index - 1].map((key) => byKey.get(key));
}

/** What the suite line says of a shard: its position and its predicted load against the mean load of all shards. */
function shardInfo(discovered, { index, total }, weights, cwd) {
  const loads = shardLoads(discovered.map((file) => repoRelative(cwd, file)), total, weights);
  return { index, total, load: loads[index - 1], mean: loads.reduce((a, b) => a + b, 0) / total };
}

/**
 * Runs the full suite, or one shard of it. Returns `{ status, files }` without touching
 * `process.exitCode` itself, so callers (the CLI entrypoint below, or a
 * test) can decide what to do with the result. Refuses (status 1, no
 * spawn) when zero files are discovered -- a portable-looking wrapper that
 * silently selected nothing would be worse than the shell-quoting bug it
 * replaces.
 */
export function runTests({
  root = DEFAULT_TEST_ROOT,
  forwardedArgs = [],
  execPath = process.execPath,
  spawn = spawnSync,
  env = process.env,
  cwd = REPO_ROOT,
  stdio = 'inherit',
  queue = null,
  // Takes the run's test seats after the queue; the CLI door passes `takeTestSeats`.
  takeSeats = null,
  allowedFgosMutations = new Set(),
  // `{ index, total }`: run only that shard of the discovered files, split by `weights` (repo-relative path -> seconds).
  shard = null,
  weights = {},
  ...limitOptions
} = {}) {
  const discovered = discoverTestFiles(root);
  const files = shard ? selectShard(discovered, shard, weights, cwd) : discovered;
  if (discovered.length === 0) {
    return {
      status: 1,
      files: discovered,
      message: `run-tests: discovered 0 test files under "${root}" -- refusing to report a false-green empty run. Check the path or the ".test.mjs" naming convention.`,
    };
  }
  if (files.length === 0) {
    return { status: 1, files, message: `run-tests: shard ${shard.index}/${shard.total} holds no test file out of ${discovered.length} -- refusing to report a false-green empty run.` };
  }
  // A shard also reports what the whole discovered suite is, for the checks that must see every file.
  const run = (runFiles, runOptions) => {
    const result = runSelectedTests(runFiles, runOptions);
    return shard ? { ...result, shard: shardInfo(discovered, shard, weights, cwd), allFiles: discovered.map((f) => path.relative(cwd, f)) } : result;
  };

  // `queue` (the CLI door passes acquireFullSuiteQueue): taken only once
  // there is real work to run, and marked on the child's env so a test that
  // spawns this door itself never waits on its own parent's lock.
  const release = queue?.({ env });
  try {
    return withSeats(takeSeats, queue ? { ...env, [QUEUE_HELD_ENV]: '1' } : env, (held) =>
      run(files, { cwd, forwardedArgs, execPath, spawn, env: held.env, seats: held.seats, stdio, allowedFgosMutations, ...limitOptions }));
  } finally {
    release?.();
  }
}

/** Runs `run` holding the test seats `takeSeats` gives, if any, with their number handed to its children. */
function withSeats(takeSeats, env, run) {
  if (!takeSeats) return run({ env });
  const { count, handDown, release } = takeSeats(env);
  try {
    return run({ env: handDown ? { ...env, [SEATS_ENV]: String(count) } : env, seats: count });
  } finally {
    release();
  }
}

/**
 * Takes the machine-wide full-suite queue after staging the checkout's lock driver, and returns its release. That
 * order is what every queuing door needs: the queue is a kernel lock taken through the in-process door of the native
 * addon, and this process runs from a checkout, whose door loads only through the one staged manifest -- so the
 * checkout's addon and host are staged (one cargo build per run, here, never per selected file) and exported on this
 * process's env before the lock is asked for. Staging outside the queue is safe: it builds into this run's own
 * CARGO_TARGET_DIR (cargo serializes a shared one) and publishes into this checkout's own staging directory by atomic
 * rename, so a run queued in another worktree never executes bytes replaced under it. What stays inside the queue is
 * the heavy work.
 */
function stagedQueue(options, { stage, queue }) {
  stage(options.env);
  return queue(options);
}

/** Stages this checkout's addon and host into `env`, the one thing the queue needs before it can be asked for. */
export const stageLockDriver = (env = process.env) => ensureGitAddon(env, REPO_ROOT);

// A light run only needs a driver for its seats, so a staged one that still matches the checkout serves: no build.
const stageSeatDriver = (env) => ensureStagedOrBuiltGitAddon(env, REPO_ROOT);

/**
 * The full run's gate: the release artifacts and the suite itself are the heavy work and both stay inside the queue.
 */
export function queueAfterStaging(options, {
  stage = stageLockDriver,
  queue = acquireFullSuiteQueue,
  artifacts = () => ensureReleaseArtifacts(process.env, REPO_ROOT),
} = {}) {
  const release = stagedQueue(options, { stage, queue });
  try {
    artifacts();
    return release;
  } catch (err) {
    release();
    throw err;
  }
}

/**
 * Runs only the chosen test files, in the same staged environment as the full run (`runSelectedTests` stages the addon
 * and host through `buildTestEnv`). A chosen run as big as a suite is a suite-sized job: once it names
 * HEAVY_NODE_FILES files it waits in the machine-wide queue, taken after staging exactly as the full run takes it, and
 * marks its child so a nested run never waits on its own parent. A small chosen run never queues. Paths resolve against
 * `cwd`; one that is not an existing file fails the run by name before anything spawns.
 */
export function runChosenTests(paths, {
  cwd = REPO_ROOT,
  artifacts = () => ensureReleaseArtifacts(process.env, REPO_ROOT),
  queue = acquireFullSuiteQueue,
  stage: givenStage,
  stageSeats = givenStage ?? stageSeatDriver,
  env = process.env,
  takeSeats = null,
  // Read only once the named files are known to exist.
  suiteSizedFrom = () => HEAVY_NODE_FILES,
  ...options
} = {}) {
  const files = paths.map((file) => path.resolve(cwd, file));
  const missing = paths.filter((_, i) => !fs.existsSync(files[i]) || !fs.statSync(files[i]).isFile());
  if (missing.length > 0) {
    return { status: 1, files: [], message: `run-tests: no such test file: ${missing.join(', ')}` };
  }
  const run = (runEnv) => withSeats(takeSeats, runEnv, (held) => {
    // A release-tree test stages from the release artifacts, so a chosen run that names one builds them first
    // (the full run does it in `queueAfterStaging`); a run naming only other tests builds nothing.
    if (files.some((file) => usesReleaseArtifacts(file))) artifacts();
    return runSelectedTests(files, { cwd, env: held.env, seats: held.seats, ...options });
  });
  if (!isHeavyRun({ nodeFiles: files.length, suiteSizedFrom: suiteSizedFrom() })) {
    // The seats are locks too, taken through the staged driver.
    // A run inside another takes no seat, so it stages nothing.
    if (takeSeats && !inheritedSeats(env)) stageSeats(env);
    return run(env);
  }
  const release = stagedQueue({ env }, { stage: givenStage ?? stageLockDriver, queue });
  try {
    return run({ ...env, [QUEUE_HELD_ENV]: '1' });
  } finally {
    release();
  }
}

/**
 * The module that defines `releaseOutputDir` and `buildRustDistribution`; reaching it as a dependency alone does not
 * make a file release-tree.
 */
const RELEASE_ARTIFACTS_OWNER = path.join(REPO_ROOT, 'scripts', 'build-rust-distribution.mjs');

/**
 * A release-tree test is a test file that reads `releaseOutputDir` or `buildRustDistribution` (which packages the
 * binaries found there) as code (an import binding or a call; the word inside a string or comment does not count),
 * directly or through a relative module it imports, followed transitively. That read is the one place the set is
 * defined.
 */
function usesReleaseArtifacts(file, seen = new Set()) {
  const resolved = path.resolve(file);
  if (seen.has(resolved) || resolved === RELEASE_ARTIFACTS_OWNER) return false;
  seen.add(resolved);
  let source;
  try { source = fs.readFileSync(resolved, 'utf8'); } catch { return false; }
  const { code, shape } = lexSource(source);
  if (/\b(?:releaseOutputDir|buildRustDistribution)\b/.test(shape)) return true;
  for (const match of code.matchAll(/(?:\bfrom\s*|\bimport\s*\(?\s*)['"](\.{1,2}\/[^'"]+)['"]/g)) {
    const target = path.resolve(path.dirname(resolved), match[1]);
    if (/\.m?js$/.test(target) && usesReleaseArtifacts(target, seen)) return true;
  }
  return false;
}

/**
 * A step before any test starts (staging the addon, the queue, the release artifacts) that throws ends the run with
 * one line naming why and status 1, never a stack and never a green "ran nothing".
 */
export function refusedByName(run) {
  try {
    return run();
  } catch (err) {
    // The throw may follow recorded failures, so it is a guard: no rerun of named files may clear it.
    return { status: 1, guardFailed: true, files: [], message: `run-tests: ERROR: no test was run: ${err.message}\n${UNNAMED_FAILURE_LINE} run-tests threw` };
  }
}

if (isMainModule(import.meta.url)) {
  // `--shard=k/n` is the only accepted spelling; a bare `--shard` (even followed by a value) is refused rather than
  // passed on to node --test.
  const rawArgs = process.argv.slice(2);
  const bareAt = rawArgs.indexOf('--shard');
  const shardArgs = rawArgs.filter((arg) => /^--shard=/.test(arg));
  const argv = rawArgs.filter((arg, i) => !shardArgs.includes(arg) && arg !== '--shard' && !(bareAt >= 0 && i === bareAt + 1));
  let shard = null;
  if (shardArgs.length > 0 || bareAt >= 0) {
    try {
      if (bareAt >= 0) throw new Error(`invalid shard "${rawArgs[bareAt + 1] ?? ''}": expected --shard=k/n with 1 <= k <= n, for example --shard=2/5`);
      if (shardArgs.length > 1) throw new Error('--shard given more than once');
      shard = parseShard(shardArgs[0].slice('--shard='.length));
    } catch (err) {
      console.error(`run-tests: ${err.message}`);
      process.exit(1);
    }
  }
  // A positional that is not a test file would reach `node --test`, which loads it and fails late; refuse it by name now.
  const valueFlags = new Set(['--test-name-pattern', '--test-skip-pattern', '--test-reporter', '--test-reporter-destination', '--test-concurrency', '--test-timeout', '--test-shard']);
  const stray = argv.find((arg, i) => !arg.startsWith('-') && !arg.endsWith(TEST_FILE_SUFFIX) && !valueFlags.has(argv[i - 1]));
  if (stray !== undefined) {
    console.error(`run-tests: ${stray} is not a *.test.mjs file the runner can run (cargo tests run under cargo test, not through --test)`);
    process.exit(1);
  }
  const chosen = argv.filter((arg) => arg.endsWith(TEST_FILE_SUFFIX));
  if (chosen.length > 0 && shard) {
    console.error('run-tests: --shard selects test files itself and cannot be combined with chosen test files');
    process.exit(1);
  }
  if (chosen.length > 0) {
    const suiteSizedFrom = () => configuredTestLimits({ log: () => {} }).suiteSizedFrom;
    const result = refusedByName(() => withRunRoot(() => runChosenTests(chosen, { forwardedArgs: argv.filter((arg) => !chosen.includes(arg)), takeSeats: takeTestSeats, suiteSizedFrom }), { log: (msg) => console.error(msg) }));
    if (result.message) console.error(result.message);
    process.exit(exitStatus(result));
  }
  let weights = {};
  if (shard) {
    const { readSuiteBaseline } = await import('./test-proof-inventory.mjs');
    weights = readSuiteBaseline().fileCpu;
  }
  const { status, guardFailed, message, files, wallSeconds, cpuSeconds, fileCpu, shard: shardRun, allFiles } = refusedByName(() => withRunRoot(() => runTests({
    forwardedArgs: argv,
    shard,
    weights,
    queue: (options) => queueAfterStaging(options),
    takeSeats: takeTestSeats,
  }), { log: (msg) => console.error(msg) }));
  if (message) console.error(message);
  let reportStatus = 0;
  if (files.length > 0) {
    const { recordLastRun, suiteReport } = await import('./test-proof-inventory.mjs');
    // Only a whole run with no runner arguments is this tree's cost; a filtered run would set a false baseline.
    if (typeof cpuSeconds === 'number' && process.argv.length === 2) {
      try { recordLastRun({ wallSeconds, cpuSeconds, fileCpu }); } catch (err) { console.error(`suite: warning: this run's cost not recorded: ${err.message}`); }
    }
    const report = suiteReport({ files, wallSeconds, cpuSeconds, fileCpu, cloneFiles: allFiles, shard: shardRun });
    for (const line of report.lines) console.error(line);
    reportStatus = report.status;
    // The report fails a run on its own: without this line its red would pass for the named tests alone.
    if (reportStatus) console.error(`${UNNAMED_FAILURE_LINE} run-tests suite report`);
  }
  process.exitCode = exitStatus({ status, guardFailed }, reportStatus);
}
