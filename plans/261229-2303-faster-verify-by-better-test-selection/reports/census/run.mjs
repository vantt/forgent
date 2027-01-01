#!/usr/bin/env node
// Side-by-side census: compile once, then run the Rust test set with N tests at once and record every test that
// is not green, with the machine load. nextest (one process per test) is the project's own side-by-side runner.
//
//   node run.mjs --at 8 --rounds 3 [--part 1/2] [--label before] [-- <cargo package filter>]
//
// Writes one line per round to results.jsonl beside this script and keeps each round's log under
// $CARGO_TARGET_DIR/census-logs. A part is a nextest count partition, for a round that would pass 30 minutes.
import { spawnSync } from 'node:child_process';
import { appendFileSync, mkdirSync, openSync, readFileSync, closeSync } from 'node:fs';
import { loadavg, availableParallelism } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../../../..');
const argv = process.argv.slice(2);
const split = argv.indexOf('--');
const filter = split < 0 ? ['--workspace'] : argv.slice(split + 1);
const own = split < 0 ? argv : argv.slice(0, split);
const option = (name, fallback) => {
  const i = own.indexOf(`--${name}`);
  return i < 0 ? fallback : own[i + 1];
};
const at = Number(option('at', 8));
const rounds = Number(option('rounds', 1));
const part = option('part', null);
const label = option('label', 'census');

const buildDir = process.env.CARGO_TARGET_DIR;
if (!buildDir) throw new Error('set CARGO_TARGET_DIR: a build directory of this census alone');
const logs = join(buildDir, 'census-logs');
mkdirSync(logs, { recursive: true });

// A test must not reach the session, the panes or the store of the agent that runs the census.
const env = Object.fromEntries(
  Object.entries(process.env).filter(([k]) => !/^(HERDR|CLAUDE|FGOS|TMUX)/.test(k)),
);

const cargo = (args, log) => {
  const fd = openSync(log, 'w');
  try {
    return spawnSync('cargo', args, { cwd: root, env, stdio: ['ignore', fd, fd] }).status;
  } finally {
    closeSync(fd);
  }
};

const compileLog = join(logs, `${label}-compile.log`);
if (cargo(['nextest', 'run', '--no-run', ...filter], compileLog) !== 0) {
  throw new Error(`compile failed, see ${compileLog}`);
}

for (let round = 1; round <= rounds; round += 1) {
  const log = join(logs, `${label}-at${at}${part ? `-part${part.replace('/', 'of')}` : ''}-round${round}.log`);
  const started = new Date();
  const loadStart = loadavg()[0];
  const status = cargo(
    [
      'nextest', 'run', '--no-fail-fast', `--test-threads=${at}`,
      '--failure-output=final', '--status-level=leak', '--final-status-level=flaky', '--color=never',
      ...(part ? [`--partition=count:${part}`] : []),
      ...filter,
    ],
    log,
  );
  const text = readFileSync(log, 'utf8');
  const marked = (kinds) => [
    ...new Set(
      [...text.matchAll(new RegExp(`^\\s+(?:${kinds}) \\[[^\\]]*\\]\\s+(?:\\([^)]*\\)\\s+)?(.+)$`, 'gm'))]
        .map((m) => m[1].trim()),
    ),
  ];
  const record = {
    label,
    at,
    part,
    round,
    startedAt: started.toISOString(),
    seconds: Math.round((Date.now() - started.getTime()) / 1000),
    cpus: availableParallelism(),
    load1m: { start: Number(loadStart.toFixed(1)), end: Number(loadavg()[0].toFixed(1)) },
    status,
    summary: text.match(/^\s*Summary \[.*$/m)?.[0].trim() ?? null,
    red: marked('FAIL|TIMEOUT|SIGSEGV|SIGABRT|SIGKILL|SIGTERM|ABORT|FAIL \\+ LEAK'),
    leaky: marked('LEAK'),
    log,
  };
  appendFileSync(join(here, 'results.jsonl'), `${JSON.stringify(record)}\n`);
  console.log(JSON.stringify({ ...record, leaky: record.leaky.length }));
}
