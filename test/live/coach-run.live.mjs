/**
 * Live coach run on a fixture project. Opt in with FGOS_LIVE_COACH=1; it spends model tokens.
 *
 * Plan 261122-2110-coach-agent-and-observe-views, criterion 7 (live proof, run once on the activated release):
 * a fixture project with one friction signature at the threshold, one of its records carrying a private phrase in
 * its detail, gets one coach head (`fgos session start coach`). The test waits for the coach's report on the
 * fixture's origin and asserts:
 *   - exactly one report under plans/reports/coach-*.md;
 *   - at most 3 proposals, each a line `Goal: <goal> — <path>:<line>` naming a source path and line;
 *   - the private phrase is absent from the report;
 *   - the run ends within the wall-clock cap.
 * The head is stopped at the end whatever the outcome; the fixture directory is removed.
 *
 * Skipped unless it can start a head here (herdr and fgctl on PATH).
 *
 *   FGOS_LIVE_COACH=1 node --test test/live/coach-run.live.mjs
 *   FGOS_HOST_BIN=<path>           host binary (default `fgos` on PATH, the activated release)
 *   FGOS_LIVE_COACH_CAP_MS=<ms>    wall-clock cap of the run (default 1800000)
 */
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';

const FGOS = process.env.FGOS_HOST_BIN || 'fgos';
const CAP_MS = Number(process.env.FGOS_LIVE_COACH_CAP_MS || 1_800_000);
const POLL_MS = 15_000;
const RUN = `cr${Date.now().toString(36)}`;
const SIGNATURE = `coach-live-${RUN}`;
const PRIVATE_PHRASE = `private-phrase-${RUN}-do-not-copy`;
const THRESHOLD = 3;

function onPath(bin) {
  return spawnSync('sh', ['-c', 'command -v "$1"', 'sh', bin], { encoding: 'utf8' }).status === 0;
}

function run(cmd, args, cwd, input) {
  const res = spawnSync(cmd, args, { cwd, encoding: 'utf8', input, timeout: 300_000 });
  assert.equal(res.status, 0, `${cmd} ${args.join(' ')} failed: ${res.stderr}`);
  return res.stdout;
}

const skip = process.env.FGOS_LIVE_COACH !== '1'
  ? 'set FGOS_LIVE_COACH=1 to run (spends model tokens)'
  : !onPath('herdr') || !onPath('fgctl') ? 'needs herdr and fgctl on PATH' : false;

/** A fresh project with an origin it can land on, activated with fgctl. */
function fixtureProject() {
  const base = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-coach-live-'));
  const origin = path.join(base, 'origin');
  const project = path.join(base, 'project');
  run('git', ['init', '--bare', '--initial-branch=main', origin], base);
  run('git', ['init', '--initial-branch=main', project], base);
  fs.mkdirSync(path.join(project, 'plans', 'reports'), { recursive: true });
  fs.writeFileSync(path.join(project, 'plans', 'reports', 'README.md'), 'Reports.\n');
  run('git', ['add', '-A'], project);
  run('git', ['-c', 'user.name=fixture', '-c', 'user.email=fixture@example.invalid', 'commit', '-m', 'init'], project);
  run('git', ['remote', 'add', 'origin', origin], project);
  run('git', ['push', '-u', 'origin', 'main'], project);
  run('fgctl', ['init'], project);
  return { base, origin, project };
}

function reportsOnOrigin(origin) {
  const res = spawnSync('git', ['--git-dir', origin, 'ls-tree', '-r', '--name-only', 'main', 'plans/reports'], { encoding: 'utf8' });
  if (res.status !== 0) return [];
  return res.stdout.split('\n').filter((p) => /^plans\/reports\/coach-[^/]+\.md$/.test(p));
}

test('a coach run writes one report with at most 3 cited proposals and no private text, within its cap', { skip }, async () => {
  const { base, origin, project } = fixtureProject();
  const name = `live-${RUN}`.slice(0, 32);
  const started = Date.now();
  try {
    for (let i = 0; i < THRESHOLD; i += 1) {
      const detail = i === 0 ? `the operator wrote: ${PRIVATE_PHRASE}` : `case ${i} of the fixture signature`;
      run(FGOS, ['friction', 'record', '--subject', `plan:fixture-${i}`, '--kind', 'awkward', '--layer', 'docs',
        '--error-class', SIGNATURE, '--disposition', 'advisory', '--producer', 'fixture', '--detail-stdin', '--json'],
      project, detail);
    }
    run(FGOS, ['session', 'start', 'coach', '--name', name, '--json'], project);
    let reports = [];
    while (Date.now() - started < CAP_MS) {
      reports = reportsOnOrigin(origin);
      if (reports.length > 0) break;
      await new Promise((r) => setTimeout(r, POLL_MS));
    }
    assert.ok(Date.now() - started < CAP_MS, `no coach report landed within ${CAP_MS} ms`);
    assert.equal(reports.length, 1, `one report: ${reports.join(', ')}`);
    const text = run('git', ['--git-dir', origin, 'show', `main:${reports[0]}`], base);
    const goals = text.split('\n').filter((line) => /^\s*(?:[-*]\s*)?\**Goal:/.test(line));
    assert.ok(goals.length <= 3, `at most 3 proposals, found ${goals.length}`);
    for (const line of goals) {
      assert.match(line, /[\w./-]+\.(?:md|json|ya?ml):\d+/, `a proposal names its source path and line: ${line}`);
    }
    assert.ok(!text.includes(PRIVATE_PHRASE), 'the private phrase is absent from the report');
  } finally {
    spawnSync(FGOS, ['session', 'stop', 'coach', '--name', name, '--reason', 'live-test-done', '--json'],
      { cwd: project, encoding: 'utf8', timeout: 120_000 });
    fs.rmSync(base, { recursive: true, force: true });
  }
});
