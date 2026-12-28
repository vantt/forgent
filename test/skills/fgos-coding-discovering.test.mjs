// test/skills/fgos-coding-discovering.test.mjs — when discover may answer `clear`. The verdict is an agent's judgment
// read from prose, so each test pins the sentence that decides one case; no code path judges it.
import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
// Wrapped onto one line, so a sentence the text wraps across lines still matches as one sentence.
const read = (rel) => fs.readFileSync(path.join(ROOT, rel), 'utf8').replace(/\s+/g, ' ');
const skill = read(path.join('domains', 'coding', 'skills', 'fgos-coding-discovering', 'SKILL.md'));
const spec = read(path.join('domains', 'coding', 'task-specs', 'judge-ambiguity.md'));

test('a high-risk item with a checked safe way and way back is not doubted for its risk alone', () => {
  assert.match(skill, /tự nó không phải nghi ngờ, nhưng đòi bằng chứng cao hơn: chỉ ra được cách làm an toàn và đường lùi đã kiểm chứng/);
  assert.match(spec, /A `clear` with `rigor` `high` or `critical` names in `evidence` the safe way to make the change and the way back, each as checked/);
});

test('a high-risk item without a checked safe way or way back is unclear', () => {
  assert.match(skill, /Thiếu một trong hai là một nghi ngờ/);
  assert.match(spec, /a high risk with no checked safe way and way back/);
});

test('a choice only the owner can make is unclear even with full technical evidence', () => {
  assert.match(skill, /Còn lựa chọn chỉ owner quyết được là `unclear`, dù bằng chứng kỹ thuật đã đủ/);
  assert.match(spec, /a choice only the owner can make \(even with full technical evidence\)/);
});

test('one guessed part makes an easy item unclear, and the verdict names the exact question to ask', () => {
  assert.match(skill, /Mỗi phần phải đoán là một nghi ngờ/);
  assert.match(skill, /\*\*`clear`\*\* — không còn nghi ngờ nào/);
  assert.match(skill, /Missing point: nêu đúng câu cần hỏi/);
  assert.match(spec, /`missing` is the exact question to ask/);
});
