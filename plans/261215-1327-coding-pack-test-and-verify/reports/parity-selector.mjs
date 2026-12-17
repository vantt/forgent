#!/usr/bin/env node
// Parity harness: does `fgos-coding test plan` choose what `node scripts/test-affected.mjs plan` chooses on this
// repository? Scratch harness of plan 261215-1327 (phase 1 writes it, phase 10 runs it), never a maintained tool.
//
// It clones the branch point into a scratch directory under $TMPDIR (its own main checkout, so both selectors read
// that clone's config and map), puts `verify.tests` in its `.fgos/config.yaml` in one local commit, copies the live
// dependency map into its `.fgos/runtime/`, then per case replays the case's path operations as one throwaway commit
// (hooks off, never pushed), runs both selectors against HEAD~1, compares, and resets. The clone is removed at the end.
//
//   node parity-selector.mjs --rust-bin <fgos-coding> --config <tests.json> --cases <file> --out <md> [--map <json>]
//   node parity-selector.mjs --self-check --cases <file>        (Node on both sides: proves the harness)
//
// Ops: M append a newline, A create (M when present), D delete, E:<path>:<line> append a line. An M/D of a path
// absent at the branch point is skipped and listed; a commit case left with no op is `skipped` and the next older
// qualifying commit replaces it, so the report keeps its 40 commit cases.

import { execFileSync, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const HERE = path.dirname(new URL(import.meta.url).pathname);
const REPO = execFileSync('git', ['-C', HERE, 'rev-parse', '--show-toplevel'], { encoding: 'utf8' }).trim();
const BRANCH_POINT = '6ee377a190';
const CODE_PATH = /^(src|bin|scripts|apps|packages|components|domains|test)\/|^Cargo\./;
const LIVE_MAP = '/home/vantt/projects/forgent/.fgos/runtime/test-deps.json';
const FIELDS = ['full', 'selected', 'run', 'deferred', 'unmapped', 'untouched', 'crates.artifacts', 'crates.tests'];

function parseArgv(argv) {
  const out = { selfCheck: false, rustBin: null, config: null, cases: null, out: null, map: LIVE_MAP };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--self-check') out.selfCheck = true;
    else if (a === '--rust-bin') out.rustBin = argv[++i];
    else if (a === '--config') out.config = argv[++i];
    else if (a === '--cases') out.cases = argv[++i];
    else if (a === '--out') out.out = argv[++i];
    else if (a === '--map') out.map = argv[++i];
    else throw new Error(`unknown argument ${a}`);
  }
  if (!out.cases) throw new Error('--cases is required');
  if (!out.selfCheck && (!out.rustBin || !out.config)) throw new Error('--rust-bin and --config are required without --self-check');
  return out;
}

const git = (cwd, args, opts = {}) => execFileSync('git', ['-C', cwd, ...args], { encoding: 'utf8', maxBuffer: 1 << 28, ...opts });

/** The clone this harness made: refuses any other directory before a destructive step. */
function assertScratch(S) {
  if (!S.startsWith(path.join(os.tmpdir(), 'fgos-work', 'parity-')) || !fs.existsSync(path.join(S, '.git', 'parity-scratch'))) {
    throw new Error(`refusing to touch ${S}: not this harness's scratch clone`);
  }
  if (git(S, ['rev-parse', '--show-toplevel']).trim() !== S) throw new Error(`${S} is not a checkout root`);
}

function makeScratch(config, mapFile) {
  const parent = path.join(os.tmpdir(), 'fgos-work');
  fs.mkdirSync(parent, { recursive: true });
  const S = fs.realpathSync(fs.mkdtempSync(path.join(parent, 'parity-')));
  fs.rmdirSync(S);
  execFileSync('git', ['clone', '-q', '--shared', '--no-checkout', REPO, S]);
  fs.writeFileSync(path.join(S, '.git', 'parity-scratch'), '');
  git(S, ['checkout', '-q', '--detach', BRANCH_POINT]);
  if (fs.existsSync(path.join(REPO, 'node_modules'))) fs.symlinkSync(path.join(REPO, 'node_modules'), path.join(S, 'node_modules'));
  if (config) {
    const file = path.join(S, '.fgos', 'config.yaml');
    const lines = fs.readFileSync(file, 'utf8').split('\n');
    const at = lines.indexOf('verify:');
    if (at === -1) throw new Error('.fgos/config.yaml has no verify: section');
    lines.splice(at + 1, 0, `  tests: ${JSON.stringify(JSON.parse(fs.readFileSync(config, 'utf8')))}`);
    fs.writeFileSync(file, lines.join('\n'));
    commit(S, 'parity: verify.tests');
  }
  const runtime = path.join(S, '.fgos', 'runtime');
  fs.mkdirSync(runtime, { recursive: true });
  fs.copyFileSync(mapFile, path.join(runtime, 'test-deps.json'));
  stageNodeAddon(S);
  return S;
}

function commit(S, message) {
  git(S, ['add', '-A']);
  git(S, ['-c', 'core.hooksPath=/dev/null', '-c', 'user.name=parity', '-c', 'user.email=parity@example.invalid', '-c', 'commit.gpgsign=false',
    'commit', '--no-verify', '-q', '--allow-empty', '-m', message]);
}

/** The ops of a commit (renames as D+A), against its first parent. */
function commitOps(sha) {
  const out = git(REPO, ['diff-tree', '--no-commit-id', '-r', '--no-renames', '-m', '--first-parent', '--name-status', sha]);
  return out.split('\n').filter(Boolean).map((line) => {
    const [status, p] = line.split('\t');
    return { op: status[0] === 'A' ? 'A' : status[0] === 'D' ? 'D' : 'M', path: p };
  });
}

function probeOps(spec) {
  return spec.split(',').map((one) => {
    const [op, ...rest] = one.split(':');
    if (op === 'E') { const [p, ...line] = rest; return { op, path: p, line: line.join(':') }; }
    return { op, path: rest.join(':') };
  });
}

/** Applies ops in S; answers the applied and the skipped. Paths under `.fgos/` are never touched (config, map). */
function apply(S, ops) {
  const applied = []; const skipped = [];
  for (const o of ops) {
    const file = path.join(S, o.path);
    const present = fs.existsSync(file) && fs.lstatSync(file).isFile();
    if (o.path.startsWith('.fgos/') || o.path === 'node_modules' || o.path.startsWith('node_modules/')) { skipped.push(o); continue; }
    if (o.op === 'A') {
      if (present) fs.appendFileSync(file, '\n');
      else { fs.mkdirSync(path.dirname(file), { recursive: true }); fs.writeFileSync(file, 'parity probe\n'); }
    } else if (o.op === 'M' || o.op === 'E') {
      if (!present) { skipped.push(o); continue; }
      fs.appendFileSync(file, o.op === 'E' ? `${o.line}\n` : '\n');
    } else if (o.op === 'D') {
      if (!present) { skipped.push(o); continue; }
      fs.rmSync(file);
    }
    applied.push(o);
  }
  return { applied, skipped };
}

/** A cargo output folder of the scratch clone's own, so its build never overwrites this checkout's artifacts. */
const NODE_CARGO_DIR = path.join(os.homedir(), '.cache', 'forgent-cargo-parity');
let nodeHostEnv = {};

/**
 * The Node selector reads git through the native addon, which it stages from the clone's sources keyed by their
 * digest: every case changes the digest, so it would build and stage one per case. Stage it once at the branch
 * point and hand every Node run that staged manifest, which a process reuses as it is.
 */
function stageNodeAddon(S) {
  const script = `import(${JSON.stringify(path.join(S, 'scripts/lib/git-addon-stage.mjs'))}).then((m) => {
    const env = { ...process.env };
    m.ensureStagedOrBuiltGitAddon(env, ${JSON.stringify(S)});
    console.log(JSON.stringify({ FGOS_HOST_BIN: env.FGOS_HOST_BIN, FGOS_ACTIVE_RELEASE_PATH: env.FGOS_ACTIVE_RELEASE_PATH, FGOS_ACTIVE_MANIFEST_PATH: env.FGOS_ACTIVE_MANIFEST_PATH }));
  });`;
  const out = execFileSync('node', ['--input-type=module', '-e', script], { cwd: S, encoding: 'utf8', env: env({ CARGO_TARGET_DIR: NODE_CARGO_DIR }), stdio: ['ignore', 'pipe', 'inherit'], maxBuffer: 1 << 28 });
  nodeHostEnv = JSON.parse(out.trim().split('\n').pop());
}

function env(extra = {}) {
  const e = { ...process.env };
  delete e.FGOS_RELEASE_BASE;
  delete e.FGOS_HOST_BIN;
  delete e.FGOS_ACTIVE_RELEASE_PATH;
  delete e.FGOS_ACTIVE_MANIFEST_PATH;
  return { ...e, ...extra };
}

function nodePlan(S) {
  const r = spawnSync('node', ['scripts/test-affected.mjs', 'plan', '--base', 'HEAD~1', '--json'], { cwd: S, env: env({ ...nodeHostEnv, CARGO_TARGET_DIR: NODE_CARGO_DIR }), encoding: 'utf8', maxBuffer: 1 << 28 });
  if (r.status !== 0) throw new Error(`node selector exited ${r.status}: ${r.stderr}`);
  return JSON.parse(r.stdout);
}

function rustPlan(S, bin) {
  const r = spawnSync(bin, ['test', 'plan', '--base', 'HEAD~1', '--json', '--dir', S], { cwd: S, env: env(), encoding: 'utf8', maxBuffer: 1 << 28 });
  if (r.status !== 0) throw new Error(`rust selector exited ${r.status}: ${r.stderr}`);
  return JSON.parse(r.stdout).data;
}

const pick = (o, f) => f.split('.').reduce((v, k) => (v == null ? v : v[k]), o);
const whyOf = (s) => (s == null ? s : String(s).split('(')[0]);

/** The differing fields of two plans, by the plan's definition of equal. */
function differences(a, b) {
  const diff = [];
  for (const f of FIELDS) if (JSON.stringify(pick(a, f) ?? null) !== JSON.stringify(pick(b, f) ?? null)) diff.push(f);
  for (const f of ['why', 'rustWhy']) if (whyOf(a[f]) !== whyOf(b[f])) diff.push(f);
  const tests = new Set([...Object.keys(a.reasons ?? {}), ...Object.keys(b.reasons ?? {})]);
  for (const t of tests) if ((a.reasons ?? {})[t] !== (b.reasons ?? {})[t]) { diff.push(`reasons[${t}]`); }
  return diff;
}

/**
 * Intended: the case touches a path under a top-level directory that holds no crate (`components/`) or a non-Rust
 * file under a crate's package root (`domains/coding/`), and every difference is the Rust reach or a test selected
 * only through a `rust:` dependency.
 */
function intended(ops, a, b, diff) {
  const trigger = ops.some((o) => o.path.startsWith('components/') || (o.path.startsWith('domains/coding/') && !/\.rs$|(^|\/)Cargo\.(toml|lock)$/.test(o.path)));
  if (!trigger) return false;
  const reach = new Set(['crates.artifacts', 'crates.tests', 'rustWhy', 'selected', 'run', 'deferred', 'untouched', 'full']);
  return diff.every((f) => {
    if (reach.has(f)) return true;
    const m = /^reasons\[(.*)\]$/.exec(f);
    if (!m) return false;
    return [a.reasons?.[m[1]], b.reasons?.[m[1]]].some((r) => r && /rust:/.test(r)) && !(a.reasons?.[m[1]] && b.reasons?.[m[1]]);
  });
}

function mapStamp(S) {
  const m = JSON.parse(fs.readFileSync(path.join(S, '.fgos', 'runtime', 'test-deps.json'), 'utf8'));
  return `${m.sha}|${m.updatedAt ?? m.generatedAt}`;
}

/** Older qualifying commits after the last listed one, for replacing skipped cases. */
function* spareCommits(listed) {
  const last = listed[listed.length - 1];
  const all = git(REPO, ['rev-list', '--first-parent', BRANCH_POINT]).split('\n').filter(Boolean);
  for (const sha of all.slice(all.indexOf(last) + 1)) {
    const paths = git(REPO, ['diff-tree', '--no-commit-id', '-r', '-m', '--first-parent', '--name-only', sha]).split('\n');
    if (paths.some((p) => CODE_PATH.test(p))) yield sha;
  }
}

function runCase(S, label, ops, second) {
  const { applied, skipped } = apply(S, ops);
  if (applied.length === 0) { git(S, ['checkout', '-q', '--', '.']); return { label, status: 'skipped', skipped }; }
  commit(S, `parity: ${label}`);
  try {
    for (let attempt = 0; attempt < 3; attempt++) {
      const before = mapStamp(S);
      const a = nodePlan(S);
      const b = second(S);
      if (mapStamp(S) !== before) continue;
      const diff = differences(a, b);
      const status = diff.length === 0 ? 'equal' : intended(applied, a, b, diff) ? 'intended' : 'diff';
      return { label, status, diff, skipped, applied: applied.length, node: a, rust: b };
    }
    return { label, status: 'diff', diff: ['map changed during the case three times'], skipped };
  } finally {
    assertScratch(S);
    git(S, ['reset', '-q', '--hard', 'HEAD~1']);
  }
}

function main() {
  const args = parseArgv(process.argv.slice(2));
  const lines = fs.readFileSync(args.cases, 'utf8').split('\n').filter(Boolean);
  const second = args.selfCheck ? nodePlan : (S) => rustPlan(S, path.resolve(args.rustBin));
  const S = makeScratch(args.selfCheck ? null : args.config, args.map);
  const rows = [];
  try {
    const listed = lines.filter((l) => l.startsWith('commit ')).map((l) => l.slice('commit '.length));
    const spares = spareCommits(listed);
    for (const line of lines) {
      let row;
      if (line.startsWith('commit ')) {
        let sha = line.slice('commit '.length);
        row = runCase(S, `commit ${sha.slice(0, 10)}`, commitOps(sha), second);
        while (row.status === 'skipped') {
          rows.push(row);
          const next = spares.next();
          if (next.done) break;
          sha = next.value;
          row = runCase(S, `commit ${sha.slice(0, 10)} (replaces a skipped case)`, commitOps(sha), second);
        }
        if (row.status !== 'skipped') rows.push(row);
      } else if (line.startsWith('probe ')) {
        rows.push(runCase(S, line, probeOps(line.slice('probe '.length)), second));
      } else throw new Error(`unknown case line: ${line}`);
      const r = rows[rows.length - 1];
      console.log(`${r.status.padEnd(8)} ${r.label}${r.diff?.length ? `  first difference: ${r.diff[0]}` : ''}`);
    }
  } finally {
    assertScratch(S);
    fs.rmSync(S, { recursive: true, force: true });
  }
  const counted = rows.filter((r) => r.status !== 'skipped');
  const bad = counted.filter((r) => r.status === 'diff');
  if (args.out) fs.writeFileSync(args.out, report(rows, args));
  console.log(`${counted.length} cases: ${counted.filter((r) => r.status === 'equal').length} equal, ${counted.filter((r) => r.status === 'intended').length} intended, ${bad.length} different; ${rows.length - counted.length} skipped`);
  process.exit(bad.length === 0 ? 0 : 1);
}

function report(rows, args) {
  const out = [
    '# Selector parity: Node `test-affected.mjs plan` against `fgos-coding test plan`',
    '',
    `Branch point \`${BRANCH_POINT}\`; map \`${args.map}\`; config \`${args.config}\`; harness \`reports/parity-selector.mjs\`.`,
    'Equal means the fields full, selected, run, deferred, unmapped, untouched, crates.artifacts, crates.tests and every',
    'reason string identical, and why/rustWhy identical up to the first `(`.',
    '',
    '| Case | Status | Paths applied | Node selected | Rust selected | Differences |',
    '|---|---|---|---|---|---|',
  ];
  for (const r of rows) {
    out.push(`| ${r.label} | ${r.status} | ${r.applied ?? 0}${r.skipped?.length ? ` (${r.skipped.length} skipped)` : ''} | ${r.node ? (r.node.full ? 'full' : r.node.selected.length) : ''} | ${r.rust ? (r.rust.full ? 'full' : r.rust.selected.length) : ''} | ${(r.diff ?? []).slice(0, 6).join(', ')} |`);
  }
  for (const r of rows.filter((x) => x.status === 'intended')) {
    out.push('', `## ${r.label} (intended)`, '', `Node rustWhy: ${r.node.rustWhy}; Rust rustWhy: ${r.rust.rustWhy}.`,
      `Node crates: ${JSON.stringify(r.node.crates)}; Rust crates: ${JSON.stringify(r.rust.crates)}.`);
  }
  return `${out.join('\n')}\n`;
}

main();
