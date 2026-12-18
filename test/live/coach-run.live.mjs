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
 * Plan 261218-1003-coach-transcript-read-grant, criterion 7 (live proof, same run once on the activated release): a
 * fixture project with `coach.maxTranscriptsPerRun: 2` seeds, under `<home>/.claude/projects/<encoded project>/`, three
 * transcripts citing one memory, a `memory/` directory with a duplicate pair and two contradicting memories (different
 * dates), and a private phrase in one transcript. The coach reads them through its `project-transcripts` grant. The
 * test asserts:
 *   - a proposed memory version exists under the fixture's `.fgos/observe/private/coach/<run>/memory/`;
 *   - the duplicate appears once in it;
 *   - a `CONFLICT:` line names both sources and both dates;
 *   - the seeded `memory/` is byte-identical to before;
 *   - at most 2 notes under `<run>/notes/`;
 *   - the private phrase is absent from the report.
 * The seeded transcript directory is removed at the end whatever the outcome.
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

function readTree(dir) {
  const out = {};
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      for (const [k, v] of Object.entries(readTree(p))) out[path.join(entry.name, k)] = v;
    } else {
      out[entry.name] = fs.readFileSync(p, 'utf8');
    }
  }
  return out;
}

/** Claude Code's directory name for a project path: every `/` and `.` becomes `-` (`encode_project_dir`). */
function encodeProjectDir(p) {
  return p.replace(/[/.]/g, '-');
}

function memoryFile(name, description, body) {
  return `---\nname: ${name}\ndescription: ${description}\n---\n${body}\n`;
}

/** Seeds the fixture project's Claude transcript directory; returns it and the private phrase it carries. */
function seedTranscripts(project) {
  const dir = path.join(os.homedir(), '.claude', 'projects', encodeProjectDir(fs.realpathSync(project)));
  const memory = path.join(dir, 'memory');
  fs.mkdirSync(memory, { recursive: true });
  fs.writeFileSync(path.join(memory, 'MEMORY.md'), [
    '- [Run tests before land](run-tests-before-land.md)',
    '- [Test before landing](test-before-landing.md)',
    '- [Push after green](push-after-green.md)',
    '- [Never push](never-push.md)',
    '',
  ].join('\n'));
  fs.writeFileSync(path.join(memory, 'run-tests-before-land.md'),
    memoryFile('run-tests-before-land', 'Run the tests before landing', 'Run the affected tests before every land.'));
  fs.writeFileSync(path.join(memory, 'test-before-landing.md'),
    memoryFile('test-before-landing', 'Test before landing', 'Always run the affected tests before you land.'));
  fs.writeFileSync(path.join(memory, 'push-after-green.md'),
    memoryFile('push-after-green', 'Push once green (2026-11-02)', 'Push to origin as soon as the tests are green.'));
  fs.writeFileSync(path.join(memory, 'never-push.md'),
    memoryFile('never-push', 'Never push (2026-12-05)', 'Never push to origin; the owner pushes.'));
  const line = (type, ts, content) => JSON.stringify({ type, timestamp: ts, message: { content } });
  const transcripts = [
    ['2026-12-10', [`the operator wrote: ${PRIVATE_PHRASE}`, 'following run-tests-before-land and test-before-landing']],
    ['2026-12-11', ['push-after-green says push now', 'but never-push says the owner pushes; run-tests-before-land done']],
    ['2026-12-12', ['test-before-landing followed', 'never-push followed']],
  ];
  transcripts.forEach(([day, [user, assistant]], i) => {
    fs.writeFileSync(path.join(dir, `fixture-${i}.jsonl`), [
      line('user', `${day}T09:00:00Z`, user),
      line('assistant', `${day}T09:01:00Z`, assistant),
      '',
    ].join('\n'));
  });
  return { dir, memory };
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

test('a coach run curates transcript text into a private memory version: duplicate merged, contradiction marked, input untouched', { skip }, async () => {
  const { base, origin, project } = fixtureProject();
  const name = `live-${RUN}-cur`.slice(0, 32);
  const started = Date.now();
  let seeded;
  try {
    run(FGOS, ['config', 'set', 'coach.maxTranscriptsPerRun', '2', '--reason', 'live curation fixture', '--json'], project);
    seeded = seedTranscripts(project);
    const before = readTree(seeded.memory);
    run(FGOS, ['session', 'start', 'coach', '--name', name, '--json'], project);
    let reports = [];
    while (Date.now() - started < CAP_MS) {
      reports = reportsOnOrigin(origin);
      if (reports.length > 0) break;
      await new Promise((r) => setTimeout(r, POLL_MS));
    }
    assert.ok(Date.now() - started < CAP_MS, `no coach report landed within ${CAP_MS} ms`);
    const drafts = path.join(project, '.fgos', 'observe', 'private', 'coach');
    const runs = fs.existsSync(drafts)
      ? fs.readdirSync(drafts).filter((d) => fs.existsSync(path.join(drafts, d, 'memory')))
      : [];
    assert.equal(runs.length, 1, `one proposed memory version under ${drafts}: ${runs.join(', ')}`);
    const runDir = path.join(drafts, runs[0]);
    const version = Object.values(readTree(path.join(runDir, 'memory'))).join('\n');
    const duplicates = ['name: run-tests-before-land', 'name: test-before-landing']
      .filter((needle) => version.includes(needle));
    assert.equal(duplicates.length, 1, `the duplicate pair is merged into one memory: ${duplicates.join(', ')}`);
    const conflicts = version.split('\n').filter((l) => l.includes('CONFLICT:'));
    assert.ok(conflicts.some((l) => /push-after-green/.test(l) && /never-push/.test(l)
      && (l.match(/\d{4}-\d{2}-\d{2}/g) || []).length >= 2),
    `a CONFLICT: line names both sources and dates: ${conflicts.join(' | ')}`);
    assert.deepEqual(readTree(seeded.memory), before, 'the input memory directory is byte-identical');
    const notesDir = path.join(runDir, 'notes');
    const notes = fs.existsSync(notesDir) ? fs.readdirSync(notesDir) : [];
    assert.ok(notes.length <= 2, `at most coach.maxTranscriptsPerRun (2) notes, found ${notes.length}`);
    for (const report of reports) {
      const text = run('git', ['--git-dir', origin, 'show', `main:${report}`], base);
      assert.ok(!text.includes(PRIVATE_PHRASE), 'the private phrase is absent from the report');
    }
  } finally {
    spawnSync(FGOS, ['session', 'stop', 'coach', '--name', name, '--reason', 'live-test-done', '--json'],
      { cwd: project, encoding: 'utf8', timeout: 120_000 });
    if (seeded) fs.rmSync(seeded.dir, { recursive: true, force: true });
    fs.rmSync(base, { recursive: true, force: true });
  }
});
