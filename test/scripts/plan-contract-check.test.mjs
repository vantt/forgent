import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  AUTHORITY,
  AUTHORITY_MAP_REQUIRED_FROM,
  BACKLOG_SOURCE_REQUIRED_FROM,
  FAST_LANE,
  FOOTPRINT_REQUIRED_FROM,
  IDENTITY,
  KEEP_OPEN_REQUIRED_FROM,
  HOST_REFEREE,
  VERIFY_CONFIG,
  LANES,
  QUESTIONS,
  REFEREE,
  answeredStatesOf,
  blockingErrorsOf,
  overlapWarningsOf,
  shownStateOf,
  questionRowsOf,
  STATUSES,
  UNATTENDED_RUN_REQUIRED_FROM,
  checkAll,
  checkPlanDir,
  main,
  resolveLegacyStatus,
} from '../../scripts/plan-contract-check.mjs';

const SCRIPT = fileURLToPath(new URL('../../scripts/plan-contract-check.mjs', import.meta.url));
const SHA = 'a'.repeat(40);

// The model comes from the host (`fgos coding authority model --json`); these cases answer for it. Unless a case says
// otherwise the project has no model, so the Authority-map rule is skipped and the cases below it test their own rules.
AUTHORITY.read = () => ({ authority: 'inactive' });

// Footprint, order and cycle judgement comes from the host referee (`fgos resource-check`); its rules are owned by the
// referee's own tests (packages/supervision/rust/tests/portfolio_verdict.rs, apps/fgos/src/wiring/resource_check.rs).
// These cases answer for it, and unless one says otherwise the referee accepts and sees no overlap.
const ACCEPT = { verdict: 'accept', findings: [], collisions: [] };
const finding = (code, nodes, evidence = 'e', cls = 'blocking') => ({ code, class: cls, check: 'x', nodes, evidence });
const reject = (...findings) => ({ verdict: 'reject', findings, collisions: [] });
REFEREE.plan = () => ACCEPT;
REFEREE.portfolio = () => ACCEPT;

const SECTIONS = '## Outcome\nx\n## Acceptance criteria\nx\n## Non-goals\nx\n## Owner questions\nnone\n## Risks and rollback\nx\n';
const table = (rows) => `## Phases\n\n| id | title | depends-on | footprint | wave | status |\n|---|---|---|---|---|---|\n${rows.join('\n')}\n\n`;

function planText({ fm = {}, rows = ['| 1 | a | - | `src/a/` | 1 | ready |', '| 2 | b | - | `src/b/` | 1 | ready |'], tail = SECTIONS } = {}) {
  const meta = {
    contract: 'plan-v1', title: 'T', status: 'ready', priority: 'P2', blockedBy: '[]', footprint: '[src/a/, src/b/]',
    base: SHA, source: '[DISCUSSION.md]', created: '2026-11-17', ...fm,
  };
  const lines = Object.entries(meta).filter(([, v]) => v !== undefined).map(([k, v]) => `${k}: ${v}`);
  return `---\n${lines.join('\n')}\n---\n\n# T\n\n${tail}${table(rows)}`;
}

function root(plans) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'plan-contract-'));
  for (const [name, text] of Object.entries(plans)) {
    fs.mkdirSync(path.join(dir, name), { recursive: true });
    fs.writeFileSync(path.join(dir, name, 'plan.md'), text);
  }
  return dir;
}

test('a plan with every key, section and a disjoint phase table passes', () => {
  const r = root({ good: planText() });
  const res = checkPlanDir(path.join(r, 'good'));
  assert.deepEqual(res.errors, []);
  assert.equal(res.legacy, false);
});

test('a draft plan created on or after the footprint day needs a footprint; an older draft is exempt', () => {
  const draft = (created, footprint) => planText({
    fm: { status: 'draft', created, footprint, base: undefined, source: '["DISCUSSION.md", "p-abcdef2345"]' },
    rows: ['| 1 | a | - | `src/a/` | 1 | pending |'],
  });
  const r = root({
    'new-bare': draft(FOOTPRINT_REQUIRED_FROM, undefined),
    'new-empty': draft(FOOTPRINT_REQUIRED_FROM, '[]'),
    'new-with': draft(FOOTPRINT_REQUIRED_FROM, '[src/a/]'),
    'old-bare': draft('2026-11-30', undefined),
  });
  const footprintErrors = (name) => checkPlanDir(path.join(r, name)).errors.filter((e) => e.startsWith('footprint'));
  assert.deepEqual(footprintErrors('new-bare'), [`footprint is required at every status for a plan created on or after ${FOOTPRINT_REQUIRED_FROM}`]);
  assert.equal(footprintErrors('new-empty').length, 1);
  assert.deepEqual(footprintErrors('new-with'), []);
  assert.deepEqual(footprintErrors('old-bare'), []);
});

test('a done plan whose closing report names a source row as named debt must list it in keepOpen; older plans and rows outside source are exempt', () => {
  // The check never read a plan's reports, so no other test covers this.
  const ROW = 'p-abcdef2345';
  const OTHER = 'p-bcdefg2345';
  const done = (created, keepOpen) => planText({ fm: { status: 'done', created, source: `[DISCUSSION.md, ${ROW}]`, keepOpen }, rows: ['| 1 | a | - | `src/a/` | 1 | done |'] });
  const report = `# Closing\n\n## Rows\n\n- ${ROW} done\n\n## Named debt\n\n- Criterion 5: leftover (${ROW}).\n- unrelated ${OTHER}\n\n## Additions\n\n- ${ROW}\n`;
  const r = root({
    unlisted: done(KEEP_OPEN_REQUIRED_FROM), listed: done(KEEP_OPEN_REQUIRED_FROM, `[${ROW}]`),
    older: done('2026-12-08'), 'outside-source': done(KEEP_OPEN_REQUIRED_FROM),
    'no-closing-report': done(KEEP_OPEN_REQUIRED_FROM), 'no-heading': done(KEEP_OPEN_REQUIRED_FROM),
  });
  const writeReport = (name, file, text) => {
    fs.mkdirSync(path.join(r, name, 'reports'));
    fs.writeFileSync(path.join(r, name, 'reports', file), text);
  };
  for (const name of ['unlisted', 'listed', 'older']) writeReport(name, 'lead-closing-report.md', report);
  writeReport('no-heading', 'closing.md', `# Closing\n\n- ${ROW}\n`);
  writeReport('outside-source', 'closing.md', `## Named debt\n\n- ${OTHER}\n`);
  const errorsFor = (name) => checkPlanDir(path.join(r, name)).errors;
  assert.deepEqual(errorsFor('unlisted'), [`reports/lead-closing-report.md names source row ${ROW} under Named debt, but keepOpen does not list it`]);
  for (const name of ['listed', 'older', 'outside-source', 'no-closing-report', 'no-heading']) assert.deepEqual(errorsFor(name), [], name);
});

test('a missing key and a missing section are each named', () => {
  const r = root({ bad: planText({ fm: { source: undefined }, tail: '## Outcome\nx\n' }) });
  const { errors } = checkPlanDir(path.join(r, 'bad'));
  assert.ok(errors.some((e) => e.startsWith('source must be')));
  assert.ok(errors.some((e) => e === 'missing section: acceptance criteria'));
});

test('a marked plan created on or after the cutoff requires a backlog source id; an older one is exempt', () => {
  const olderPlan = planText({ fm: { created: '2026-11-21', source: '["DISCUSSION.md"]' } });
  const newPlanBad = planText({ fm: { created: BACKLOG_SOURCE_REQUIRED_FROM, source: '["DISCUSSION.md"]' } });
  const newPlanShort = planText({ fm: { created: BACKLOG_SOURCE_REQUIRED_FROM, source: '["DISCUSSION.md", "p-1"]' } });
  const newPlanGood = planText({ fm: { created: BACKLOG_SOURCE_REQUIRED_FROM, source: '["DISCUSSION.md", "p-abcdef2345"]' } });
  const r = root({ older: olderPlan, bad: newPlanBad, short: newPlanShort, good: newPlanGood });

  assert.deepEqual(checkPlanDir(path.join(r, 'older')).errors, []);

  const badErrors = checkPlanDir(path.join(r, 'bad')).errors;
  assert.ok(badErrors.some((e) => e.includes('source must cite at least one backlog id')));

  const shortErrors = checkPlanDir(path.join(r, 'short')).errors;
  assert.ok(shortErrors.some((e) => e.includes('source must cite at least one backlog id')));

  assert.deepEqual(checkPlanDir(path.join(r, 'good')).errors, []);
});

test('resolveLegacyStatus maps partial->draft and deferred->withdrawn and its first-word fallback', () => {
  assert.equal(resolveLegacyStatus('partial'), 'draft');
  assert.equal(resolveLegacyStatus('deferred'), 'withdrawn');
  assert.equal(resolveLegacyStatus('partial (phase 1)'), 'draft');
  assert.equal(resolveLegacyStatus('deferred until later'), 'withdrawn');
  assert.equal(resolveLegacyStatus('constructor'), undefined);
});

test('a legacy status is refused with the contract value to write', () => {
  const r = root({ bad: planText({ fm: { status: 'in-progress' } }), ctor: planText({ fm: { status: 'constructor' } }) });
  const { errors } = checkPlanDir(path.join(r, 'bad'));
  assert.ok(errors.some((e) => e.includes('"in-progress"') && e.includes('write "running"')));
  const { errors: ctorErrors } = checkPlanDir(path.join(r, 'ctor'));
  assert.ok(ctorErrors.some((e) => e.includes('"constructor"') && !e.includes('write')));
});

test('footprint and base are required once a plan is ready', () => {
  const r = root({ bad: planText({ fm: { footprint: undefined, base: undefined } }) });
  const { errors } = checkPlanDir(path.join(r, 'bad'));
  assert.ok(errors.includes('footprint is required when status is ready'));
  assert.ok(errors.includes('base is required when status is ready'));
  const draft = root({ ok: planText({ fm: { status: 'draft', footprint: undefined, base: undefined } }) });
  assert.deepEqual(checkPlanDir(path.join(draft, 'ok')).errors, []);
});

test('a blockedBy naming no plan is not judged by the script: only the referee reports it, once', () => {
  const r = root({ a: planText({ fm: { blockedBy: '[missing-plan]' } }) });
  assert.deepEqual(checkPlanDir(path.join(r, 'a')).errors, []);
  withPortfolio(reject(finding('dangling-edge', ['a'], 'blockedBy names no plan')), () => {
    const found = checkAll(r);
    assert.deepEqual(found.results[0].errors, ['plans: dangling-edge (a): blockedBy names no plan']);
  });
});

// The phases of one plan are judged by one call, `fgos resource-check --plan <dir>`: a blocking finding is an error that
// names its code, nodes and evidence; a plan whose phases are all history, or whose table is already refused, is not sent.
test('the phases of a plan are judged by the referee and each blocking finding is an error naming its code and phases', () => {
  const asked = [];
  const before = REFEREE.plan;
  REFEREE.plan = (dir) => { asked.push(path.basename(dir)); return reject(finding('exclusion-in-one-layer', ['1', '2'], 'shared src/a/'), finding('declared-layer-order', ['2'], 'x', 'advisory')); };
  try {
    const rows = ['| 1 | a | - | `src/a/` | 1 | ready |', '| 2 | b | - | `src/a/file.mjs` | 1 | ready |'];
    const r = root({ p: planText({ rows }) });
    assert.deepEqual(asked, []);
    assert.deepEqual(checkPlanDir(path.join(r, 'p')).errors, ['phases: exclusion-in-one-layer (1, 2): shared src/a/']);
    assert.deepEqual(asked, ['p']);
    // History is never sent: every phase done, or a done plan.
    asked.length = 0;
    const doneRows = rows.map((row) => row.replace('ready', 'done'));
    assert.deepEqual(checkPlanDir(path.join(root({ p: planText({ rows: doneRows }) }), 'p')).errors, []);
    assert.deepEqual(checkPlanDir(path.join(root({ p: planText({ fm: { status: 'done' }, rows }) }), 'p')).errors, []);
    // A table the shape rules refuse is not sent either.
    assert.ok(checkPlanDir(path.join(root({ p: planText({ rows: ['| 1 | a | - | `src/a/` | 0 | ready |'] }) }), 'p')).errors.includes('phase 1: wave must be an integer from 1'));
    assert.deepEqual(asked, []);
    // A bare reject still fails, and a referee that cannot answer is an error, never a clean pass.
    REFEREE.plan = () => ({ verdict: 'reject', findings: [], collisions: [] });
    assert.ok(errorsOf(planText({ rows })).includes('phases: the referee rejected without naming a finding'));
    REFEREE.plan = () => { throw new Error('Rust host binary unavailable'); };
    assert.ok(errorsOf(planText({ rows })).includes('cannot judge the phases: Rust host binary unavailable'));
  } finally { REFEREE.plan = before; }
});

test('an invalid footprint entry fails a ready or running plan only, never a draft', () => {
  const before = REFEREE.plan;
  REFEREE.plan = () => reject(finding('footprint-entry-invalid', ['1'], '../outside'));
  try {
    for (const status of ['ready', 'running']) {
      const text = planText({ fm: { status, lead: 'lead:S6A' }, rows: [`| 1 | a | - | \`../outside\` | 1 | ${status === 'ready' ? 'ready' : 'draft'} |`] });
      assert.deepEqual(errorsOf(text).filter((e) => e.startsWith('phases:')), ['phases: footprint-entry-invalid (1): ../outside'], status);
    }
    const draft = planText({ fm: { status: 'draft' }, rows: ['| 1 | a | - | `../outside` | 1 | draft |'] });
    assert.deepEqual(errorsOf(draft).filter((e) => e.startsWith('phases:')), []);
    // Another blocking finding still fails a draft.
    REFEREE.plan = () => reject(finding('footprint-entry-invalid', ['1']), finding('exclusion-in-one-layer', ['1', '2'], 'shared'));
    assert.deepEqual(errorsOf(draft).filter((e) => e.startsWith('phases:')), ['phases: exclusion-in-one-layer (1, 2): shared']);
  } finally { REFEREE.plan = before; }
});

test('a table needs its columns', () => {
  const noWave = planText().replace('| wave ', '');
  const r2 = root({ q: noWave });
  assert.ok(checkPlanDir(path.join(r2, 'q')).errors.some((e) => e.startsWith('phase table lacks columns: wave')));
});

// The phase-table reader mirrors the supervisor's (packages/supervision/rust/src/portfolio.rs); the overlap rule itself
// is owned by the write-scope package's tests (packages/write-scope/src/lib.rs). These cases own the script's wiring.
const errorsOf = (text) => checkPlanDir(path.join(root({ p: text }), 'p')).errors;
const phaseRows = (...footprints) => footprints.map((f, n) => `| ${n + 1} | t | - | ${f} | 1 | ready |`);

test('a phase with an empty footprint cell is refused by the table shape rules before the referee is asked', () => {
  assert.ok(errorsOf(planText({ rows: phaseRows('', '`src/b/`') })).includes('phase 1: footprint is empty'));
});

test('a malformed phase table is refused for every status; a missing table only for ready or running', () => {
  const draft = (extra) => planText({ fm: { status: 'draft' }, ...extra });
  assert.ok(errorsOf(draft({ rows: ['| 1 | t | - | `a/` | 1 | draft |', '| 1 | u | - | `b/` | 2 | draft |'] })).includes('phase id 1 appears twice'));
  for (const wave of ['0', '1.5', 'x', '-1', '']) {
    assert.ok(errorsOf(draft({ rows: [`| 1 | t | - | \`a/\` | ${wave} | draft |`] })).includes('phase 1: wave must be an integer from 1'), JSON.stringify(wave));
  }
  assert.ok(errorsOf(draft({ rows: [] })).includes('phase table has no rows'));
  const second = '\n| id | footprint |\n|---|---|\n| 1 | a/ |\n';
  assert.ok(errorsOf(draft({ tail: SECTIONS + second })).some((e) => e.startsWith('2 tables have a footprint column')));
  const noTable = (status) => planText({ fm: { status }, rows: [] }).replace(/## Phases[\s\S]*$/, '');
  assert.ok(!errorsOf(noTable('draft')).includes('no phase table with a footprint column'));
  assert.ok(errorsOf(noTable('ready')).includes('no phase table with a footprint column'));
  assert.ok(errorsOf(noTable('running')).includes('no phase table with a footprint column'));
});

test('a list key that is not a list is refused by name', () => {
  assert.ok(errorsOf(planText({ fm: { blockedBy: 'some-plan' } })).includes('blockedBy must be a list of plan directory names'));
  assert.ok(errorsOf(planText({ fm: { footprint: 'src/a/' } })).includes('footprint must be a list of repo-relative paths or globs'));
});

test('a lead role must be an Identity role string, and a running plan without one is an error', () => {
  assert.ok(errorsOf(planText({ fm: { lead: 'not a role' } })).some((e) => e.startsWith('lead must be an Identity role')));
  const r = root({ named: planText({ fm: { status: 'running', lead: 'lead:S6A' } }), bare: planText({ fm: { status: 'running' } }) });
  const named = checkPlanDir(path.join(r, 'named'));
  const bare = checkPlanDir(path.join(r, 'bare'), { plansRoot: r });
  assert.deepEqual([named.errors, named.warnings], [[], []]);
  assert.ok(bare.errors.some((e) => e.includes('a running plan names its lead')));
  assert.deepEqual(bare.warnings, []);
});

test('host is an optional machine id: malformed is an error, an id Identity does not know is only a warning', () => {
  const read = IDENTITY.read;
  try {
    IDENTITY.reset();
    IDENTITY.read = () => new Set(['fg-known-abc123']);
    const r = root({
      none: planText(),
      known: planText({ fm: { host: 'fg-known-abc123' } }),
      unknown: planText({ fm: { host: 'fg-other-xyz789' } }),
      bad: planText({ fm: { host: 'Not_A_Machine' } }),
      draft: planText({ fm: { status: 'draft', host: 'fg-other-xyz789' } }),
    });
    const of = (name) => checkPlanDir(path.join(r, name), { plansRoot: r });
    assert.deepEqual([of('none').errors, of('none').warnings], [[], []]);
    assert.deepEqual([of('known').errors, of('known').warnings], [[], []]);
    assert.deepEqual(of('unknown').errors, []);
    assert.ok(of('unknown').warnings.some((w) => w.includes('fg-other-xyz789') && w.includes('Identity knows')));
    assert.ok(of('bad').errors.some((e) => e.startsWith('host must be an Identity machine id')));
    assert.deepEqual(of('draft').warnings, []);
    IDENTITY.reset();
    let reads = 0;
    IDENTITY.read = () => {
      reads += 1;
      throw new Error('identity unreadable');
    };
    const first = of('unknown').warnings;
    assert.equal(first.length + of('unknown').warnings.length, 1, 'an unreadable Identity warns once and goes on');
    assert.equal(reads, 1, 'an unreadable Identity is not asked again for each plan');
  } finally {
    IDENTITY.read = read;
    IDENTITY.reset();
  }
});

test('--plan accepts several plan directories and checks each', () => {
  const r = root({
    good1: planText({ fm: { footprint: '[src/a/]' }, rows: ['| 1 | a | - | `src/a/` | 1 | ready |'] }),
    good2: planText({ fm: { footprint: '[src/b/]' }, rows: ['| 1 | b | - | `src/b/` | 1 | ready |'] }),
    bad: planText({ fm: { footprint: '[src/c/]', source: undefined }, rows: ['| 1 | c | - | `src/c/` | 1 | ready |'] }),
  });
  const outGood = [];
  assert.equal(main(['--plan', path.join(r, 'good1'), '--plan', path.join(r, 'good2')], (l) => outGood.push(l)), 0);
  assert.ok(outGood.includes('ok good1'));
  assert.ok(outGood.includes('ok good2'));

  const outMixed = [];
  assert.equal(main(['--plan', path.join(r, 'good1'), '--plan', path.join(r, 'bad')], (l) => outMixed.push(l)), 1);
  assert.ok(outMixed.includes('ok good1'));
  assert.ok(outMixed.some((l) => l.startsWith('ERROR bad:')));
});

// The portfolio fixture asks for the finding codes the referee's own portfolio tests assert (cycle, dangling-edge,
// the advisory exclusion-reported overlap, footprint-empty), so the script and the referee name the same findings.
const withPortfolio = (answer, fn) => {
  const before = REFEREE.portfolio;
  const asked = [];
  REFEREE.portfolio = (plansRoot, focus) => { asked.push(focus); return typeof answer === 'function' ? answer(focus) : answer; };
  try { return fn(asked); } finally { REFEREE.portfolio = before; }
};
const PORTFOLIO = {
  verdict: 'reject',
  findings: [
    finding('cycle', ['a', 'b'], 'a -> b -> a'),
    finding('dangling-edge', ['c'], 'blockedBy names no plan'),
    finding('footprint-empty', ['d'], 'no footprint'),
    finding('exclusion-reported', ['one', 'two'], 'shared src/x/', 'advisory'),
    finding('cycle', [], 'no plan named'),
  ],
  collisions: [{ a: 'one', b: 'two', shared: ['src/x/'] }],
};

// The verdict semantics are owned by the referee: the same fixture portfolio is read by
// packages/supervision/rust/tests/portfolio_verdict.rs, and here the REAL host (the one built from this checkout, which
// `node scripts/run-tests.mjs <file>` stages as FGOS_HOST_BIN) must name the same finding codes.
test('the real host judges the shared fixture portfolio with the finding codes the referee tests assert', () => {
  assert.ok(process.env.FGOS_HOST_BIN, 'FGOS_HOST_BIN names no working-tree host; run this file through node scripts/run-tests.mjs');
  const plansRoot = fileURLToPath(new URL('../../packages/supervision/rust/tests/fixtures/portfolio/plans', import.meta.url));
  const answer = HOST_REFEREE.portfolio(plansRoot);
  assert.equal(answer.verdict, 'reject');
  const found = answer.findings.map((f) => [f.code, f.nodes]);
  assert.deepEqual(found.filter(([code]) => code === 'cycle'), [['cycle', ['cycle-a', 'cycle-b']]]);
  assert.ok(found.some(([code, nodes]) => code === 'dangling-edge' && nodes.join() === 'dangling'));
  assert.ok(found.every(([code]) => ['cycle', 'dangling-edge', 'exclusion-reported'].includes(code)), JSON.stringify(found));
  assert.deepEqual(answer.collisions, [{ a: 'overlap-one', b: 'overlap-two', shared: ['src/shared/'] }]);
  // The same answer through the script: a done plan is the target of a blockedBy and is neither dangling nor overlapping.
  // (The file's default referee answers for the host; this one case puts the real host behind the seam.)
  const errors = withPortfolio((focus) => HOST_REFEREE.portfolio(plansRoot, focus), () => checkAll(plansRoot));
  const forPlan = (name) => errors.results.find((r) => path.basename(r.dir) === name).errors;
  assert.equal(forPlan('dangling').filter((e) => e.startsWith('plans: dangling-edge (dangling)')).length, 1);
  assert.ok(!forPlan('after-finished').some((e) => e.startsWith('plans:')));
  assert.deepEqual(errors.overlaps, [{ a: 'overlap-one', b: 'overlap-two', shared: ['src/shared/'] }]);
});

test('--all reads one portfolio verdict: blocking findings fail the plans they name, an overlap is only a warning, a nameless finding fails the run', () => {
  const r = root(Object.fromEntries(['a', 'b', 'c', 'd', 'one', 'two'].map((n) => [n, planText({ fm: { lead: 'lead:S6A' } })])));
  withPortfolio(PORTFOLIO, (asked) => {
    const found = checkAll(r);
    assert.deepEqual(asked, [undefined]);
    const errorsFor = (n) => found.results.find((x) => path.basename(x.dir) === n).errors;
    assert.deepEqual(errorsFor('a'), ['plans: cycle (a, b): a -> b -> a']);
    assert.deepEqual(errorsFor('b'), ['plans: cycle (a, b): a -> b -> a']);
    assert.deepEqual(errorsFor('c'), ['plans: dangling-edge (c): blockedBy names no plan']);
    assert.deepEqual(errorsFor('d'), ['plans: footprint-empty (d): no footprint']);
    assert.deepEqual(errorsFor('one'), []);
    assert.deepEqual(found.overlaps, [{ a: 'one', b: 'two', shared: ['src/x/'] }]);
    assert.deepEqual(found.portfolioErrors, ['plans: cycle: no plan named']);
    const out = [];
    assert.equal(main(['--all', '--root', r], (l) => out.push(l)), 1);
    assert.ok(out.includes('ERROR a: plans: cycle (a, b): a -> b -> a'));
    assert.ok(out.includes('WARN active plans one and two share src/x/'));
  });
  withPortfolio({ ...ACCEPT, collisions: [{ a: 'one', b: 'two', shared: ['src/x/', 'docs/y.md'] }] }, () => {
    const out = [];
    assert.equal(main(['--all', '--root', r], (l) => out.push(l)), 0);
    assert.deepEqual(out.filter((l) => l.startsWith('WARN')), ['WARN active plans one and two share src/x/, docs/y.md']);
    assert.ok(!out.some((l) => l.startsWith('ERROR')));
  });
});

test('--plan asks the referee about that plan alone: blocking findings are errors, an overlap is a warning naming the other plan and the shared paths', () => {
  const r = root({ one: planText({ fm: { lead: 'lead:S6A' } }), two: planText({ fm: { lead: 'lead:S6B' } }) });
  const answer = { verdict: 'accept-with-advice', findings: [finding('exclusion-reported', ['one', 'two'], 'x', 'advisory')], collisions: [{ a: 'one', b: 'two', shared: ['src/a/', 'docs/shared.md'] }] };
  withPortfolio(answer, (asked) => {
    for (const [checked, other] of [['one', 'two'], ['two', 'one']]) {
      const out = [];
      assert.equal(main(['--plan', path.join(r, checked)], (l) => out.push(l)), 0);
      assert.deepEqual(out, [`WARN ${checked}: footprint overlaps another active plan ${other} on src/a/, docs/shared.md`, `ok ${checked}`]);
    }
    assert.deepEqual(asked, ['one', 'two']);
  });
  withPortfolio(reject(finding('dangling-edge', ['one'], 'blockedBy names no plan')), () => {
    const out = [];
    assert.equal(main(['--plan', path.join(r, 'one')], (l) => out.push(l)), 1);
    assert.deepEqual(out, ['ERROR one: plans: dangling-edge (one): blockedBy names no plan']);
  });
  // Another plan's blocking finding is a warning for this plan, so one broken plan does not refuse every plan's land;
  // a finding naming no plan still fails every plan.
  withPortfolio(reject(finding('dangling-edge', ['two'], 'blockedBy names no plan')), () => {
    const out = [];
    assert.equal(main(['--plan', path.join(r, 'one')], (l) => out.push(l)), 0);
    assert.deepEqual(out, ["WARN one: another plan's finding, not this plan's: plans: dangling-edge (two): blockedBy names no plan", 'ok one']);
    const two = [];
    assert.equal(main(['--plan', path.join(r, 'two')], (l) => two.push(l)), 1);
    assert.deepEqual(two, ['ERROR two: plans: dangling-edge (two): blockedBy names no plan']);
  });
  withPortfolio(reject(finding('cycle', [], 'no plan named')), () => {
    const out = [];
    assert.equal(main(['--plan', path.join(r, 'one')], (l) => out.push(l)), 1);
    assert.deepEqual(out, ['ERROR one: plans: cycle: no plan named']);
  });
  assert.deepEqual(overlapWarningsOf({ collisions: [] }, 'one'), []);
  assert.deepEqual(blockingErrorsOf(ACCEPT, 'plans'), []);
});

test('a referee that cannot answer fails the plan by name and never falls back to a rule of the script', () => {
  const r = root({ one: planText({ fm: { lead: 'lead:S6A' } }) });
  withPortfolio(() => { throw new Error('Rust host binary unavailable'); }, () => {
    const out = [];
    assert.equal(main(['--plan', path.join(r, 'one')], (l) => out.push(l)), 1);
    assert.deepEqual(out, ['ERROR one: cannot judge the plans together: Rust host binary unavailable']);
    const all = [];
    assert.equal(main(['--all', '--root', r], (l) => all.push(l)), 1);
    assert.ok(all.includes('ERROR cannot judge the plans together: Rust host binary unavailable'));
  });
  // The real seam: no host binary resolves, so it throws by name; it also needs a directory named plans to read.
  const hadBin = Object.hasOwn(process.env, 'FGOS_HOST_BIN');
  const binBefore = process.env.FGOS_HOST_BIN;
  process.env.FGOS_HOST_BIN = path.join(r, 'no-such-host');
  try {
    assert.throws(() => HOST_REFEREE.plan(path.join(r, 'one')), /Rust host binary unavailable/);
    assert.throws(() => HOST_REFEREE.portfolio(r), /named plans/);
  } finally {
    if (hadBin) process.env.FGOS_HOST_BIN = binBefore; else delete process.env.FGOS_HOST_BIN;
  }
});

test('the real seam runs the host as `resource-check <args> --json`, reads a reject verdict from a non-zero exit, and refuses an answer with no verdict', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'plan-contract-host-'));
  const plansRoot = path.join(dir, 'plans');
  fs.mkdirSync(path.join(plansRoot, 'one'), { recursive: true });
  const host = path.join(dir, 'fake-host.sh');
  const body = JSON.stringify({ contract: 'fgos.v1', data: reject(finding('cycle', ['one'], 'loop')) });
  fs.writeFileSync(host, `#!/bin/sh\necho "$@ | $PWD" >> '${path.join(dir, 'calls.txt')}'\nif [ "$FAKE_MODE" = none ]; then echo 'resource-check: usage: nope' >&2; exit 2; fi\nprintf '%s' '${body}'\nexit 3\n`, { mode: 0o755 });
  const hadBin = Object.hasOwn(process.env, 'FGOS_HOST_BIN');
  const binBefore = process.env.FGOS_HOST_BIN;
  process.env.FGOS_HOST_BIN = host;
  try {
    const answer = HOST_REFEREE.portfolio(plansRoot, 'one');
    assert.equal(answer.verdict, 'reject');
    assert.deepEqual(blockingErrorsOf(answer, 'plans'), ['plans: cycle (one): loop']);
    HOST_REFEREE.plan(path.join(plansRoot, 'one'));
    const calls = fs.readFileSync(path.join(dir, 'calls.txt'), 'utf8').trim().split('\n');
    assert.deepEqual(calls, [
      `resource-check --portfolio --plan one --json | ${fs.realpathSync(dir)}`,
      `resource-check --plan ${path.join(plansRoot, 'one')} --json | ${fs.realpathSync(process.cwd())}`,
    ]);
    process.env.FAKE_MODE = 'none';
    assert.throws(() => HOST_REFEREE.portfolio(plansRoot), /gave no verdict \(exit 2\): resource-check: usage: nope/);
  } finally {
    delete process.env.FAKE_MODE;
    if (hadBin) process.env.FGOS_HOST_BIN = binBefore; else delete process.env.FGOS_HOST_BIN;
  }
});

test('--all fails on a legacy plan with a legacy or missing status and passes once it holds a plan-v1 status', () => {
  const legacyPending = '---\ntitle: Old\nstatus: pending\n---\n# Old\n';
  const rPending = root({ old: legacyPending, good: planText() });
  const outPending = [];
  assert.equal(main(['--all', '--root', rPending], (l) => outPending.push(l)), 1);
  assert.ok(outPending.some((l) => l.includes('ERROR old:') && l.includes('"pending"') && l.includes('write "draft"')));

  const legacyNoStatus = '---\ntitle: Old\n---\n# Old\n';
  const rMissing = root({ old: legacyNoStatus, good: planText() });
  const outMissing = [];
  assert.equal(main(['--all', '--root', rMissing], (l) => outMissing.push(l)), 1);
  assert.ok(outMissing.some((l) => l.includes('ERROR old:') && l.includes('status is missing') && l.includes('write "draft"')));

  const legacyDraft = '---\ntitle: Old\nstatus: draft\n---\n# Old\n';
  const rDraft = root({ old: legacyDraft, good: planText() });
  const outDraft = [];
  assert.equal(main(['--all', '--root', rDraft], (l) => outDraft.push(l)), 0);
  assert.ok(outDraft.some((l) => l.includes('legacy 1') && l.includes('draft 1')));
  assert.ok(!outDraft.some((l) => l.startsWith('WARN')));
});

test('--plan warns on a legacy plan with a contract status, fails on a legacy or missing status, and exits 2 on bad usage', () => {
  const r = root({
    pending: '---\ntitle: Old\nstatus: pending\n---\n',
    missing: '---\ntitle: Old\n---\n',
    draft: '---\ntitle: Old\nstatus: draft\n---\n',
    markedBad: planText({ fm: { source: undefined } }),
  });
  const run = (...args) => spawnSync(process.execPath, [SCRIPT, ...args], { encoding: 'utf8', env: process.env });

  const pendingRes = run('--plan', path.join(r, 'pending'));
  assert.equal(pendingRes.status, 1);
  assert.match(pendingRes.stdout, /ERROR pending: status "pending" is not one of .*write "draft"/);
  assert.match(pendingRes.stdout, /WARN pending: legacy plan: no `contract: plan-v1` marker/);

  const missingRes = run('--plan', path.join(r, 'missing'));
  assert.equal(missingRes.status, 1);
  assert.match(missingRes.stdout, /ERROR missing: status is missing; write "draft"/);

  const draftRes = run('--plan', path.join(r, 'draft'));
  assert.equal(draftRes.status, 0);
  assert.match(draftRes.stdout, /WARN draft: legacy plan: no `contract: plan-v1` marker/);
  assert.match(draftRes.stdout, /^ok draft$/m);
  assert.doesNotMatch(draftRes.stdout, /^ERROR /m);

  const markedRes = run('--plan', path.join(r, 'markedBad'));
  assert.equal(markedRes.status, 1);
  assert.match(markedRes.stdout, /^ERROR markedBad:/m);

  assert.equal(run('--plan', path.join(r, 'pending'), '--all').status, 2);
});

test('a plan whose frontmatter is not valid YAML is legacy unless it claims the contract', () => {
  const broken = '---\ntitle: a: b: c\nstatus: [oops\n---\n';
  const r = root({ old: broken, mine: `---\ncontract: plan-v1\ntitle: a: b: c\nstatus: [oops\n---\n` });
  const { results } = checkAll(r);
  const [mine, old] = [results.find((x) => x.dir.endsWith('mine')), results.find((x) => x.dir.endsWith('old'))];
  assert.equal(old.legacy, true);
  assert.equal(mine.legacy, false);
  assert.ok(mine.errors[0].startsWith('frontmatter is not valid YAML'));
});

// The Authority-map rule (plan-contract.md §3). The ranking of rows and the model's own validity are owned by the
// Rust crate; these cases own the script's reading of a plan's map against the model the host answers.
const MODEL = {
  components: [{ id: 'durable-file' }, { id: 'component-authority' }],
  contracts: [{ id: 'CTR001' }],
  doors: [{ slug: 'yaml-parser-loads' }],
};
const mapSection = (...rows) => `## Authority map\n\n| New thing | Model row | Note |\n|---|---|---|\n${rows.join('\n')}\n\n`;
const withModel = (answer, fn) => {
  const before = AUTHORITY.read;
  AUTHORITY.read = typeof answer === 'function' ? answer : () => answer;
  try { return fn(); } finally { AUTHORITY.read = before; }
};
const mapErrors = (answer, text) => withModel(answer, () => errorsOf(text));
// A plan created on or after the rule's date, with the backlog source such a plan needs.
const NEW = { created: AUTHORITY_MAP_REQUIRED_FROM, source: '["DISCUSSION.md", "p-abcdef2345"]' };
const withMap = (status, ...rows) => planText({ fm: { status, ...NEW }, tail: SECTIONS + mapSection(...rows) });

test('a draft or ready plan without an Authority map section is an error where the project has a model', () => {
  for (const status of ['draft', 'ready']) {
    assert.ok(mapErrors(MODEL, planText({ fm: { status, ...NEW } })).includes('missing section: authority map'), status);
  }
  assert.deepEqual(mapErrors(MODEL, withMap('ready', '| a new lock | `durable-file` | reuse |')), []);
});

test('an Authority-map row must name a row of the model or a declare line', () => {
  const errors = mapErrors(MODEL, withMap('ready', '| x | `durable-file` | ok |', '| y | `no-such-row` | |', '| z | `declare: component billing` | |', '| w | `declare: widget billing` | |'));
  assert.ok(errors.some((e) => e.includes('"no-such-row"') && e.includes('not a row of the model')));
  assert.ok(errors.some((e) => e.includes('"declare: widget billing"')));
  assert.equal(errors.filter((e) => e.startsWith('authority map')).length, 2, 'the model row and the good declare pass');
  // Every kind of row is a model row: component, contract, door slug.
  assert.deepEqual(mapErrors(MODEL, withMap('draft', '| a | `component-authority` | |', '| b | `CTR001` | |', '| c | `yaml-parser-loads` | |')), []);
});

test('an overlap line in the Authority map must carry a survivor', () => {
  const bad = withMap('ready', '| hash | `durable-file` | overlaps the old writer |');
  assert.ok(mapErrors(MODEL, bad).some((e) => e.includes('an overlap names no survivor')));
  const good = withMap('ready', '| hash | `durable-file` | overlaps the old writer; survivor: durable-file; retired: src/a.mjs |');
  assert.deepEqual(mapErrors(MODEL, good), []);
  // Prose under the table, and the word "overlap" alone, do not ask for a survivor.
  const prose = planText({ fm: { status: 'ready', ...NEW }, tail: SECTIONS + mapSection('| hash | `durable-file` | no overlap with existing rows |') + 'This overlaps nothing.\n' });
  assert.deepEqual(mapErrors(MODEL, prose), []);
});

// The host judges placements (`fgos coding authority check --plan`, owned by the coding pack's tests); these
// cases answer for it at the AUTHORITY.checkPlan seam and prove what the script sends and how it reports a refusal.
const withPlacementCheck = (answer, fn) => {
  const before = AUTHORITY.checkPlan;
  const sent = [];
  AUTHORITY.checkPlan = (rows) => { sent.push(rows); return typeof answer === 'function' ? answer(rows) : answer; };
  try { return fn(sent); } finally { AUTHORITY.checkPlan = before; }
};
const OK_REPORT = { authority: 'active', ok: true, violations: [], problems: [] };

test('an Authority-map row with an at: note is sent to the host placement check, with declared layerings and uses', () => {
  const plan = withMap('ready',
    '| a new lock | `durable-file` | at: src/lock/new.mjs; uses: src/util/a.mjs, src/util/b.mjs |',
    '| a new part | `declare: component billing` | at: src/billing/index.mjs; stack=app, hexagon=core |',
    '| plain | `durable-file` | reuse |');
  withPlacementCheck(OK_REPORT, (sent) => {
    assert.deepEqual(mapErrors(MODEL, plan), []);
    assert.deepEqual(sent, [[
      { path: 'src/lock/new.mjs', component: 'durable-file', uses: ['src/util/a.mjs', 'src/util/b.mjs'] },
      { path: 'src/billing/index.mjs', component: 'billing', layerings: { stack: 'app', hexagon: 'core' } },
    ]]);
  });
});

test('a plan whose Authority map has no at: note never calls the host placement check', () => {
  withPlacementCheck(() => { throw new Error('must not be called'); }, () => {
    assert.deepEqual(mapErrors(MODEL, withMap('ready', '| a | `durable-file` | reuse |')), []);
  });
});

test('each placement refusal from the host fails the plan naming its Authority-map row', () => {
  const plan = withMap('ready', '| a new lock | `durable-file` | at: src/outside/new.mjs; uses: src/x.mjs |');
  const refused = {
    authority: 'active', ok: false,
    violations: [{ layering: 'stack', rule: 'order_downward', from: 'src/outside/new.mjs', fromValue: 'a', to: 'src/x.mjs', toValue: 'b', status: 'found' }],
    problems: [{ code: 'unowned-file', detail: 'src/outside/new.mjs' }, { code: 'layering-order-conflict', detail: 'billing: ring against stack' }],
  };
  const errors = withPlacementCheck(refused, () => mapErrors(MODEL, plan));
  assert.equal(errors.filter((e) => e.startsWith('authority map row "a new lock" (at: src/outside/new.mjs)')).length, 3);
  assert.ok(errors.some((e) => e.includes('[stack/order_downward]')));
  assert.ok(errors.some((e) => e.includes('[unowned-file]')));
  assert.ok(errors.some((e) => e.includes('[layering-order-conflict]')));
});

test('a host that cannot answer the placement check is an error, never a silent pass', () => {
  const plan = withMap('ready', '| a | `durable-file` | at: src/a.mjs |');
  const errors = withPlacementCheck(() => { throw new Error('boom'); }, () => mapErrors(MODEL, plan));
  assert.ok(errors.includes('cannot check the authority placement: boom'));
});

test('running, done and withdrawn plans are not checked for an Authority map', () => {
  for (const status of ['running', 'done', 'withdrawn']) {
    const fm = status === 'running' ? { status, lead: 'lead:S6A' } : { status };
    assert.deepEqual(mapErrors(MODEL, planText({ fm: { ...fm, ...NEW } })), [], status);
  }
});

test('where the project has no model the Authority-map rule is skipped', () => {
  assert.deepEqual(mapErrors({ authority: 'inactive' }, planText({ fm: { status: 'ready', ...NEW } })), []);
});

test('a model the host cannot answer is an error for a plan that needs a map, never a silent pass', () => {
  const errors = mapErrors(() => { throw new Error('Rust host binary unavailable'); }, planText({ fm: NEW }));
  assert.ok(errors.some((e) => e.startsWith('cannot read the authority model: Rust host binary unavailable')));
  assert.deepEqual(mapErrors(() => { throw new Error('x'); }, planText({ fm: { status: 'running', lead: 'lead:S6A', ...NEW } })), []);
});

test('a plan created before the Authority-map rule is not checked for a map', () => {
  assert.deepEqual(mapErrors(MODEL, planText({ fm: { ...NEW, status: 'ready', created: '2026-11-23' } })), []);
  assert.ok(mapErrors(MODEL, planText({ fm: { status: 'ready', ...NEW } })).includes('missing section: authority map'));
});

test('the script gets the model from the host verb and opens no model file', () => {
  const source = fs.readFileSync(SCRIPT, 'utf8');
  assert.ok(source.includes("invokeHost(['coding', 'authority', 'model', '--json'])"));
  assert.ok(!/component-authority\/model/.test(source));
});

// The Unattended-run rule (core/instructions/ready-plan-runs-unattended.md). The question store is answered by a stub
// at the QUESTIONS seam, as the authority model is at AUTHORITY.
const GATED = { created: UNATTENDED_RUN_REQUIRED_FROM, source: '["DISCUSSION.md", "p-abcdef2345"]' };
const ACCEPTANCE = '## Acceptance criteria\n1. [core] a thing\n   continuation line\n2. [debt-ok] another\n';
const HOST_TABLE = '| step | argv | executor |\n|---|---|---|\n| full gate | fgos release check --worktree <path> | lead |\n';
const BEYOND_ROW = '| item | question |\n|---|---|\n| a grant | q-abc123 |\n';
const unattended = ({ host = HOST_TABLE, beyond = 'None.' } = {}) =>
  `## Unattended run\n\n### Host steps\n${host}\n### Cleanup\nStanding rule.\n\n### Beyond the rule\n${beyond}\n\n### Split\nOne.\n`;
const readyPlan = ({ acceptance = ACCEPTANCE, section = unattended(), fm = GATED } = {}) => planText({
  fm: { status: 'ready', ...fm },
  tail: SECTIONS.replace(/## Acceptance criteria\nx\n/, acceptance) + section,
});
const unattendedErrors = (text, states = new Map(), show = () => undefined) => {
  const before = { read: QUESTIONS.read, show: QUESTIONS.show };
  QUESTIONS.read = typeof states === 'function' ? states : () => states;
  QUESTIONS.show = show;
  try { return errorsOf(text); } finally { Object.assign(QUESTIONS, before); }
};

test('the question listing is read from the host raw document shape, not an envelope', () => {
  const raw = { needsYou: 1, questions: [{ id: 'q-abc123', state: 'answered' }, { id: 'q-def456', state: 'acked' }] };
  assert.deepEqual(questionRowsOf(raw).map((q) => [q.id, q.state]), [['q-abc123', 'answered'], ['q-def456', 'acked']]);
  assert.equal(questionRowsOf(raw.questions).length, 2);
  assert.throws(() => questionRowsOf({ needsYou: 0 }), /no questions array/);
});

test('a complete ready plan with the Unattended run section passes', () => {
  assert.deepEqual(unattendedErrors(readyPlan()), []);
  const answered = readyPlan({ section: unattended({ beyond: BEYOND_ROW }) });
  assert.deepEqual(unattendedErrors(answered, new Map([['q-abc123', 'answered']])), []);
});

test('a ready plan created before the gate date passes without the section', () => {
  const old = planText({ fm: { status: 'ready', created: '2026-11-27', source: '["DISCUSSION.md", "p-abcdef2345"]' } });
  assert.deepEqual(unattendedErrors(old), []);
});

test('a ready plan on or after the gate date without the Unattended run section is refused', () => {
  const text = planText({ fm: { status: 'ready', ...GATED } });
  assert.ok(unattendedErrors(text).includes('missing section: unattended run'));
});

test('the Unattended run section is the heading of exactly that name, not a template heading or a fenced example before it', () => {
  const template = '### The Unattended run section (fixed here)\n\n```markdown\n## Unattended run\n\n### Host steps\nnot a real one\n```\n\n';
  const text = readyPlan({ section: template + unattended() });
  assert.deepEqual(unattendedErrors(text), []);
});

test('a plan whose only Unattended run section sits inside a code fence is refused as missing it', () => {
  const fenced = '```markdown\n' + unattended() + '```\n';
  assert.ok(unattendedErrors(readyPlan({ section: fenced })).includes('missing section: unattended run'));
});

test('a draft plan is not asked for the Unattended run section', () => {
  assert.ok(!unattendedErrors(planText({ fm: { status: 'draft', ...GATED } })).includes('missing section: unattended run'));
});

test('a host step without an argv starting with fgos is refused', () => {
  const host = '| step | argv | executor |\n|---|---|---|\n| gate | npm test | lead |\n';
  const errors = unattendedErrors(readyPlan({ section: unattended({ host }) }));
  assert.ok(errors.some((e) => e.includes('host step "gate" has no argv starting with "fgos "')), errors.join('\n'));
});

test('a host step without an executor is refused', () => {
  const host = '| step | argv | executor |\n|---|---|---|\n| gate | fgos release check | |\n';
  const errors = unattendedErrors(readyPlan({ section: unattended({ host }) }));
  assert.ok(errors.some((e) => e.includes('host step "gate" has no executor')), errors.join('\n'));
});

test('an acceptance criterion marked neither core nor debt-ok is refused', () => {
  const errors = unattendedErrors(readyPlan({ acceptance: '## Acceptance criteria\n1. [core] fine\n2. unmarked one\n' }));
  assert.equal(errors.filter((e) => e.includes('not marked [core] or [debt-ok]')).length, 1, errors.join('\n'));
  assert.ok(errors.some((e) => e.includes('unmarked one')));
});

test('a live-proof core criterion must name an owner, and only core may carry the qualifier', () => {
  const run = (line) => unattendedErrors(readyPlan({ acceptance: `## Acceptance criteria\n1. ${line}\n` }));
  assert.deepEqual(run('[core][live-proof: secretary] doctor re-measured live'), []);
  for (const bad of ['[core][live-proof] no owner', '[core][live-proof: ] blank owner', '[debt-ok][live-proof: secretary] wrong base mark']) {
    assert.equal(run(bad).filter((e) => e.includes('live-proof criterion must be')).length, 1, bad);
  }
});

test('a beyond-the-rule row without a q- id is refused', () => {
  const beyond = '| item | question |\n|---|---|\n| a grant | none yet |\n';
  const errors = unattendedErrors(readyPlan({ section: unattended({ beyond }) }));
  assert.ok(errors.some((e) => e.includes('beyond-the-rule item "a grant" names no q- question id')), errors.join('\n'));
});

test('a beyond-the-rule row whose question is not answered is refused', () => {
  const text = readyPlan({ section: unattended({ beyond: BEYOND_ROW }) });
  assert.ok(unattendedErrors(text, new Map([['q-abc123', 'open']])).some((e) => e.includes('q-abc123') && e.includes('is not answered (open)')));
  assert.ok(unattendedErrors(text, new Map()).some((e) => e.includes('unknown to the question store')));
});

test('a beyond-the-rule row fails closed when the question store cannot be read', () => {
  const text = readyPlan({ section: unattended({ beyond: BEYOND_ROW }) });
  const errors = unattendedErrors(text, () => { throw new Error('host down'); });
  assert.ok(errors.some((e) => e.includes('q-abc123') && e.includes('cannot read the question store: host down')), errors.join('\n'));
});

test('the script statuses equal the plan vocabulary contract', () => {
  const vocabulary = JSON.parse(fs.readFileSync(new URL('../../packages/supervision/contracts/plan-vocabulary.v1.json', import.meta.url), 'utf8'));
  assert.deepEqual(STATUSES, vocabulary.statuses);
});

// A phase row may be `parked`, a plan status may not; a parked phase's file names the reason and who lifts it.
const parkedPlan = (rows, files) => {
  const r = root({ p: planText({ rows }) });
  for (const [name, text] of Object.entries(files)) fs.writeFileSync(path.join(r, 'p', name), text);
  return checkPlanDir(path.join(r, 'p')).errors;
};
const parkedRow = ['| 1 | [a](phase-01.md) | - | `src/a/` | 1 | parked |', '| 2 | b | - | `src/b/` | 1 | ready |'];

test('a parked phase row needs the Parked line directly under its phase file H1, and parked is not a plan status', () => {
  assert.deepEqual(parkedPlan(parkedRow, { 'phase-01.md': '# Phase 1\n\nParked: waits on the owner; lifts: q-abc123\n\nbody\n' }), []);
  assert.ok(parkedPlan(parkedRow, { 'phase-01.md': '# Phase 1\n\nbody\n\nParked: late; lifts: q-1\n' }).some((e) => e.includes('parked phase')));
  assert.ok(parkedPlan(parkedRow, { 'phase-01.md': '# Phase 1\n\nParked: no lifter named\n' }).some((e) => e.includes('parked phase')));
  assert.ok(parkedPlan(parkedRow, {}).some((e) => e.includes('parked phase')));
  assert.ok(errorsOf(planText({ fm: { status: 'parked' } })).some((e) => e.includes('status "parked" is not one of')));
});

// A phase file with more than 8 numbered steps draws a warning, never an error.
test('a phase file with 9 numbered steps warns and one with 8 stays silent', () => {
  const steps = (n) => `# Phase 1\n\n## Steps\n${Array.from({ length: n }, (_, i) => `${i + 1}. step\n   1. nested`).join('\n')}\n\n## Verify\n1. x\n`;
  const of = (n) => {
    const r = root({ p: planText({ rows: ['| 1 | [a](phase-01.md) | - | `src/a/` | 1 | ready |', '| 2 | b | - | `src/b/` | 1 | ready |'] }) });
    fs.writeFileSync(path.join(r, 'p', 'phase-01.md'), steps(n));
    return checkPlanDir(path.join(r, 'p'));
  };
  assert.deepEqual([of(8).errors, of(8).warnings], [[], []]);
  const nine = of(9);
  assert.deepEqual(nine.errors, []);
  assert.ok(nine.warnings.some((w) => w.includes('phase-01.md') && w.includes('9 numbered steps')));
});

test('numbered lines in a fenced block under Steps are not counted, and a done plan or done phase draws no size warning', () => {
  const fenced = `# Phase 1\n\n## Steps\n1. a\n\`\`\`\n${Array.from({ length: 9 }, (_, i) => `${i + 1}. in fence`).join('\n')}\n\`\`\`\n2. b\n`;
  const nine = `# Phase 1\n\n## Steps\n${Array.from({ length: 9 }, (_, i) => `${i + 1}. step`).join('\n')}\n`;
  const of = (text, { fm, status = 'ready' } = {}) => {
    const r = root({ p: planText({ fm, rows: [`| 1 | [a](phase-01.md) | - | \`src/a/\` | 1 | ${status} |`, '| 2 | b | - | `src/b/` | 1 | ready |'] }) });
    fs.writeFileSync(path.join(r, 'p', 'phase-01.md'), text);
    return checkPlanDir(path.join(r, 'p')).warnings;
  };
  assert.deepEqual(of(fenced), []);
  assert.deepEqual(of(nine, { fm: { status: 'done' } }), []);
  assert.deepEqual(of(nine, { status: 'done' }), []);
  assert.deepEqual(of(nine, { status: 'withdrawn' }), []);
  assert.equal(of(nine).length, 1);
});

test('an acked question counts as answered and an open or defaulted one does not, from one listing', () => {
  const raw = {
    questions: [
      { id: 'q-abc123', state: 'acked' },
      { id: 'q-def456', state: 'answered' },
      { id: 'q-ghi789', state: 'open' },
      { id: 'q-jkl012', state: 'defaulted' },
    ],
  };
  const states = answeredStatesOf(raw);
  assert.deepEqual([...states], [['q-abc123', 'acked'], ['q-def456', 'answered']]);
  const text = readyPlan({ section: unattended({ beyond: BEYOND_ROW }) });
  assert.deepEqual(unattendedErrors(text, states), []);
});

test('an acked question the answered listing omits is read through show; a failed show is reported, not swallowed', () => {
  const text = readyPlan({ section: unattended({ beyond: BEYOND_ROW }) });
  const asked = [];
  assert.deepEqual(unattendedErrors(text, new Map(), (id) => { asked.push(id); return 'acked'; }), []);
  assert.deepEqual(asked, ['q-abc123']);
  assert.ok(unattendedErrors(text, new Map(), () => 'open').some((e) => e.includes('is not answered (open)')));
  const failed = unattendedErrors(text, new Map(), () => { throw new Error('boom'); });
  assert.ok(failed.some((e) => e.includes('q-abc123') && e.includes('cannot read the question store') && e.includes('boom')));
  const answeredFirst = [];
  assert.deepEqual(unattendedErrors(text, new Map([['q-abc123', 'answered']]), (id) => { answeredFirst.push(id); return 'open'; }), []);
  assert.deepEqual(answeredFirst, []);
  assert.equal(shownStateOf({ question: { id: 'q-abc123', state: 'acked' } }), 'acked');
  assert.equal(shownStateOf({ data: { question: { state: 'answered' } } }), 'answered');
  assert.throws(() => shownStateOf({ question: {} }), /no state/);
});

test('a failed question show read names the question and is not cached as answered', () => {
  const hadBin = Object.hasOwn(process.env, 'FGOS_HOST_BIN');
  const binBefore = process.env.FGOS_HOST_BIN;
  const before = QUESTIONS.shown;
  QUESTIONS.shown = new Map();
  process.env.FGOS_HOST_BIN = '/bin/false';
  try {
    assert.throws(() => QUESTIONS.show('q-abc123'), /cannot read owner question q-abc123 \(fgos questions show q-abc123 --json\)/);
    assert.throws(() => QUESTIONS.show('q-abc123'), /cannot read owner question q-abc123/);
  } finally {
    if (hadBin) process.env.FGOS_HOST_BIN = binBefore; else delete process.env.FGOS_HOST_BIN;
    QUESTIONS.shown = before;
  }
});

test('a failed question store read is reported, not read as an empty set', () => {
  const before = QUESTIONS.cache;
  const hadBin = Object.hasOwn(process.env, 'FGOS_HOST_BIN');
  const binBefore = process.env.FGOS_HOST_BIN;
  QUESTIONS.cache = undefined;
  process.env.FGOS_HOST_BIN = '/bin/false';
  try {
    assert.throws(() => QUESTIONS.read(), /cannot read the answered owner questions \(fgos questions list --answered --json\)/);
  } finally {
    if (hadBin) process.env.FGOS_HOST_BIN = binBefore; else delete process.env.FGOS_HOST_BIN;
    QUESTIONS.cache = before;
  }
});

test('a ready plan whose source cites a done backlog row is flagged by the row id; an open row, a running plan and a plan without a backlog directory are not', () => {
  const done = 'p-aaaaaaaaaa';
  const open = 'p-bbbbbbbbbb';
  const r = root({
    cites: planText({ fm: { source: `[${open}, ${done}]` } }),
    running: planText({ fm: { status: 'running', lead: 'lead:S6A', source: `[${done}]` } }),
  });
  const backlog = path.join(r, 'backlog');
  fs.mkdirSync(backlog);
  fs.writeFileSync(path.join(backlog, `${done}-row.md`), '---\nid: p-aaaaaaaaaa\nstatus: done\n---\n');
  fs.writeFileSync(path.join(backlog, `${open}-row.md`), '---\nid: p-bbbbbbbbbb\nstatus: proposed\n---\n');
  assert.ok(checkPlanDir(path.join(r, 'cites')).errors.includes(`source cites backlog row ${done}, which is already done`));
  assert.ok(!checkPlanDir(path.join(r, 'cites')).errors.some((e) => e.includes(open)));
  assert.ok(!checkPlanDir(path.join(r, 'running')).errors.some((e) => e.includes('already done')));
  const bare = root({ cites: planText({ fm: { source: `[${done}]` } }) });
  assert.ok(!checkPlanDir(path.join(bare, 'cites')).errors.some((e) => e.includes('already done')));
});

test('a ready plan whose source cites a backlog row with unreadable frontmatter is not flagged as done', () => {
  const broken = 'p-cccccccccc';
  const r = root({ cites: planText({ fm: { source: `[${broken}]` } }) });
  const backlog = path.join(r, 'backlog');
  fs.mkdirSync(backlog);
  fs.writeFileSync(path.join(backlog, `${broken}-row.md`), '---\nstatus: done\n  bad: [unclosed\n---\n');
  assert.ok(!checkPlanDir(path.join(r, 'cites')).errors.some((e) => e.includes('already done')));
});

const FAST_LANE_FIXTURE = fileURLToPath(new URL('./fixtures/fast-lane-plan', import.meta.url));
const withLandRegen = (files, fn) => {
  const before = VERIFY_CONFIG.read;
  VERIFY_CONFIG.reset();
  VERIFY_CONFIG.read = typeof files === 'function' ? files : () => files;
  try { return fn(); } finally { VERIFY_CONFIG.read = before; VERIFY_CONFIG.reset(); }
};
const withIdentityHosts = (hosts, fn) => {
  const before = IDENTITY.read;
  IDENTITY.reset();
  IDENTITY.read = () => new Set(hosts);
  try { return fn(); } finally { IDENTITY.read = before; IDENTITY.reset(); }
};

test('the fast-lane vocabulary exposes lanes and fastLane limits, and the golden fixture passes', () => {
  const vocabulary = JSON.parse(fs.readFileSync(new URL('../../packages/supervision/contracts/plan-vocabulary.v1.json', import.meta.url), 'utf8'));
  assert.deepEqual(LANES, vocabulary.lanes);
  assert.deepEqual(FAST_LANE, vocabulary.fastLane);
  assert.equal(FAST_LANE.maxPhases, 1);
  assert.equal(FAST_LANE.maxFiles, 6);

  const res = withIdentityHosts(['fg-server-sqs7es'], () => checkPlanDir(FAST_LANE_FIXTURE));
  assert.deepEqual(res.errors, []);
  assert.deepEqual(res.warnings, []);
  assert.equal(res.legacy, false);
});

test('an unknown lane value is refused at any status', () => {
  for (const status of ['draft', 'ready', 'running']) {
    const fm = status === 'running' ? { status, lead: 'lead:S6A', lane: 'turbo' } : { status, lane: 'turbo' };
    const errors = errorsOf(planText({ fm, rows: ['| 1 | a | - | `src/a/` | 1 | ready |'] }));
    assert.ok(errors.some((e) => e.startsWith('lane "turbo" is not one of')), `${status}: ${errors.join('\n')}`);
  }
});

test('a lane: fast plan enforces every small rule with a fast-lane: error while a plan without lane is unchanged', () => {
  const fixtureMd = fs.readFileSync(path.join(FAST_LANE_FIXTURE, 'plan.md'), 'utf8');
  const checkFastText = (text, regen = ['AGENTS.md', '.agents/skills/**', 'packages/**/*.rs']) => {
    const r = root({ 'fast-lane-plan': text });
    return withLandRegen(regen, () => checkPlanDir(path.join(r, 'fast-lane-plan')).errors);
  };

  // Up to 6 concrete code paths plus own plan dir and generated verify.regenerate.files pass; formatter globs (**/*.rs) do not exempt .rs files.
  const sixPlusRegen = fixtureMd.replace(
    '  - plans/fast-lane-plan/**',
    '  - plans/fast-lane-plan/**\n  - AGENTS.md\n  - .agents/skills/fgos-lead/SKILL.md\n  - src/a.mjs\n  - src/b.mjs\n  - src/c.mjs\n  - src/d.mjs\n  - src/e.mjs\n  - src/f.mjs',
  );
  assert.deepEqual(checkFastText(sixPlusRegen), []);

  // 1. Two phase rows (> maxPhases).
  const twoPhases = fixtureMd.replace(
    '| 1 | [Execute fast-lane row p-abcdef2345](phase-01-fast-lane.md) | - | `plans/fast-lane-plan/**` | 1 | ready |',
    '| 1 | [Execute fast-lane row p-abcdef2345](phase-01-fast-lane.md) | - | `plans/fast-lane-plan/**` | 1 | ready |\n| 2 | second | 1 | `src/b.mjs` | 2 | ready |',
  );
  assert.ok(checkFastText(twoPhases).some((e) => e.startsWith('fast-lane:') && e.includes('2 rows')));

  // 2. More than 6 code paths (including Rust files even when packages/**/*.rs is in verify.regenerate.files).
  const sevenFiles = fixtureMd.replace(
    '  - plans/fast-lane-plan/**',
    '  - plans/fast-lane-plan/**\n  - packages/a/1.rs\n  - packages/a/2.rs\n  - packages/a/3.rs\n  - packages/a/4.rs\n  - packages/a/5.rs\n  - packages/a/6.rs\n  - packages/a/7.rs',
  );
  assert.ok(checkFastText(sevenFiles).some((e) => e.startsWith('fast-lane:') && e.includes('7 code paths')));

  // 3. A glob code path.
  const globCode = fixtureMd.replace('  - plans/fast-lane-plan/**', '  - plans/fast-lane-plan/**\n  - src/**');
  assert.ok(checkFastText(globCode).some((e) => e.startsWith('fast-lane:') && e.includes('glob')));

  // 4. Each guarded glob class (contracts, confinement, .fgos/config.yaml, core/instructions/), including non-canonical forms.
  for (const guardedPath of [
    'packages/supervision/contracts/plan-vocabulary.v1.json',
    'packages/execution/engine/src/confinement/policy.rs',
    '.fgos/config.yaml',
    '.fgos//config.yaml',
    './ .fgos/config.yaml',
    'core//instructions/x.md',
    './ core/instructions/x.md',
  ]) {
    const guardedPlan = fixtureMd.replace('  - plans/fast-lane-plan/**', `  - plans/fast-lane-plan/**\n  - ${guardedPath}`);
    assert.ok(checkFastText(guardedPlan).some((e) => e.startsWith('fast-lane:') && e.includes('guarded')), guardedPath);
  }

  // 5. A plans/ path outside its own directory, including non-canonical forms.
  for (const otherPlan of [
    'plans/other-plan/plan.md',
    'plans//other-plan/plan.md',
    './ plans/other-plan/plan.md',
  ]) {
    const outsidePlan = fixtureMd.replace('  - plans/fast-lane-plan/**', `  - plans/fast-lane-plan/**\n  - ${otherPlan}`);
    assert.ok(checkFastText(outsidePlan).some((e) => e.startsWith('fast-lane:') && e.includes('plans/')), otherPlan);
  }
  const outsidePlan = fixtureMd.replace('  - plans/fast-lane-plan/**', '  - plans/fast-lane-plan/**\n  - plans/other-plan/plan.md');

  // 6. A declare: row in the Authority map.
  const declareRow = fixtureMd.replace(
    '| fix for p-abcdef2345 | `supervision` | fast lane: modifies existing code in area `supervision` |',
    '| new component | `declare: component billing` | new |',
  );
  assert.ok(checkFastText(declareRow).some((e) => e.startsWith('fast-lane:') && e.includes('declare:')));

  // 7. A Beyond-the-rule table.
  const beyondTable = fixtureMd.replace(
    '### Beyond the rule\nNone.',
    '### Beyond the rule\n| item | question |\n|---|---|\n| a grant | q-abc123 |',
  );
  assert.ok(checkFastText(beyondTable).some((e) => e.startsWith('fast-lane:') && e.includes('Beyond the rule')));

  // 8. Directories, trailing-slash, uncanonicalizable and missing extensionless paths fail; an existing extensionless file passes.
  const existingDir = fixtureMd.replace('  - plans/fast-lane-plan/**', '  - plans/fast-lane-plan/**\n  - packages');
  assert.ok(checkFastText(existingDir).some((e) => e.startsWith('fast-lane:') && e.includes('concrete files')));

  const nonCanonicalDir = fixtureMd.replace('  - plans/fast-lane-plan/**', '  - plans/fast-lane-plan/**\n  - ./ packages');
  assert.ok(checkFastText(nonCanonicalDir).some((e) => e.startsWith('fast-lane:') && e.includes('concrete files')));

  const trailingSlashFile = fixtureMd.replace('  - plans/fast-lane-plan/**', '  - plans/fast-lane-plan/**\n  - src/a.mjs/');
  assert.ok(checkFastText(trailingSlashFile).some((e) => e.startsWith('fast-lane:') && e.includes('concrete files')));

  const invalidEntry = fixtureMd.replace('  - plans/fast-lane-plan/**', '  - plans/fast-lane-plan/**\n  - ../outside.rs');
  assert.ok(checkFastText(invalidEntry).some((e) => e.startsWith('fast-lane:') && e.includes('invalid')));

  const missingExtensionless = fixtureMd.replace('  - plans/fast-lane-plan/**', '  - plans/fast-lane-plan/**\n  - src/missing_dir');
  assert.ok(checkFastText(missingExtensionless).some((e) => e.startsWith('fast-lane:') && e.includes('concrete files')));

  const existingExtensionless = fixtureMd.replace('  - plans/fast-lane-plan/**', '  - plans/fast-lane-plan/**\n  - LICENSE');
  assert.deepEqual(checkFastText(existingExtensionless), []);

  const projectRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'fast-lane-project-'));
  fs.mkdirSync(path.join(projectRoot, 'plans', 'fast-lane-plan'), { recursive: true });
  fs.mkdirSync(path.join(projectRoot, 'dir.with.dot'));
  fs.writeFileSync(path.join(projectRoot, 'Makefile'), 'all:\n\techo ok\n');
  const checkInProject = (entry) => {
    fs.writeFileSync(
      path.join(projectRoot, 'plans', 'fast-lane-plan', 'plan.md'),
      fixtureMd.replace('  - plans/fast-lane-plan/**', `  - plans/fast-lane-plan/**\n  - ${entry}`),
    );
    return withLandRegen(['AGENTS.md'], () => checkPlanDir(path.join(projectRoot, 'plans', 'fast-lane-plan')).errors);
  };
  assert.ok(checkInProject('dir.with.dot').some((e) => e.startsWith('fast-lane:') && e.includes('concrete files')));
  assert.ok(checkInProject('./ dir.with.dot').some((e) => e.startsWith('fast-lane:') && e.includes('concrete files')));
  assert.deepEqual(checkInProject('Makefile'), []);

  // 9. Without `lane`, none of these trigger fast-lane: errors.
  for (const variant of [twoPhases, sevenFiles, globCode, existingDir, missingExtensionless, outsidePlan, declareRow, beyondTable]) {
    const normal = variant.replace('lane: fast\n', '');
    assert.deepEqual(checkFastText(normal).filter((e) => e.startsWith('fast-lane:')), []);
  }
});
