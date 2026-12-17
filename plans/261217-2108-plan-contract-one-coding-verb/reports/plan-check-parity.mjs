#!/usr/bin/env node
// plan-check-parity.mjs -- runs the Node plan check (scripts/plan-contract-check.mjs) and the pack verb
// (`fgos-coding plan check`) over every plan under plans/ (--all) and over the shared fixtures (each plan alone),
// then compares, per plan, the verdict and the number of errors. Both ask the same host (the activated release, or
// FGOS_HOST_BIN) for the referee, questions and Identity.
//
//   node plans/261217-2108-plan-contract-one-coding-verb/reports/plan-check-parity.mjs <fgos-coding binary>
//
// Run from the checkout root. Prints one line per plan whose verdict or error count differs, then the totals.
import { spawnSync } from 'node:child_process';
import path from 'node:path';

const pack = process.argv[2];
if (!pack) {
  console.error('usage: plan-check-parity.mjs <fgos-coding binary>');
  process.exit(2);
}
const root = process.cwd();

/** Error counts per plan from the Node check's text: one `ERROR <dir>: ...` line per error. */
function nodeCounts(args) {
  const ran = spawnSync(process.execPath, ['scripts/plan-contract-check.mjs', ...args], { cwd: root, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
  const counts = new Map();
  for (const line of ran.stdout.split('\n')) {
    const m = /^ERROR ([^:\s]+): /.exec(line);
    // `ERROR plans: ...` with no plan name is a finding of the whole run.
    const name = m && (m[1] === 'plans' ? '(run)' : m[1]);
    if (name) counts.set(name, (counts.get(name) ?? 0) + 1);
    else if (/^ok /.test(line)) counts.set(line.slice(3).trim(), counts.get(line.slice(3).trim()) ?? 0);
  }
  return { counts, exit: ran.status };
}

/** Error counts per plan from the verb's JSON answer. */
function packCounts(args) {
  const ran = spawnSync(pack, ['plan', 'check', ...args, '--json', '--dir', root], { cwd: root, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
  const data = JSON.parse(ran.stdout).data;
  const counts = new Map(data.plans.map((p) => [p.dir, p.errors.length]));
  if (data.errors.length) counts.set('(run)', data.errors.length);
  return { counts, exit: ran.status };
}

function compare(label, node, rust) {
  const names = [...new Set([...node.counts.keys(), ...rust.counts.keys()])].sort();
  const diffs = [];
  for (const name of names) {
    const n = node.counts.get(name) ?? 0;
    const r = rust.counts.get(name) ?? 0;
    if ((n > 0) !== (r > 0) || n !== r) diffs.push(`${label} ${name}: node ${n} error(s), verb ${r} error(s)`);
  }
  return { names: names.length, diffs, exits: [node.exit, rust.exit] };
}

const results = [];
results.push(compare('plans/', nodeCounts(['--all']), packCounts(['--all'])));
const fixtures = [
  ...['after-finished', 'cycle-a', 'cycle-b', 'dangling', 'finished', 'overlap-one', 'overlap-two']
    .map((d) => path.join('packages/supervision/rust/tests/fixtures/portfolio/plans', d)),
  'test/scripts/fixtures/fast-lane-plan',
  'domains/coding/rust/tests/fixtures/plan/fast-lane-plan',
];
for (const dir of fixtures) {
  const node = nodeCounts(['--plan', dir]);
  const rust = packCounts([dir]);
  // The fixture dir names repeat across the two fast-lane copies; key them by path.
  const key = (m) => new Map([...m].map(([, v]) => [dir, v]));
  results.push(compare('fixture', { counts: key(node.counts), exit: node.exit }, { counts: key(rust.counts), exit: rust.exit }));
}
let plans = 0;
for (const r of results) {
  plans += r.names;
  for (const d of r.diffs) console.log(d);
}
const differing = results.reduce((n, r) => n + r.diffs.length, 0);
console.log(`plans compared ${plans}: differing ${differing}; --all exits node ${results[0].exits[0]}, verb ${results[0].exits[1]}`);
