import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { checkIdentityIdsUnique, readBacklogItemIdentity } from '../../scripts/identity-ids-unique.mjs';
import { initFixtureRepo } from '../helpers/git-fixture.mjs';
import { checkBacklogReconciliation } from '../../scripts/check-backlog-reconciliation.mjs';

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const BUILT_HOST = process.env.FGOS_HOST_BIN || path.join(REPO_ROOT, 'target', 'debug', 'fgos');

function fixtureRoot(docs) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'doc-health-'));
  for (const [rel, text] of Object.entries(docs)) {
    fs.mkdirSync(path.dirname(path.join(root, rel)), { recursive: true });
    fs.writeFileSync(path.join(root, rel), text);
  }
  return root;
}

// One wiring proof of the documentation rules over the real repository and the real host; what each rule finds is
// owned by the Rust suites (`packages/documentation/rust/tests/`, `apps/fgos/tests/doc_check.rs`).
test('live self-check: the host verb `fgos doc check --all` finds nothing in the repository corpus', () => {
  const result = spawnSync(BUILT_HOST, ['doc', 'check', '--all', '--json'], {
    cwd: REPO_ROOT, encoding: 'utf8', timeout: 120_000, env: { ...process.env, FGOS_HOST_BIN: BUILT_HOST },
  });
  assert.equal(result.error, undefined);
  assert.notEqual(result.stdout, '', `doc check printed no report (exit ${result.status}): ${result.stderr}`);
  const { data } = JSON.parse(result.stdout);
  assert.equal(result.status, 0, JSON.stringify(data.findings, null, 1));
  assert.ok(data.counts.files > 0, 'the repository platform population must not be empty');
  assert.deepEqual(data.findings, []);
});

// Owns the committed end-user docs index: the doc path set it lists is the one the host's generator finds on disk.
// The generator runs over a copy of `docs/` in a fresh repository, so nothing in the checkout is written and no
// Work history is read: a clone without `.fgos` gives the same answer.
test('the committed end-user docs index lists exactly the end-user docs on disk', () => {
  const copy = fs.mkdtempSync(path.join(os.tmpdir(), 'doc-health-index-'));
  fs.cpSync(path.join(REPO_ROOT, 'docs'), path.join(copy, 'docs'), { recursive: true });
  initFixtureRepo(copy);
  const result = spawnSync(BUILT_HOST, ['docs-index', '--json', '--dir', copy], { cwd: copy, encoding: 'utf8', timeout: 120_000 });
  assert.equal(result.status, 0, result.stderr);
  const indexed = new Set(JSON.parse(fs.readFileSync(path.join(REPO_ROOT, 'docs/enduser-docs-index.json'), 'utf8')).map((entry) => entry.docPath));
  const onDisk = new Set(JSON.parse(result.stdout).data.entries.map((entry) => entry.docPath));
  assert.ok(onDisk.size > 0, 'the generator must find end-user docs');
  assert.deepEqual({
    missingFromIndex: [...onDisk].filter((docPath) => !indexed.has(docPath)).sort(),
    orphanedInIndex: [...indexed].filter((docPath) => !onDisk.has(docPath)).sort(),
  }, { missingFromIndex: [], orphanedInIndex: [] }, 'run `fgos docs-index` and commit docs/enduser-docs-index.json');
});

// Owns the committed decisions index: it is a fixpoint of the host's generator over its own rows
// (`--check` writes nothing and refuses when a regenerate would change the file).
test('the committed decisions index is a fixpoint of the generator over its own rows', () => {
  const result = spawnSync(BUILT_HOST, ['decision-index', '--check', '--json', '--dir', REPO_ROOT], { cwd: REPO_ROOT, encoding: 'utf8', timeout: 120_000 });
  assert.equal(result.status, 0, `${result.stderr}\nrun \`fgos decision-index\` and commit docs/decisions/index.md`);
  assert.equal(JSON.parse(result.stdout).data.changed, false);
});

// Owns the id registries: ids that travel between machines come from `fgos identity mint <kind>`,
// so a repeat means one was written by hand.
test('id registry check passes on a clean registry and names each repeated id, title clash and file number', () => {
  const repo = fixtureRoot({
    'docs/platform/area-a/spec.md': '### D-ADR0070 (guide and ledger) -- text\n',
    // The same decision recorded in two areas, under the same short title, is one decision.
    'docs/platform/area-b/decisions/narrative.md': '### D-ADR0070 (guide and ledger) -- other words\n#### Not a decision: D-ADR0071\n',
    'docs/decisions/0001-one.md': '# one\n',
  });
  try {
    const backlog = (ids) => {
      fs.rmSync(path.join(repo, 'plans/backlog'), { recursive: true, force: true });
      fs.mkdirSync(path.join(repo, 'plans/backlog'), { recursive: true });
      ids.forEach((id, index) => fs.writeFileSync(path.join(repo, 'plans/backlog', `item-${index}.md`), `---\nid: ${id}\nstatus: proposed\n---\n# a story\n`));
    };
    backlog(['p-4f2a7qzb3x', 'STR27']);
    const clean = checkIdentityIdsUnique(repo);
    assert.deepEqual(clean, { passed: true, message: '2 backlog ids, 1 D-ADR numbers and 1 decision files, none repeated' });

    // Relocated history may repeat a decision under another title; it is not a second definition.
    fs.mkdirSync(path.join(repo, 'docs/platform/area-a/history'), { recursive: true });
    fs.writeFileSync(path.join(repo, 'docs/platform/area-a/history/old.md'), '### D-ADR0070 (an older title for the decision)\n');
    assert.deepEqual(checkIdentityIdsUnique(repo), clean);

    backlog(['p-4f2a7qzb3x', 'p-4f2a7qzb3x']);
    fs.writeFileSync(path.join(repo, 'docs/platform/area-b/decisions/narrative.md'), '### D-ADR0070 (a different decision)\n');
    fs.writeFileSync(path.join(repo, 'docs/decisions/0001-two.md'), '# two\n');
    const broken = checkIdentityIdsUnique(repo);
    assert.equal(broken.passed, false);
    assert.match(broken.message, /backlog id p-4f2a7qzb3x is used by more than one row/);
    assert.match(broken.message, /D-ADR0070 is headed with different titles/);
    assert.match(broken.message, /decision file number 0001 is used by more than one file/);
    assert.match(broken.message, /fgos identity mint/);
  } finally { fs.rmSync(repo, { recursive: true, force: true }); }
});

test('no backlog id, D-ADR number title or decision file number is repeated in this repository', () => {
  const result = checkIdentityIdsUnique(REPO_ROOT);
  assert.equal(result.passed, true, result.message);
});

// Owns original-id handling across backlog checks (an Original id is a body line of its own):
// 1) reconciliation check resolves a section by Original id across all items, and reports
//    a section whose item is no longer proposed by name with its id and status.
// 2) identity check counts Original ids, detecting when a new item reuses an old id.
// 3) proposed-count cross-check verifies that the line scan and parsed proposed items agree,
//    and catches unparseable items or syntax disagreement.
// No existing test covers original-id resolution to non-proposed items, duplicate detection
// across Original ids, or line-scan/parsed count disagreement.
test('backlog checks see a migrated item by its Original id', () => {
  const repo = fixtureRoot({
    'docs/history/backlog-execution-reconciliation/RECONCILIATION.md': [
      '# Backlog Execution Reconciliation',
      '',
      '### tsk-migrated-done — verdict: resolved',
      'Evidence: cites tsk-migrated-done and src/alive.mjs:10.',
      '',
      '### p-prop000001 — verdict: resolved',
      'Evidence: cites src/alive.mjs:10.',
      '',
      '### tsk-reused-id — verdict: resolved',
      'Evidence: cites src/alive.mjs:10.',
      '',
    ].join('\n'),
  });
  try {
    const backlogDir = path.join(repo, 'plans/backlog');
    fs.mkdirSync(backlogDir, { recursive: true });

    // Item 1: Done item with Original id matching the RECONCILIATION.md section.
    fs.writeFileSync(
      path.join(backlogDir, 'p-done000001.md'),
      [
        '---',
        'id: p-done000001',
        'title: done migrated item',
        'status: done',
        'priority: P2',
        'area: general',
        'created: 2026-01-01',
        '---',
        '',
        '# Why',
        '...',
        '',
        '# Done when',
        '...',
        '',
        '# Notes',
        '',
        'Migrated from the done/declined section of the legacy backlog. Original status: done. Original id: tsk-migrated-done.',
      ].join('\n'),
    );

    // Item 2: Proposed migrated item with an Original id.
    fs.writeFileSync(
      path.join(backlogDir, 'p-prop000001.md'),
      [
        '---',
        'id: p-prop000001',
        'title: proposed item',
        'status: proposed',
        'priority: P2',
        'area: general',
        'created: 2026-01-02',
        '---',
        '',
        '# Why',
        '...',
        '',
        '# Done when',
        '...',
        '',
        '# Notes',
        '',
        'Migrated from the legacy backlog. Original status: proposed. Original id: tsk-reused-id.',
        '',
        'Prose that says the line `Original id: tsk-prose-only.` is not an Original id.',
      ].join('\n'),
    );

    // Item 3: New item that reuses the migrated item's Original id -> duplicate check detects it.
    fs.writeFileSync(
      path.join(backlogDir, 'p-reused-id.md'),
      [
        '---',
        'id: tsk-reused-id',
        'title: new item reusing old id',
        'status: proposed',
        'priority: P2',
        'area: general',
        'created: 2026-01-03',
        '---',
        '',
        '# Why',
        '...',
        '',
        '# Done when',
        '...',
        '',
        '# Notes',
        '...',
      ].join('\n'),
    );

    // A mention inside a sentence or backticks is not an Original id; only the line of its own is.
    const proseItem = readBacklogItemIdentity(fs.readFileSync(path.join(backlogDir, 'p-prop000001.md'), 'utf8'));
    assert.equal(proseItem.originalId, 'tsk-reused-id');
    assert.equal(
      readBacklogItemIdentity('---\nid: p-x\nstatus: proposed\n---\nCount the line `Original id: tsk-prose-only.` here.\n').originalId,
      null,
    );

    // 1) Duplicate check: detects that tsk-reused-id is used by more than one row.
    const idResult = checkIdentityIdsUnique(repo);
    assert.equal(idResult.passed, false);
    assert.match(idResult.message, /backlog id tsk-reused-id is used by more than one row/);

    // 2) Reconciliation check: asserts the named finding for tsk-migrated-done (item p-done000001 is done, not proposed).
    const reconResult = checkBacklogReconciliation(repo);
    assert.equal(reconResult.passed, false);
    assert.ok(
      reconResult.failures.some((f) =>
        f.includes('tsk-migrated-done') && f.includes('p-done000001') && f.includes('done')
      ),
      `expected named finding for tsk-migrated-done with item id and status, got: ${JSON.stringify(reconResult.failures)}`
    );

    // A proposed item with one section under its id and another under its Original id is named.
    assert.ok(
      reconResult.failures.some((f) => f.includes('p-prop000001') && f.includes('another under its Original id tsk-reused-id')),
      `expected double-section finding, got: ${JSON.stringify(reconResult.failures)}`,
    );

    // 3) Line-scan / parse disagreement: add an item with broken frontmatter but `status: proposed` line.
    fs.writeFileSync(
      path.join(backlogDir, 'p-broken0001.md'),
      '---\nid: [unclosed\nstatus: proposed\n---\n# broken\n'
    );
    assert.throws(
      () => checkBacklogReconciliation(repo),
      /id list disagrees with the file count/
    );

    // CLI execution door check:
    const cliRun = spawnSync(
      process.execPath,
      [path.join(REPO_ROOT, 'scripts/check-backlog-reconciliation.mjs'), '--repo-root', repo],
      { encoding: 'utf8', env: { ...process.env } }
    );
    assert.equal(cliRun.status, 1);
    assert.match(cliRun.stderr, /id list disagrees with the file count/);
  } finally {
    fs.rmSync(repo, { recursive: true, force: true });
  }
});
