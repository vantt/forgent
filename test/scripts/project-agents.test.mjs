// project-agents.test.mjs -- proof points for tsk-slq's agent-definition
// projection pipeline (docs/history/agent-executor-agent-definitions/plan.md
// Risk map): the tool-scope -> tools: mapping (D1), idempotency, and
// platform-agnostic content enforcement.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import { checkAgentDefinition, AgentDefinitionError, findAgentYamlFiles, projectAll } from '../../scripts/project-agents.mjs';
import { readFrontmatter } from '../../scripts/lib/yaml.mjs';
import { writeProjectConfig } from '../helpers/config-fixture.mjs';
import { startContextProject } from '../helpers/start-context-project.mjs';

function mkTempDir() {
  return fs.mkdtempSync(path.join(os.tmpdir(), 'project-agents-test-'));
}

function writeSharedConfig(dir, runner) {
  fs.mkdirSync(path.join(dir, '.fgos'), { recursive: true });
  writeProjectConfig(dir, { runner });
}

const VALID_YAML = `
name: test-agent
version: 0.1.0
description: A test agent.
summary: Test Role
persona:
  voice: Direct
  style: Terse
  archetype: Tester
decision_boundary:
  can_decide:
    - Pick test fixtures
  must_escalate:
    - Real work
rigor: low
tool-scope:
  - Read
  - Grep
  - Bash
`;

// What an agent file says (tools, quoted descriptions, skills, no model line) is owned by the composer's goldens
// (packages/agent-start-context/rust/tests/goldens.rs); these cases own the checks a definition passes first.

test('a skills list containing a non-string entry is refused, not silently coerced', () => {
  const badSkills = VALID_YAML + '\nskills:\n  - fgos-coding-implement\n  - 42\n';
  assert.throws(() => checkAgentDefinition('test-agent', badSkills), AgentDefinitionError);
});

test('a platform name in the source yaml is refused, not silently projected', () => {
  const withPlatformName = VALID_YAML.replace('A test agent.', 'A Claude-specific test agent.');
  assert.throws(() => checkAgentDefinition('test-agent', withPlatformName), AgentDefinitionError);
});

test('each forbidden platform name (claude/codex/anthropic) is refused, case-insensitively', () => {
  for (const name of ['Claude', 'CODEX', 'anthropic']) {
    const withPlatformName = VALID_YAML.replace('Tester', `${name}-flavored tester`);
    assert.throws(() => checkAgentDefinition('test-agent', withPlatformName), AgentDefinitionError);
  }
});

test('a missing required field is refused, not silently defaulted', () => {
  const missingSummary = VALID_YAML.replace('summary: Test Role\n', '');
  assert.throws(() => checkAgentDefinition('test-agent', missingSummary), AgentDefinitionError);
});

test('an empty tool-scope is refused -- an agent-type with no declared tools is a config error, not an implicit deny-all', () => {
  const emptyToolScope = VALID_YAML.replace('tool-scope:\n  - Read\n  - Grep\n  - Bash\n', 'tool-scope: []\n');
  assert.throws(() => checkAgentDefinition('test-agent', emptyToolScope), AgentDefinitionError);
});

// Which files are personas, which name wins and what is wrong with each are the host's listing
// (packages/execution/rust/src/agents.rs tests own the rigor scale and the agent-name stem); these cases own
// that the projection reads that listing and refuses what it reports.

test('findAgentYamlFiles reads the project and core tiers through the host listing, and a legacy agents folder is not one', () => {
  const dir = mkTempDir();
  try {
    fs.mkdirSync(path.join(dir, 'core', 'agents'), { recursive: true });
    fs.writeFileSync(path.join(dir, 'core', 'agents', 'test-agent.yaml'), VALID_YAML);
    fs.mkdirSync(path.join(dir, 'fgos', 'agents'), { recursive: true });
    fs.writeFileSync(path.join(dir, 'fgos', 'agents', 'mine.yaml'), VALID_YAML.replace('name: test-agent', 'name: mine'));
    fs.mkdirSync(path.join(dir, 'agents'), { recursive: true });
    fs.writeFileSync(path.join(dir, 'agents', 'legacy.yaml'), VALID_YAML.replace('name: test-agent', 'name: legacy'));

    // The domain tier is the installed one (this checkout, under the dev host), not the project's.
    const files = findAgentYamlFiles(dir).filter((f) => !f.source.startsWith('domains/'));
    assert.deepEqual(files.map(({ name, source }) => [name, source]), [['mine', 'fgos/agents'], ['test-agent', 'core/agents']]);
    assert.equal(files[0].filePath, path.join(dir, 'fgos', 'agents', 'mine.yaml'));
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('findAgentYamlFiles refuses a name two tiers claim (D33) and a rigor off the scale, naming each file', () => {
  const dir = mkTempDir();
  try {
    fs.mkdirSync(path.join(dir, 'core', 'agents'), { recursive: true });
    fs.mkdirSync(path.join(dir, 'fgos', 'agents'), { recursive: true });
    fs.writeFileSync(path.join(dir, 'core', 'agents', 'test-agent.yaml'), VALID_YAML);
    fs.writeFileSync(path.join(dir, 'fgos', 'agents', 'test-agent.yaml'), VALID_YAML);
    fs.writeFileSync(path.join(dir, 'core', 'agents', 'odd.yaml'), VALID_YAML.replace('name: test-agent', 'name: odd').replace('rigor: low', 'rigor: extreme'));
    assert.throws(() => findAgentYamlFiles(dir), (error) => error instanceof AgentDefinitionError
      && /duplicate agent-type name "test-agent" found in multiple files: fgos\/agents\/test-agent\.yaml, core\/agents\/test-agent\.yaml \(D33\)/.test(error.message)
      && /core\/agents\/odd\.yaml: rigor "extreme" is not one of low\/standard\/high\/critical/.test(error.message));
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

function scratchRepo(yamlByStem) {
  const dir = mkTempDir();
  const coreDir = path.join(dir, 'core', 'agents');
  fs.mkdirSync(coreDir, { recursive: true });
  for (const [stem, yaml] of Object.entries(yamlByStem)) fs.writeFileSync(path.join(coreDir, `${stem}.yaml`), yaml);
  const targetDir = path.join(dir, 'out');
  return { dir, targetDir, run: () => projectAll(findAgentYamlFiles(dir).filter((f) => f.source === 'core/agents'), { repoRoot: dir, targetDir }) };
}

test('a persona declaring a name other than its file stem is refused and cannot reach another agent file', () => {
  const repo = scratchRepo({ persona: VALID_YAML.replace('name: test-agent', 'name: code-reviewer') });
  try {
    fs.mkdirSync(repo.targetDir);
    const foreign = path.join(repo.targetDir, 'code-reviewer.md');
    fs.writeFileSync(foreign, 'foreign agent\n');
    assert.throws(() => repo.run(), /core\/agents\/persona\.yaml: must declare name: persona \(got "code-reviewer"\)/);
    assert.equal(fs.readFileSync(foreign, 'utf8'), 'foreign agent\n');
    assert.equal(fs.existsSync(path.join(repo.targetDir, 'persona.md')), false);
  } finally {
    fs.rmSync(repo.dir, { recursive: true, force: true });
  }
});

test('a frontmatter scalar holding a newline is refused with the field and file named, before any write', () => {
  const evil = VALID_YAML.replace('description: A test agent.', 'description: "x\\n---\\nmodel: opus"');
  const repo = scratchRepo({ 'test-agent': evil });
  try {
    assert.throws(() => repo.run(), /core\/agents\/test-agent\.yaml: field "description" holds a newline/);
    assert.equal(fs.existsSync(repo.targetDir), false);
  } finally {
    fs.rmSync(repo.dir, { recursive: true, force: true });
  }
});

test('an existing target without the generated stamp is refused by name and the run writes nothing', () => {
  const repo = scratchRepo({ 'test-agent': VALID_YAML, 'other-agent': VALID_YAML.replace('name: test-agent', 'name: other-agent') });
  try {
    fs.mkdirSync(repo.targetDir);
    const foreign = path.join(repo.targetDir, 'test-agent.md');
    fs.writeFileSync(foreign, 'hand written\n');
    assert.throws(() => repo.run(), /core\/agents\/test-agent\.yaml: refusing to overwrite .*test-agent\.md/);
    assert.equal(fs.readFileSync(foreign, 'utf8'), 'hand written\n');
    assert.equal(fs.existsSync(path.join(repo.targetDir, 'other-agent.md')), false);
  } finally {
    fs.rmSync(repo.dir, { recursive: true, force: true });
  }
});

test('the real personas project through the start-context door as their golden agent files, and a second run over its own output is accepted', () => {
  const root = startContextProject();
  const targetDir = path.join(mkTempDir(), 'out');
  try {
    const files = findAgentYamlFiles(root);
    projectAll(files, { repoRoot: root, targetDir });
    const goldens = path.join(import.meta.dirname, '..', '..', 'packages', 'agent-start-context', 'goldens', 'agent-file');
    for (const name of fs.readdirSync(goldens)) {
      assert.equal(fs.readFileSync(path.join(targetDir, name), 'utf8'), fs.readFileSync(path.join(goldens, name), 'utf8'), name);
    }
    assert.doesNotThrow(() => projectAll(files, { repoRoot: root, targetDir }));
  } finally {
    fs.rmSync(path.dirname(targetDir), { recursive: true, force: true });
  }
});

test('every committed .claude/agents file the generator owns equals its output, and the output names no model', () => {
  const root = path.resolve(import.meta.dirname, '..', '..');
  const targetDir = path.join(mkTempDir(), 'out');
  try {
    const project = startContextProject();
    projectAll(findAgentYamlFiles(project), { repoRoot: project, targetDir });
    const tracked = execFileSync('git', ['-C', root, 'ls-files', '--', '.claude/agents'], { encoding: 'utf8' })
      .split('\n').filter((file) => file.endsWith('.md'));
    let owned = 0;
    for (const file of tracked) {
      const generated = path.join(targetDir, path.basename(file));
      if (!fs.existsSync(generated)) continue; // not one the generator owns: skipped, not refused
      owned += 1;
      const text = fs.readFileSync(generated, 'utf8');
      assert.doesNotMatch(text, /^model:/m, `${file} pins a model`);
      assert.equal(fs.readFileSync(path.join(root, file), 'utf8'), text, `${file} drifted from scripts/project-agents.mjs output; rerun it`);
    }
    assert.ok(owned > 0, 'no committed agent file is owned by the generator');
  } finally {
    fs.rmSync(path.dirname(targetDir), { recursive: true, force: true });
  }
});
