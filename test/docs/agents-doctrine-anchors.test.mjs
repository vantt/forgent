import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const agentsLines = fs.readFileSync(path.join(repoRoot, 'AGENTS.md'), 'utf8').split('\n');

const anchors = [
  {
    unit: 'core/instructions/convention-paths.md',
    command: 'fgos convention name|path --json',
    required: ['paths placed in briefs', 'parallel agents MUST choose distinct slugs'],
  },
  {
    unit: 'core/instructions/writes-to-main.md',
    command: 'Land on main only what another session must rely on later',
    required: ['a settled decision', "a backlog row's prose", 'never a wake or progress report', 'a discussion round'],
  },
];

// Each line is owned by one rule unit and reaches AGENTS.md through the projection of the compiled rule set.
for (const anchor of anchors) {
  test(`AGENTS.md keeps ${anchor.command} guidance on one always-loaded line, owned by ${anchor.unit}`, () => {
    const body = fs.readFileSync(path.join(repoRoot, anchor.unit), 'utf8').replace(/^---\n[\s\S]*?\n---\n/, '');
    const unitLines = body.split('\n').filter((line) => line.includes(anchor.command));
    assert.equal(unitLines.length, 1, `${anchor.unit} must hold the line once`);
    const matches = agentsLines.filter((line) => line.includes(anchor.command));
    assert.equal(matches.length, 1);
    assert.equal(matches[0], unitLines[0], 'AGENTS.md must render the unit line unchanged');
    for (const phrase of anchor.required) assert.ok(matches[0].includes(phrase), `missing "${phrase}"`);
  });
}

// A domain procedure unit is not rendered into AGENTS.md: it reaches a worker through the domain's start context and
// through the skill step that cites it. Its anchor phrase is held once by the unit and quoted by every surface of the
// citing skill (the canonical source and each rendered projection), so the rule cannot thin out in silence (L8 rule 3).
const domainAnchors = [
  {
    unit: 'domains/coding/instructions/coding-verification-discipline.md',
    phrase: 'check while editing, test once when done',
    required: ['npm run fgos:dev --'],
    // The language-free ladder names the phrase; the Rust compile-loop unit holds the cargo commands that realise it.
    requiredIn: {
      'domains/coding/instructions/coding-rust-compile-loop.md': ['cargo check -p <crate>', 'cargo clippy -p <crate> --all-targets', 'cargo test -p <crate>', 'npm run fgos:dev --'],
    },
    citedBy: ['domains/coding/skills', '.agents/skills', 'plugins/fgOS/skills'].map((root) => `${root}/fgos-coding-implement/SKILL.md`),
  },
];

for (const anchor of domainAnchors) {
  test(`${anchor.unit} holds the anchor phrase "${anchor.phrase}" once, and every surface of the citing skill quotes it`, () => {
    const body = fs.readFileSync(path.join(repoRoot, anchor.unit), 'utf8').replace(/^---\n[\s\S]*?\n---\n/, '');
    assert.equal(body.split(anchor.phrase).length - 1, 1, `${anchor.unit} must hold the anchor phrase once`);
    for (const required of anchor.required) assert.ok(body.includes(required), `${anchor.unit} is missing "${required}"`);
    for (const [file, list] of Object.entries(anchor.requiredIn ?? {})) {
      const text = fs.readFileSync(path.join(repoRoot, file), 'utf8');
      for (const required of list) assert.ok(text.includes(required), `${file} is missing "${required}"`);
    }
    for (const surface of anchor.citedBy) {
      const skill = fs.readFileSync(path.join(repoRoot, surface), 'utf8');
      // The skill quotes the phrase at the head of a sentence, so only its capital letter may differ.
      assert.ok(skill.toLowerCase().includes(anchor.phrase), `${surface} must quote "${anchor.phrase}"`);
      assert.ok(skill.includes(anchor.unit), `${surface} must cite ${anchor.unit}`);
    }
  });
}
