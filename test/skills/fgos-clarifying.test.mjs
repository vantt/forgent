// test/skills/fgos-clarifying.test.mjs — the domain vocabulary and the unsure verdict of the clarifying skill. Moved
// from test/state/domain-registry.test.mjs when the Node domain registry was retired (harden 5n): the vocabulary is
// now the `domains/` directories of the payload, the one list the skill tells the classifier to read.
import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { domainCatalog } from '../../scripts/lib/domain-dirs.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
// A repo-relative file wrapped onto one line, so a sentence that a skill wraps across lines still matches as one sentence.
const read = (rel) => fs.readFileSync(path.join(ROOT, rel), 'utf8').replace(/\s+/g, ' ');

// What the classifier does when nothing in the vocabulary fits: its task spec names the unsure verdict and its skill
// returns that same verdict, asking the person instead of guessing a domain; both read the vocabulary rather than
// carrying a list of their own.
test('the unsure verdict the clarifying skill returns is the one its task spec names, and its callers ask the person instead of picking a domain', () => {
  const spec = read(path.join('core', 'task-specs', 'fgos-clarifying.md'));
  const skill = read(path.join('core', 'skills', 'fgos-clarifying', 'SKILL.md'));

  // One verdict shape, named the same way on both sides: the null domain plus its unsure flag.
  for (const [side, text] of [['task spec', spec], ['skill', skill]]) {
    assert.ok(text.includes('domain: null'), `${side} does not name the null domain an unsure verdict carries`);
    assert.ok(text.includes('domainUnsure'), `${side} does not name the unsure verdict key`);
  }
  assert.match(spec, /when no domain fits, the unsure verdict `domain: null`, `domainUnsure: true` with a one-line question naming the candidate domains/);
  assert.match(skill, /return the unsure verdict `domain: null`, `domainUnsure: true`, plus a one-line `question` naming the candidate domains/);

  // The caller rule: an unsure verdict is asked, never resolved by defaulting to a domain.
  assert.match(skill, /Callers ask the person that one line and never assume `coding`/);
  assert.match(skill, /an unsure domain is asked as one line, never assumed/);

  // The candidates that question names are the payload's domain directories, not a list written into the text.
  for (const [side, text] of [['task spec', spec], ['skill', skill]]) {
    assert.ok(text.includes('`domains/`'), `${side} does not name the domain directories the vocabulary is read from`);
  }
  const vocab = domainCatalog({ payloadRoot: ROOT }).domains.map((d) => d.name);
  const named = skill
    .match(/every `domains\/` directory — today: (.*?) —/)?.[1]
    .match(/`[^`]+`/g)
    .map((s) => s.slice(1, -1));
  assert.ok(named?.length > 0, 'the skill no longer names the `domains/` directories it classifies against');
  assert.deepEqual([...named].sort(), [...vocab].sort(), 'the skill names exactly the domain directories of the payload');
});

// No other test reads who opens the row at intake: the door's own tests prove `backlog add`, not which skill sends it.
test('intake opens the row itself, with mission and tier, only once intent and domain are settled, and the secretary only calls it', () => {
  const spec = read(path.join('core', 'task-specs', 'fgos-clarifying.md'));
  const skill = read(path.join('core', 'skills', 'fgos-clarifying', 'SKILL.md'));
  const secretary = read(path.join('core', 'skills', 'fgos-secretary', 'SKILL.md'));

  for (const [side, text] of [['task spec', spec], ['skill', skill]]) {
    assert.ok(text.includes('one `fgos backlog add'), `${side} does not open the row through one add`);
    assert.match(text, /`value` block with `?mission`? and `?tier`?/, `${side} does not record mission and tier with the row`);
  }
  assert.match(skill, /No row is opened until the intent is clear and the domain is known/);
  assert.ok(skill.includes('../_shared/value-facts.md'), 'the skill does not cite the shared value-facts fragment');
  assert.match(secretary, /First judge that the request is actionable; only then call `fgos-clarifying`/);
  assert.ok(!secretary.includes('verdict only'), 'the secretary still carries a clarifying verdict');
});
