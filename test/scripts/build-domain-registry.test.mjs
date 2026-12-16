import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
import { checkDomainRegistryCompiled } from '../../src/setup/registrations.mjs';
import { checkCompiledDomains, compileDomain } from '../../src/state/domain-compile.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');

function makeProject(t) {
  const project = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-domain-build-'));
  t.after(() => fs.rmSync(project, { recursive: true, force: true }));
  const write = (rel, text) => {
    fs.mkdirSync(path.dirname(path.join(project, rel)), { recursive: true });
    fs.writeFileSync(path.join(project, rel), text);
  };
  return { project, domainsDir: path.join(project, 'domains'), write };
}

test('a compiled.json whose domain has no registry.yaml is named as an orphan by the shared check and the doctor row', async (t) => {
  const { project, write } = makeProject(t);
  write('domains/ghost/compiled.json', '{"registry":{},"workflows":{}}\n');
  const { problems } = checkCompiledDomains(project);
  assert.equal(problems.length, 1);
  assert.match(problems[0], /domains\/ghost\/compiled\.json has no registry\.yaml/);
  const row = checkDomainRegistryCompiled({ payloadRoot: project });
  assert.equal(row.passed, false);
  assert.match(row.message, /domains\/ghost\/compiled\.json has no registry\.yaml/);
});

test('two workflow files with the same key make the compile throw naming both files', (t) => {
  const { domainsDir, write } = makeProject(t);
  write('domains/demo/registry.yaml', 'defaultWorkflow: x\n');
  write('domains/demo/workflows/x.yaml', 'id: demo/x\n');
  write('domains/demo/workflows/x.yml', 'id: demo/x\n');
  assert.throws(() => compileDomain(path.join(domainsDir, 'demo')), /x\.yaml.*x\.yml|x\.yml.*x\.yaml/);
});

test('build-domain-registry --check exits green exactly when the shared check finds nothing in the real domains', () => {
  const { checked, problems } = checkCompiledDomains(root);
  assert.ok(checked > 0);
  assert.deepEqual(problems, []);
  const run = spawnSync(process.execPath, [path.join(root, 'scripts', 'build-domain-registry.mjs'), '--check'], { cwd: root, encoding: 'utf8' });
  assert.equal(run.status, 0, run.stderr);
});

// The cases below were the doctor row's own file (test/state/domain-registry-compiled.test.mjs, retired in harden 5n
// with the Node domain registry): the row and `--check` share checkCompiledDomains, so the shared check owns them.
function makeDomainProject(t) {
  const { project, domainsDir, write } = makeProject(t);
  write('domains/demo/registry.yaml', 'defaultWorkflow: main\n');
  write('domains/demo/workflows/main.yaml', 'id: demo/main\nsteps:\n  - id: first\n    phase: execute\n');
  const compile = () => write('domains/demo/compiled.json', `${JSON.stringify(compileDomain(path.join(domainsDir, 'demo')), null, 2)}\n`);
  return { project, write, compile };
}

test('the shared check passes a domain whose compiled.json matches its YAML', (t) => {
  const { project, compile } = makeDomainProject(t);
  compile();
  assert.deepEqual(checkCompiledDomains(project), { checked: 1, problems: [] });
});

test('the shared check names a compiled.json that is stale against its YAML', (t) => {
  const { project, write, compile } = makeDomainProject(t);
  compile();
  write('domains/demo/workflows/main.yaml', 'id: demo/main\nsteps:\n  - id: first\n    phase: execute\n  - id: second\n    phase: verify\n');
  assert.match(checkCompiledDomains(project).problems.join('; '), /domains\/demo\/compiled\.json is stale — run npm run build:domains/);
});

test('the shared check names a domain workflow that cannot be parsed, with line and column', (t) => {
  const { project, write, compile } = makeDomainProject(t);
  compile();
  write('domains/demo/workflows/main.yaml', 'id: demo/main\nsteps:\n  - id: first\n   phase: [\n');
  assert.match(checkCompiledDomains(project).problems.join('; '), /domains\/demo\/workflows\/main\.yaml: cannot be parsed: .* \(line \d+, column \d+\)/);
});

test('the shared check names a compiled.json written before the contract was versioned', (t) => {
  const { project, write } = makeDomainProject(t);
  write('domains/demo/compiled.json', '{"registry":{"defaultWorkflow":"main"},"workflows":{}}\n');
  assert.match(checkCompiledDomains(project).problems.join('; '), /domains\/demo\/compiled\.json has no domain-compiled version 1 contract — run npm run build:domains/);
});

test('the shared check names a missing or unreadable compiled.json', (t) => {
  const { project, write, compile } = makeDomainProject(t);
  assert.match(checkCompiledDomains(project).problems.join('; '), /domains\/demo\/compiled\.json is missing/);
  compile();
  write('domains/demo/compiled.json', '{not json');
  assert.match(checkCompiledDomains(project).problems.join('; '), /domains\/demo\/compiled\.json is unreadable/);
});
